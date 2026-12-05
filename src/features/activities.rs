//! Activities logged with a Company (see GLOSSARY.md); their kinds come with the feed (#65).
//! A built-in Company's Last Interaction and Activity Window count are its newest Activity;
//! the tests below hold the stored values to that.

use std::sync::OnceLock;

use crate::features::companies::{
    COMPANIES, Company, INTERACTION_TYPES, TODAY, day_number, iso_date,
};

pub struct Activity {
    pub company: &'static Company,
    /// What it was about, as in a Last Interaction: `Demo`, `Pricing`, …
    pub label: &'static str,
    /// Days before the demo's [`TODAY`].
    pub days_ago: u16,
}

impl Activity {
    /// `YYYY-MM-DD`.
    pub fn date(&self) -> String {
        iso_date(day_number(TODAY).expect("TODAY is a valid date") - i64::from(self.days_ago))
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
                label: c.last_interaction.label,
                days_ago: c.activity_days,
            });
            for k in 1..=(2 + ci % 4) {
                out.push(Activity {
                    company: c,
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
    match newest(c.id) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::companies::{ACTIVITY_WINDOWS, Filters, filter_companies};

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
        for c in &COMPANIES {
            let mine: Vec<_> = activities()
                .iter()
                .filter(|a| a.company.id == c.id)
                .collect();
            assert!((3..=6).contains(&mine.len()), "{}: {}", c.id, mine.len());
            let a = newest(c.id).unwrap();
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
            let rows = filter_companies(&Filters {
                window,
                ..Filters::default()
            });
            let mut ids: Vec<_> = rows.iter().map(|c| c.id).collect();
            let mut want: Vec<_> = COMPANIES
                .iter()
                .filter(|c| newest(c.id).unwrap().days_ago <= window)
                .map(|c| c.id)
                .collect();
            ids.sort_unstable();
            want.sort_unstable();
            assert_eq!(ids, want, "{window}");
        }
    }
}
