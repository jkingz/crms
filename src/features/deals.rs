//! Deals and their Phases (see GLOSSARY.md). The demo Deals are built from each built-in
//! Company's figures, so its open Deals add up to its Open Deals and Pipeline Value.

use std::sync::OnceLock;

use crate::features::companies::{
    COMPANIES, Company, OWNERS, Segment, TODAY, Tag, day_number, encode, today,
};

/// Where a Deal is in the pipeline: the first three are open, Won and Lost are closed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Discovery,
    Evaluation,
    Procurement,
    Won,
    Lost,
}

impl Phase {
    /// In board order.
    pub const ALL: [Phase; 5] = [
        Phase::Discovery,
        Phase::Evaluation,
        Phase::Procurement,
        Phase::Won,
        Phase::Lost,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Phase::Discovery => "Discovery",
            Phase::Evaluation => "Evaluation",
            Phase::Procurement => "Procurement",
            Phase::Won => "Won",
            Phase::Lost => "Lost",
        }
    }

    pub fn is_open(self) -> bool {
        !matches!(self, Phase::Won | Phase::Lost)
    }
}

pub struct Deal {
    pub company: &'static Company,
    pub name: &'static str,
    pub value: u64,
    /// Percent, 0 to 100: the Company's for an open Deal, 100 if Won, 0 if Lost.
    pub win_probability: u8,
    /// Days from the demo's [`TODAY`]; negative is in the past.
    pub close_in_days: i32,
    pub phase: Phase,
}

impl Deal {
    /// The Company's Owner.
    pub fn owner(&self) -> &'static str {
        &self.company.owner
    }

    /// The close date as days since 1970-01-01.
    pub fn close_day(&self) -> i64 {
        today() + i64::from(self.close_in_days)
    }
}

/// At least as many as the most Open Deals any Company has (9), so names don't repeat.
const NAMES: [&str; 10] = [
    "Platform rollout",
    "Seat expansion",
    "Security add-on",
    "Analytics tier",
    "Multi-year renewal",
    "Regional pilot",
    "Data residency",
    "Support upgrade",
    "API access",
    "Training package",
];

const OPEN: [Phase; 3] = [Phase::Discovery, Phase::Evaluation, Phase::Procurement];

// shortcut: Companies added with the New Company form have no Deals; add a Deals table when
// Deals can be created.
/// Every Deal, built once from the built-in Companies.
pub fn deals() -> &'static [Deal] {
    static DEALS: OnceLock<Vec<Deal>> = OnceLock::new();
    DEALS.get_or_init(|| build(&COMPANIES[..]))
}

fn build(companies: &'static [Company]) -> Vec<Deal> {
    let mut out = Vec::new();
    for (ci, c) in companies.iter().enumerate() {
        let n = u64::from(c.open_deals);
        let share = c.pipeline_value.checked_div(n).unwrap_or(0);
        for i in 0..c.open_deals as usize {
            out.push(Deal {
                company: c,
                name: NAMES[i % NAMES.len()],
                // Equal shares; the first takes the remainder, so they sum to Pipeline Value.
                value: if i == 0 {
                    c.pipeline_value - share * (n - 1)
                } else {
                    share
                },
                win_probability: c.win_probability,
                close_in_days: 7 + ((ci * 17 + i * 41) % 170) as i32,
                phase: OPEN[(ci + i) % OPEN.len()],
            });
        }
        let won = ci % 2 == 0;
        out.push(Deal {
            company: c,
            name: "First contract",
            value: share.max(25_000),
            win_probability: if won { 100 } else { 0 },
            close_in_days: -(5 + ((ci * 13) % 80) as i32),
            phase: if won { Phase::Won } else { Phase::Lost },
        });
    }
    out
}

/// The Deals the board shows: `None` is every Owner or Segment.
pub fn filter_deals(owner: Option<&str>, segment: Option<Segment>) -> Vec<&'static Deal> {
    deals()
        .iter()
        .filter(|d| owner.is_none_or(|o| d.owner() == o))
        .filter(|d| segment.is_none_or(|s| d.company.tags.contains(&Tag::Segment(s))))
        .collect()
}

/// The Owner and Segment filters of the Deals Board and Contacts: page state in the query
/// string (ADR 0001).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct BoardFilters {
    /// An Owner's name; `None` is all Owners.
    pub owner: Option<&'static str>,
    /// `None` is any Segment.
    pub segment: Option<Segment>,
}

/// The Segments, in [`Tag::ALL`] order.
pub fn segments() -> impl Iterator<Item = Segment> {
    Tag::ALL.into_iter().filter_map(|t| match t {
        Tag::Segment(s) => Some(s),
        Tag::Stage(_) => None,
    })
}

impl BoardFilters {
    /// Reads the query values; anything unknown falls back to its default.
    pub fn parse(owner: Option<&str>, segment: Option<&str>) -> Self {
        BoardFilters {
            owner: OWNERS
                .iter()
                .map(|o| o.name.as_str())
                .find(|n| Some(*n) == owner),
            segment: segments().find(|s| Some(Tag::Segment(*s).label()) == segment),
        }
    }

    /// The board URL, leaving out defaults: `/deals?owner=Noah%20Lee`.
    pub fn href(&self) -> String {
        self.href_at("/deals")
    }

    /// These filters on the page at `path`.
    pub fn href_at(&self, path: &str) -> String {
        let mut pairs = Vec::new();
        if let Some(owner) = self.owner {
            pairs.push(format!("owner={}", encode(owner)));
        }
        if let Some(segment) = self.segment {
            pairs.push(format!("segment={}", encode(Tag::Segment(segment).label())));
        }
        if pairs.is_empty() {
            path.to_owned()
        } else {
            format!("{path}?{}", pairs.join("&"))
        }
    }

    /// [`BoardFilters::href`] with a Company Detail open.
    pub fn href_with_company(&self, id: &str) -> String {
        with_company(&self.href(), id)
    }
}

/// `href` with a Company Detail open.
pub fn with_company(href: &str, id: &str) -> String {
    let sep = if href.contains('?') { '&' } else { '?' };
    format!("{href}{sep}company={}", encode(id))
}

/// A calendar quarter, `q` from 1 to 4.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Quarter {
    pub year: i32,
    pub q: u8,
}

impl Quarter {
    /// The quarter holding the demo's [`TODAY`].
    #[expect(
        clippy::expect_used,
        reason = "TODAY is a compiled-in date; a test checks the quarter it falls in"
    )]
    pub fn current() -> Self {
        let year = TODAY[0..4].parse().expect("TODAY is a valid date");
        let month: u8 = TODAY[5..7].parse().expect("TODAY is a valid date");
        Quarter {
            year,
            q: (month - 1) / 3 + 1,
        }
    }

    /// `n` quarters later (earlier when negative).
    pub fn offset(self, n: i32) -> Self {
        let i = self.year * 4 + i32::from(self.q) - 1 + n;
        Quarter {
            year: i.div_euclid(4),
            q: i.rem_euclid(4) as u8 + 1,
        }
    }

    /// The quarters the Forecast offers: last, this and the next two, which hold every Deal.
    pub fn choices() -> [Quarter; 4] {
        let now = Quarter::current();
        [now.offset(-1), now, now.offset(1), now.offset(2)]
    }

    /// Reads `?quarter=`; anything but a choice falls back to the current quarter.
    pub fn parse(slug: Option<&str>) -> Self {
        Quarter::choices()
            .into_iter()
            .find(|q| Some(q.slug().as_str()) == slug)
            .unwrap_or_else(Quarter::current)
    }

    /// The value in `?quarter=`: `2026-Q3`.
    pub fn slug(self) -> String {
        format!("{}-Q{}", self.year, self.q)
    }

    pub fn label(self) -> String {
        format!("Q{} {}", self.q, self.year)
    }

    pub fn href(self) -> String {
        if self == Quarter::current() {
            "/forecast".to_owned()
        } else {
            format!("/forecast?quarter={}", self.slug())
        }
    }

    #[expect(
        clippy::expect_used,
        reason = "the first day of a quarter in a parsed year is always a valid date"
    )]
    fn start(self) -> i64 {
        let month = self.q * 3 - 2;
        day_number(&format!("{:04}-{month:02}-01", self.year)).expect("a valid quarter start")
    }

    /// Whether a day (since 1970-01-01) falls in this quarter.
    pub fn contains(self, day: i64) -> bool {
        (self.start()..self.offset(1).start()).contains(&day)
    }
}

/// One Forecast row: an Owner's Deals closing in a quarter.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ForecastRow {
    pub owner: &'static str,
    /// Summed value of open Deals.
    pub open: u64,
    /// Open value times Win Probability, in whole dollars.
    pub weighted: u64,
    /// Summed value of Won Deals.
    pub won: u64,
}

/// One row per Owner with an open or Won Deal closing in `quarter` (in [`OWNERS`] order), and the total.
pub fn forecast(quarter: Quarter) -> (Vec<ForecastRow>, ForecastRow) {
    let rows: Vec<ForecastRow> = OWNERS
        .iter()
        .filter_map(|o| {
            let mine: Vec<_> = deals()
                .iter()
                .filter(|d| d.owner() == o.name && quarter.contains(d.close_day()))
                .collect();
            let open = mine.iter().filter(|d| d.phase.is_open());
            let row = ForecastRow {
                owner: &o.name,
                open: open.clone().map(|d| d.value).sum(),
                weighted: open
                    .map(|d| d.value * u64::from(d.win_probability))
                    .sum::<u64>()
                    / 100,
                won: mine
                    .iter()
                    .filter(|d| d.phase == Phase::Won)
                    .map(|d| d.value)
                    .sum(),
            };
            // A quarter with only Lost Deals adds nothing to forecast.
            (row.open + row.won > 0).then_some(row)
        })
        .collect();
    let total = rows
        .iter()
        .fold(ForecastRow::default(), |t, r| ForecastRow {
            owner: "",
            open: t.open + r.open,
            weighted: t.weighted + r.weighted,
            won: t.won + r.won,
        });
    (rows, total)
}

/// The Deals Board badge.
pub fn open_deal_count() -> usize {
    deals().iter().filter(|d| d.phase.is_open()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_deals_add_up_to_each_companys_figures() {
        for c in COMPANIES.iter() {
            let open: Vec<_> = deals()
                .iter()
                .filter(|d| d.company.id == c.id && d.phase.is_open())
                .collect();
            assert_eq!(open.len(), c.open_deals as usize, "{}", c.id);
            assert_eq!(
                open.iter().map(|d| d.value).sum::<u64>(),
                c.pipeline_value,
                "{}",
                c.id
            );
        }
    }

    #[test]
    fn every_company_has_one_closed_deal_and_every_phase_is_used() {
        for c in COMPANIES.iter() {
            let closed = deals()
                .iter()
                .filter(|d| d.company.id == c.id && !d.phase.is_open())
                .count();
            assert_eq!(closed, 1, "{}", c.id);
        }
        for phase in Phase::ALL {
            assert!(deals().iter().any(|d| d.phase == phase), "{phase:?}");
        }
        let open: u32 = COMPANIES.iter().map(|c| c.open_deals).sum();
        assert_eq!(open_deal_count(), open as usize);
    }

    #[test]
    fn a_companys_deal_names_dont_repeat() {
        for c in COMPANIES.iter() {
            let mut names: Vec<_> = deals()
                .iter()
                .filter(|d| d.company.id == c.id && d.phase.is_open())
                .map(|d| d.name)
                .collect();
            let n = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), n, "{}", c.id);
        }
    }

    #[test]
    fn filters_by_owner_and_segment() {
        let noah = filter_deals(Some("Noah Lee"), None);
        assert!(!noah.is_empty() && noah.iter().all(|d| d.owner() == "Noah Lee"));
        let smb = filter_deals(None, Some(Segment::Smb));
        assert!(!smb.is_empty());
        assert!(
            smb.iter()
                .all(|d| d.company.tags.contains(&Tag::Segment(Segment::Smb)))
        );
        assert!(filter_deals(Some("Nobody"), None).is_empty());
    }

    #[test]
    fn board_filters_round_trip_and_ignore_junk() {
        assert_eq!(BoardFilters::default().href(), "/deals");
        let f = BoardFilters::parse(Some("Noah Lee"), Some("Mid-Market"));
        assert_eq!(f.href(), "/deals?owner=Noah%20Lee&segment=Mid-Market");
        assert_eq!(
            f.href_with_company("apple"),
            "/deals?owner=Noah%20Lee&segment=Mid-Market&company=apple"
        );
        assert_eq!(
            BoardFilters::default().href_with_company("apple"),
            "/deals?company=apple"
        );
        // A Stage is not a Segment.
        assert_eq!(
            BoardFilters::parse(Some("Nobody"), Some("Pilot")),
            BoardFilters::default()
        );
    }

    #[test]
    fn quarters_step_across_years_and_bucket_by_close_date() {
        let q4 = Quarter { year: 2026, q: 4 };
        assert_eq!(q4.offset(1), Quarter { year: 2027, q: 1 });
        assert_eq!(q4.offset(-4), Quarter { year: 2025, q: 4 });
        let q3 = Quarter { year: 2026, q: 3 };
        assert!(q3.contains(day_number("2026-09-30").unwrap()));
        assert!(!q3.contains(day_number("2026-10-01").unwrap()));
        assert!(q4.contains(day_number("2026-10-01").unwrap()));
        assert!(!q3.contains(day_number("2026-06-30").unwrap()));
        assert_eq!(Quarter::current(), q3); // TODAY is 2026-09-14
        assert_eq!(Quarter::parse(Some("2026-Q4")), q4);
        assert_eq!(Quarter::parse(Some("1999-Q1")), q3);
        assert_eq!(Quarter::parse(None).href(), "/forecast");
        assert_eq!(q4.href(), "/forecast?quarter=2026-Q4");
        // Every Deal closes in exactly one offered quarter.
        for d in deals() {
            let n = Quarter::choices()
                .into_iter()
                .filter(|q| q.contains(d.close_day()))
                .count();
            assert_eq!(n, 1, "{} {}", d.company.id, d.name);
        }
    }

    #[test]
    fn forecast_sums_open_weighted_and_won_per_owner() {
        for quarter in Quarter::choices() {
            let (rows, total) = forecast(quarter);
            for r in &rows {
                let mine: Vec<_> = deals()
                    .iter()
                    .filter(|d| d.owner() == r.owner && quarter.contains(d.close_day()))
                    .collect();
                let open: u64 = mine
                    .iter()
                    .filter(|d| d.phase.is_open())
                    .map(|d| d.value)
                    .sum();
                assert_eq!(r.open, open);
                assert!(r.weighted <= r.open);
                let won: u64 = mine
                    .iter()
                    .filter(|d| d.phase == Phase::Won)
                    .map(|d| d.value)
                    .sum();
                assert_eq!(r.won, won);
            }
            assert_eq!(total.open, rows.iter().map(|r| r.open).sum::<u64>());
            assert_eq!(total.weighted, rows.iter().map(|r| r.weighted).sum::<u64>());
            assert_eq!(total.won, rows.iter().map(|r| r.won).sum::<u64>());
        }
        // Across the offered quarters, open value is every Company's Pipeline Value.
        let open: u64 = Quarter::choices()
            .into_iter()
            .map(|q| forecast(q).1.open)
            .sum();
        assert_eq!(
            open,
            COMPANIES.iter().map(|c| c.pipeline_value).sum::<u64>()
        );
    }

    #[test]
    fn weighted_is_value_times_win_probability() {
        // A Company's open Deals share its Win Probability, so Weighted is about value x percent.
        let (rows, _) = forecast(Quarter::current());
        let r = rows
            .iter()
            .find(|r| r.open > 0 && COMPANIES.iter().filter(|c| c.owner == r.owner).count() == 1)
            .expect("an Owner of one Company with open Deals");
        let c = COMPANIES.iter().find(|c| c.owner == r.owner).unwrap();
        let expected = r.open * u64::from(c.win_probability) / 100;
        assert!(
            r.weighted.abs_diff(expected) <= 1,
            "{} vs {expected}",
            r.weighted
        );
    }
}
