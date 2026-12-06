//! Activities: Calls, Emails, Meetings and Notes logged with a Company (see GLOSSARY.md).
//! A built-in Company's Last Interaction and Activity Window count are its newest Activity;
//! the tests below hold the stored values to that.

use std::sync::OnceLock;

use crate::features::companies::{
    ACTIVITY_WINDOWS, COMPANIES, Company, INTERACTION_TYPES, OWNERS, encode, iso_date, today,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Call,
    Email,
    Meeting,
    Note,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Call, Kind::Email, Kind::Meeting, Kind::Note];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Call => "Call",
            Kind::Email => "Email",
            Kind::Meeting => "Meeting",
            Kind::Note => "Note",
        }
    }
}

pub struct Activity {
    pub company: &'static Company,
    pub kind: Kind,
    /// What it was about, as in a Last Interaction: `Demo`, `Pricing`, …
    pub label: &'static str,
    /// Days before the demo's [`TODAY`].
    pub days_ago: u16,
}

impl Activity {
    /// The Company's Owner logged it.
    pub fn owner(&self) -> &'static str {
        &self.company.owner
    }

    /// `YYYY-MM-DD`.
    pub fn date(&self) -> String {
        iso_date(today() - i64::from(self.days_ago))
    }
}

// shortcut: Companies added with the New Company form have no Activities and keep the Last
// Interaction entered; store Activities when they can be logged.
/// Every Activity, newest first.
pub fn activities() -> &'static [Activity] {
    static ACTIVITIES: OnceLock<Vec<Activity>> = OnceLock::new();
    ACTIVITIES.get_or_init(|| {
        let mut out = Vec::new();
        for (ci, c) in COMPANIES.iter().enumerate() {
            // The newest is the Company's Last Interaction; 2 to 5 older ones follow it.
            out.push(Activity {
                company: c,
                kind: Kind::ALL[ci % Kind::ALL.len()],
                label: c.last_interaction.label,
                days_ago: c.activity_days,
            });
            for k in 1..=(2 + ci % 4) {
                out.push(Activity {
                    company: c,
                    kind: Kind::ALL[(ci + k) % Kind::ALL.len()],
                    label: INTERACTION_TYPES[(ci * 5 + k) % INTERACTION_TYPES.len()],
                    days_ago: c.activity_days + (k as u16) * (4 + (ci % 5) as u16 * 3),
                });
            }
        }
        out.sort_by_key(|a| a.days_ago);
        out
    })
}

/// A Company's Last Interaction (date, label) and days since it: its newest Activity, or what the
/// New Company form stored for a Company with no Activities.
pub fn last_interaction(c: &Company) -> (String, &'static str, u16) {
    match newest(&c.id) {
        Some(a) => (a.date(), a.label, a.days_ago),
        None => (
            c.last_interaction.date.to_owned(),
            c.last_interaction.label,
            c.activity_days,
        ),
    }
}

/// A Company's newest Activity; `None` for one added with the New Company form.
pub fn newest(company_id: &str) -> Option<&'static Activity> {
    activities().iter().find(|a| a.company.id == company_id)
}

/// The feed's filters: page state in the query string (ADR 0001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FeedFilters {
    /// An Owner's name; `None` is all Owners.
    pub owner: Option<&'static str>,
    /// `None` is every kind.
    pub kind: Option<Kind>,
    /// The Activity Window in days.
    pub window: u16,
}

impl Default for FeedFilters {
    fn default() -> Self {
        FeedFilters {
            owner: None,
            kind: None,
            window: 90,
        }
    }
}

impl FeedFilters {
    /// Reads the query values; anything unknown falls back to its default.
    pub fn parse(owner: Option<&str>, kind: Option<&str>, window: Option<&str>) -> Self {
        FeedFilters {
            owner: OWNERS
                .iter()
                .map(|o| o.name.as_str())
                .find(|n| Some(*n) == owner),
            kind: Kind::ALL.into_iter().find(|k| Some(k.label()) == kind),
            window: ACTIVITY_WINDOWS
                .into_iter()
                .find(|w| window.and_then(|v| v.parse().ok()) == Some(*w))
                .unwrap_or(FeedFilters::default().window),
        }
    }

    /// The feed URL, leaving out defaults: `/activities?type=Call`.
    pub fn href(&self) -> String {
        let mut pairs = Vec::new();
        if let Some(owner) = self.owner {
            pairs.push(format!("owner={}", encode(owner)));
        }
        if let Some(kind) = self.kind {
            pairs.push(format!("type={}", kind.label()));
        }
        if self.window != FeedFilters::default().window {
            pairs.push(format!("window={}", self.window));
        }
        if pairs.is_empty() {
            "/activities".to_owned()
        } else {
            format!("/activities?{}", pairs.join("&"))
        }
    }
}

/// The Activities the feed shows, newest first.
pub fn filter_activities(f: &FeedFilters) -> Vec<&'static Activity> {
    activities()
        .iter()
        .filter(|a| f.owner.is_none_or(|o| a.owner() == o))
        .filter(|a| f.kind.is_none_or(|k| a.kind == k))
        .filter(|a| a.days_ago <= f.window)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::companies::{Filters, day_number, filter_companies};

    #[test]
    fn feed_filters_narrow_and_round_trip() {
        let all = filter_activities(&FeedFilters::default());
        assert!(all.windows(2).all(|w| w[0].days_ago <= w[1].days_ago));
        assert!(all.iter().all(|a| a.days_ago <= 90));
        for kind in Kind::ALL {
            let f = FeedFilters {
                kind: Some(kind),
                ..FeedFilters::default()
            };
            let rows = filter_activities(&f);
            assert!(
                !rows.is_empty() && rows.iter().all(|a| a.kind == kind),
                "{kind:?}"
            );
        }
        let noah = filter_activities(&FeedFilters::parse(Some("Noah Lee"), None, None));
        assert!(!noah.is_empty() && noah.iter().all(|a| a.owner() == "Noah Lee"));
        let week = filter_activities(&FeedFilters::parse(None, None, Some("7")));
        assert!(!week.is_empty() && week.len() < all.len());
        assert!(week.iter().all(|a| a.days_ago <= 7));
        let f = FeedFilters::parse(Some("Noah Lee"), Some("Email"), Some("30"));
        assert_eq!(
            f.href(),
            "/activities?owner=Noah%20Lee&type=Email&window=30"
        );
        assert_eq!(
            FeedFilters::parse(Some("Nobody"), Some("Fax"), Some("45")),
            FeedFilters::default()
        );
        assert_eq!(FeedFilters::default().href(), "/activities");
    }

    #[test]
    fn iso_date_inverts_day_number() {
        for iso in [
            "1970-01-01",
            "2024-02-29",
            "2026-09-14",
            "2026-12-31",
            "2027-01-01",
        ] {
            assert_eq!(iso_date(day_number(iso).unwrap()), iso);
        }
    }

    #[test]
    fn last_interaction_is_the_newest_activity() {
        for c in COMPANIES.iter() {
            let mine: Vec<_> = activities()
                .iter()
                .filter(|a| a.company.id == c.id)
                .collect();
            assert!((3..=6).contains(&mine.len()), "{}: {}", c.id, mine.len());
            let a = newest(&c.id).unwrap();
            assert!(mine.iter().all(|m| m.days_ago >= a.days_ago));
            assert_eq!(a.days_ago, c.activity_days, "{}", c.id);
            assert_eq!(a.date(), c.last_interaction.date, "{}", c.id);
            assert_eq!(a.label, c.last_interaction.label, "{}", c.id);
        }
    }

    #[test]
    fn activity_windows_keep_the_same_rows() {
        // Each window shows exactly the Companies whose newest Activity falls inside it.
        for window in ACTIVITY_WINDOWS {
            let rows = filter_companies(
                COMPANIES.to_vec(),
                &Filters {
                    window,
                    ..Filters::default()
                },
                &OWNERS[..],
            );
            let mut ids: Vec<_> = rows.iter().map(|c| c.id.as_str()).collect();
            let mut want: Vec<_> = COMPANIES
                .iter()
                .filter(|c| newest(&c.id).unwrap().days_ago <= window)
                .map(|c| c.id.as_str())
                .collect();
            ids.sort_unstable();
            want.sort_unstable();
            assert_eq!(ids, want, "{window}");
        }
    }
}
