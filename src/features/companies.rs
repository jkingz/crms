//! Companies, Owners and Tags, converted from crmx's built-in data (see GLOSSARY.md).
//! Until M8 this is the only data source.
//!
//! Cleaned to the glossary: every Company has exactly one Segment. crmx had five with
//! none (United Airlines, Apple: Enterprise; Shopify, Zoom, HubSpot: Mid-Market, assigned
//! by size) and three with two (Intercom, Snowflake: Mid-Market dropped; Google: Enterprise
//! dropped, so the first listed is kept).

use topcoat::asset::{Asset, asset};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Segment {
    Enterprise,
    MidMarket,
    Smb,
    Strategic,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    NewLogo,
    Upsell,
    Expansion,
    Renewal,
    Pilot,
    CoSell,
    LandAndExpand,
}

/// A Company's Segment or one of its Stages, shown as a coloured label.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag {
    Segment(Segment),
    Stage(Stage),
}

/// The colour family of a Tag; each maps to the `--tag-<tone>-*` tokens in `styles.css`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Blue,
    Purple,
    Green,
    Moss,
    Red,
    Orange,
    Amber,
    Teal,
    Yellow,
}

impl Tag {
    pub fn label(self) -> &'static str {
        match self {
            Tag::Segment(Segment::Enterprise) => "Enterprise",
            Tag::Segment(Segment::MidMarket) => "Mid-Market",
            Tag::Segment(Segment::Smb) => "SMB",
            Tag::Segment(Segment::Strategic) => "Strategic",
            Tag::Stage(Stage::NewLogo) => "New Logo",
            Tag::Stage(Stage::Upsell) => "Upsell",
            Tag::Stage(Stage::Expansion) => "Expansion",
            Tag::Stage(Stage::Renewal) => "Renewal",
            Tag::Stage(Stage::Pilot) => "Pilot",
            Tag::Stage(Stage::CoSell) => "Co-Sell",
            Tag::Stage(Stage::LandAndExpand) => "Land & Expand",
        }
    }

    pub fn tone(self) -> Tone {
        match self {
            Tag::Segment(Segment::Enterprise) => Tone::Blue,
            Tag::Segment(Segment::MidMarket) => Tone::Moss,
            Tag::Segment(Segment::Smb) => Tone::Yellow,
            Tag::Segment(Segment::Strategic) => Tone::Red,
            Tag::Stage(Stage::NewLogo | Stage::Expansion | Stage::Renewal) => Tone::Green,
            Tag::Stage(Stage::Upsell) => Tone::Purple,
            Tag::Stage(Stage::Pilot) => Tone::Orange,
            Tag::Stage(Stage::CoSell) => Tone::Amber,
            Tag::Stage(Stage::LandAndExpand) => Tone::Teal,
        }
    }
}

pub struct Owner {
    pub name: &'static str,
    pub avatar: Asset,
}

pub struct Interaction {
    /// ISO date, `YYYY-MM-DD`.
    pub date: &'static str,
    pub label: &'static str,
}

pub struct Company {
    pub name: &'static str,
    /// In display order; exactly one is a Segment.
    pub tags: &'static [Tag],
    /// An [`Owner`] name.
    pub owner: &'static str,
    pub open_deals: u32,
    pub pipeline_value: u64,
    /// Percent, 0 to 100.
    pub win_probability: u8,
    pub trend: [u8; 14],
    pub last_interaction: Interaction,
}

/// The Current User; not one of the Owners. Same picture as crmx's `jensen.png`.
pub static CURRENT_USER: Owner = Owner {
    name: "Jensen Ackles",
    avatar: asset!("../../assets/avatars/avatar-1.png"),
};

pub fn owner(name: &str) -> &'static Owner {
    OWNERS.iter().find(|o| o.name == name).unwrap_or(&OWNERS[0])
}

/// Splits Tags into the ones shown in a row and a count of the rest: at most two, within a
/// 20-character budget, but always at least one (crmx's `splitTags`).
pub fn split_tags(tags: &[Tag]) -> (&[Tag], usize) {
    let mut used = 0;
    let mut shown = 0;
    for tag in tags {
        let len = tag.label().chars().count();
        if shown == 2 || used + len > 20 {
            break;
        }
        used += len;
        shown += 1;
    }
    let shown = shown.max(tags.len().min(1));
    (&tags[..shown], tags.len() - shown)
}

/// `420000` -> `"420,000"`.
pub fn format_money(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `"2026-02-21"` -> `"Feb 21"` (crmx abbreviates September to "Sept").
pub fn format_date(iso: &str) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec",
    ];
    let mut parts = iso
        .split('-')
        .skip(1)
        .map(|p| p.parse::<usize>().unwrap_or(1));
    let (month, day) = (parts.next().unwrap_or(1), parts.next().unwrap_or(1));
    format!("{} {}", MONTHS[month.clamp(1, 12) - 1], day)
}

pub static OWNERS: [Owner; 18] = [
    Owner {
        name: "Sarah Nguyen",
        avatar: asset!("../../assets/avatars/avatar-1.png"),
    },
    Owner {
        name: "James Taylor",
        avatar: asset!("../../assets/avatars/avatar-2.png"),
    },
    Owner {
        name: "Maria Keller",
        avatar: asset!("../../assets/avatars/avatar-3.png"),
    },
    Owner {
        name: "Nia Jameson",
        avatar: asset!("../../assets/avatars/avatar-4.png"),
    },
    Owner {
        name: "Alex Santos",
        avatar: asset!("../../assets/avatars/avatar-5.png"),
    },
    Owner {
        name: "Mark Darnalds",
        avatar: asset!("../../assets/avatars/avatar-6.png"),
    },
    Owner {
        name: "Drew Nash",
        avatar: asset!("../../assets/avatars/avatar-7.png"),
    },
    Owner {
        name: "Lina Wong",
        avatar: asset!("../../assets/avatars/avatar-8.png"),
    },
    Owner {
        name: "Jamie Fox",
        avatar: asset!("../../assets/avatars/avatar-9.png"),
    },
    Owner {
        name: "Kate Chen",
        avatar: asset!("../../assets/avatars/avatar-10.png"),
    },
    Owner {
        name: "Ricky Brown",
        avatar: asset!("../../assets/avatars/avatar-1.png"),
    },
    Owner {
        name: "Hannah Mills",
        avatar: asset!("../../assets/avatars/avatar-2.png"),
    },
    Owner {
        name: "Emma Green",
        avatar: asset!("../../assets/avatars/avatar-3.png"),
    },
    Owner {
        name: "Oliver Chan",
        avatar: asset!("../../assets/avatars/avatar-4.png"),
    },
    Owner {
        name: "Ava Brooks",
        avatar: asset!("../../assets/avatars/avatar-5.png"),
    },
    Owner {
        name: "Noah Lee",
        avatar: asset!("../../assets/avatars/avatar-6.png"),
    },
    Owner {
        name: "Grace Miller",
        avatar: asset!("../../assets/avatars/avatar-7.png"),
    },
    Owner {
        name: "Chloe Park",
        avatar: asset!("../../assets/avatars/avatar-8.png"),
    },
];

pub static COMPANIES: [Company; 18] = [
    Company {
        name: "LVMH",
        tags: &[
            Tag::Segment(Segment::Enterprise),
            Tag::Stage(Stage::Upsell),
            Tag::Stage(Stage::Expansion),
            Tag::Stage(Stage::Renewal),
        ],
        owner: "Sarah Nguyen",
        open_deals: 7,
        pipeline_value: 420000,
        win_probability: 70,
        trend: [4, 4, 10, 3, 2, 4, 7, 4, 11, 4, 11, 7, 4, 14],
        last_interaction: Interaction {
            date: "2026-02-21",
            label: "QBR Call",
        },
    },
    Company {
        name: "Disney",
        tags: &[
            Tag::Segment(Segment::Enterprise),
            Tag::Stage(Stage::NewLogo),
        ],
        owner: "James Taylor",
        open_deals: 4,
        pipeline_value: 311242,
        win_probability: 51,
        trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
        last_interaction: Interaction {
            date: "2026-02-22",
            label: "Demo",
        },
    },
    Company {
        name: "Paypal",
        tags: &[Tag::Segment(Segment::Enterprise)],
        owner: "Maria Keller",
        open_deals: 5,
        pipeline_value: 124232,
        win_probability: 22,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-03-12",
            label: "Security",
        },
    },
    Company {
        name: "United Airlines",
        tags: &[
            Tag::Segment(Segment::Enterprise),
            Tag::Stage(Stage::Renewal),
        ],
        owner: "Nia Jameson",
        open_deals: 2,
        pipeline_value: 221231,
        win_probability: 77,
        trend: [4, 4, 5, 12, 5, 7, 11, 3, 11, 3, 11, 3, 7, 14],
        last_interaction: Interaction {
            date: "2026-03-17",
            label: "Legal",
        },
    },
    Company {
        name: "Apple",
        tags: &[Tag::Segment(Segment::Enterprise), Tag::Stage(Stage::Pilot)],
        owner: "Alex Santos",
        open_deals: 6,
        pipeline_value: 530111,
        win_probability: 82,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-03-12",
            label: "Exec",
        },
    },
    Company {
        name: "Microsoft",
        tags: &[
            Tag::Segment(Segment::Strategic),
            Tag::Stage(Stage::Expansion),
        ],
        owner: "Mark Darnalds",
        open_deals: 8,
        pipeline_value: 320222,
        win_probability: 86,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-03-15",
            label: "Pilot",
        },
    },
    Company {
        name: "Airbnb",
        tags: &[
            Tag::Stage(Stage::Upsell),
            Tag::Stage(Stage::Expansion),
            Tag::Segment(Segment::Smb),
            Tag::Stage(Stage::Pilot),
        ],
        owner: "Drew Nash",
        open_deals: 3,
        pipeline_value: 122230,
        win_probability: 51,
        trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
        last_interaction: Interaction {
            date: "2026-03-18",
            label: "Pricing",
        },
    },
    Company {
        name: "Intercom",
        tags: &[Tag::Segment(Segment::Enterprise)],
        owner: "Lina Wong",
        open_deals: 5,
        pipeline_value: 230112,
        win_probability: 61,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-03-28",
            label: "Product",
        },
    },
    Company {
        name: "Attio",
        tags: &[
            Tag::Segment(Segment::MidMarket),
            Tag::Stage(Stage::Upsell),
            Tag::Stage(Stage::Renewal),
            Tag::Stage(Stage::CoSell),
        ],
        owner: "Jamie Fox",
        open_deals: 2,
        pipeline_value: 420222,
        win_probability: 38,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-06-14",
            label: "Pricing",
        },
    },
    Company {
        name: "Google",
        tags: &[
            Tag::Segment(Segment::Smb),
            Tag::Stage(Stage::Expansion),
            Tag::Stage(Stage::Pilot),
        ],
        owner: "Kate Chen",
        open_deals: 8,
        pipeline_value: 112277,
        win_probability: 24,
        trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
        last_interaction: Interaction {
            date: "2026-06-07",
            label: "Renewal",
        },
    },
    Company {
        name: "Netflix",
        tags: &[Tag::Segment(Segment::MidMarket)],
        owner: "Ricky Brown",
        open_deals: 3,
        pipeline_value: 221221,
        win_probability: 72,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-06-18",
            label: "Pilot",
        },
    },
    Company {
        name: "Spotify",
        tags: &[
            Tag::Stage(Stage::LandAndExpand),
            Tag::Stage(Stage::Expansion),
            Tag::Segment(Segment::Strategic),
        ],
        owner: "Hannah Mills",
        open_deals: 5,
        pipeline_value: 170991,
        win_probability: 55,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-07-01",
            label: "Expansion",
        },
    },
    Company {
        name: "Shopify",
        tags: &[
            Tag::Segment(Segment::MidMarket),
            Tag::Stage(Stage::CoSell),
            Tag::Stage(Stage::Expansion),
        ],
        owner: "Emma Green",
        open_deals: 9,
        pipeline_value: 139007,
        win_probability: 45,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-07-18",
            label: "Renewal",
        },
    },
    Company {
        name: "Zoom",
        tags: &[
            Tag::Segment(Segment::MidMarket),
            Tag::Stage(Stage::Expansion),
            Tag::Stage(Stage::LandAndExpand),
            Tag::Stage(Stage::Renewal),
        ],
        owner: "Oliver Chan",
        open_deals: 8,
        pipeline_value: 289921,
        win_probability: 38,
        trend: [4, 4, 5, 12, 5, 7, 11, 3, 11, 3, 11, 3, 7, 14],
        last_interaction: Interaction {
            date: "2026-08-08",
            label: "Partner",
        },
    },
    Company {
        name: "Slack",
        tags: &[Tag::Segment(Segment::MidMarket), Tag::Stage(Stage::CoSell)],
        owner: "Ava Brooks",
        open_deals: 4,
        pipeline_value: 333221,
        win_probability: 23,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-08-12",
            label: "Discovery",
        },
    },
    Company {
        name: "Stripe",
        tags: &[
            Tag::Stage(Stage::Expansion),
            Tag::Segment(Segment::Smb),
            Tag::Stage(Stage::Upsell),
            Tag::Stage(Stage::Pilot),
        ],
        owner: "Noah Lee",
        open_deals: 3,
        pipeline_value: 442231,
        win_probability: 44,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-09-09",
            label: "Demo",
        },
    },
    Company {
        name: "Snowflake",
        tags: &[Tag::Segment(Segment::Enterprise)],
        owner: "Grace Miller",
        open_deals: 6,
        pipeline_value: 520000,
        win_probability: 24,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-09-11",
            label: "Pricing",
        },
    },
    Company {
        name: "Hubspot",
        tags: &[
            Tag::Segment(Segment::MidMarket),
            Tag::Stage(Stage::Expansion),
            Tag::Stage(Stage::CoSell),
            Tag::Stage(Stage::Renewal),
            Tag::Stage(Stage::Pilot),
        ],
        owner: "Chloe Park",
        open_deals: 2,
        pipeline_value: 210123,
        win_probability: 52,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-09-18",
            label: "QBR Call",
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_company_has_exactly_one_segment() {
        for company in &COMPANIES {
            let segments = company
                .tags
                .iter()
                .filter(|t| matches!(t, Tag::Segment(_)))
                .count();
            assert_eq!(segments, 1, "{}", company.name);
        }
    }

    #[test]
    fn every_company_owner_exists() {
        for company in &COMPANIES {
            assert_eq!(owner(company.owner).name, company.owner);
        }
    }

    #[test]
    fn formats() {
        assert_eq!(format_money(420000), "420,000");
        assert_eq!(format_money(999), "999");
        assert_eq!(format_date("2026-09-03"), "Sept 3");
    }

    #[test]
    fn split_tags_matches_crmx() {
        // LVMH: Enterprise, Upsell, Expansion, Renewal
        let (shown, hidden) = split_tags(COMPANIES[0].tags);
        assert_eq!((shown.len(), hidden), (2, 2));
    }
}
