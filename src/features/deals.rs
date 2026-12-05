//! Deals and their Phases (see GLOSSARY.md). The demo Deals are built from each built-in
//! Company's figures, so its open Deals add up to its Open Deals and Pipeline Value.

use std::sync::OnceLock;

use crate::features::companies::{COMPANIES, Company, OWNERS, Segment, Tag, encode};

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
    pub phase: Phase,
}

impl Deal {
    /// The Company's Owner.
    pub fn owner(&self) -> &'static str {
        self.company.owner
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
    DEALS.get_or_init(|| build(&COMPANIES))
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
                phase: OPEN[(ci + i) % OPEN.len()],
            });
        }
        let won = ci % 2 == 0;
        out.push(Deal {
            company: c,
            name: "First contract",
            value: share.max(25_000),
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
            owner: OWNERS.iter().map(|o| o.name).find(|n| Some(*n) == owner),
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

/// The Deals Board badge.
pub fn open_deal_count() -> usize {
    deals().iter().filter(|d| d.phase.is_open()).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_deals_add_up_to_each_companys_figures() {
        for c in &COMPANIES {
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
        for c in &COMPANIES {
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
        for c in &COMPANIES {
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
}
