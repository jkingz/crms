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
    /// Segments, then Stages, in crmx's order; the Stage filter offers all of them.
    pub const ALL: [Tag; 11] = [
        Tag::Segment(Segment::Enterprise),
        Tag::Segment(Segment::MidMarket),
        Tag::Segment(Segment::Smb),
        Tag::Segment(Segment::Strategic),
        Tag::Stage(Stage::NewLogo),
        Tag::Stage(Stage::Upsell),
        Tag::Stage(Stage::Expansion),
        Tag::Stage(Stage::Renewal),
        Tag::Stage(Stage::Pilot),
        Tag::Stage(Stage::CoSell),
        Tag::Stage(Stage::LandAndExpand),
    ];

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
    /// URL slug, crmx's id: `?company=<id>`.
    pub id: &'static str,
    pub name: &'static str,
    pub logo: Asset,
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
    /// Days since the last activity, compared with the Activity Window.
    pub activity_days: u16,
}

/// The Current User; not one of the Owners. Same picture as crmx's `jensen.png`.
pub static CURRENT_USER: Owner = Owner {
    name: "Jensen Ackles",
    avatar: asset!("../../assets/avatars/avatar-1.png"),
};

pub fn owner(name: &str) -> &'static Owner {
    OWNERS.iter().find(|o| o.name == name).unwrap_or(&OWNERS[0])
}

/// An Owner or the Current User: `?profile=<name>`. An unknown name opens nothing.
pub fn profile_by_name(name: &str) -> Option<&'static Owner> {
    if name == CURRENT_USER.name {
        return Some(&CURRENT_USER);
    }
    OWNERS.iter().find(|o| o.name == name)
}

/// crmx's roles: the Current User is Head of Sales, every third Owner a senior one.
pub fn owner_role(name: &str) -> &'static str {
    match OWNERS.iter().position(|o| o.name == name) {
        None => "Head of Sales",
        Some(i) if i % 3 == 0 => "Senior Account Executive",
        Some(_) => "Account Executive",
    }
}

/// The Companies on a profile, by Pipeline Value: the Owner's, or every one for the Current User.
pub fn profile_accounts(name: &str) -> Vec<&'static Company> {
    let mut rows: Vec<_> = COMPANIES
        .iter()
        .filter(|c| name == CURRENT_USER.name || c.owner == name)
        .collect();
    rows.sort_by_key(|c| std::cmp::Reverse(c.pipeline_value));
    rows
}

/// Open Deals, Pipeline Value and average Win Probability (rounded) over `accounts`.
pub fn profile_totals(accounts: &[&Company]) -> (u32, u64, u8) {
    let deals = accounts.iter().map(|c| c.open_deals).sum();
    let pipeline = accounts.iter().map(|c| c.pipeline_value).sum();
    let win: u32 = accounts.iter().map(|c| u32::from(c.win_probability)).sum();
    let avg = if accounts.is_empty() {
        0
    } else {
        (f64::from(win) / accounts.len() as f64).round() as u8
    };
    (deals, pipeline, avg)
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

/// The five ways crmx sorts the table. Numbers and dates sort high to low, names A to Z.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SortKey {
    #[default]
    PipelineValue,
    WinProbability,
    OpenDeals,
    LastInteraction,
    Name,
}

impl SortKey {
    pub const ALL: [SortKey; 5] = [
        SortKey::PipelineValue,
        SortKey::WinProbability,
        SortKey::OpenDeals,
        SortKey::LastInteraction,
        SortKey::Name,
    ];

    /// The value in `?sort=`.
    pub fn slug(self) -> &'static str {
        match self {
            SortKey::PipelineValue => "pipeline",
            SortKey::WinProbability => "win",
            SortKey::OpenDeals => "deals",
            SortKey::LastInteraction => "last",
            SortKey::Name => "name",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SortKey::PipelineValue => "Pipeline Value",
            SortKey::WinProbability => "Win Probability",
            SortKey::OpenDeals => "Open Deals",
            SortKey::LastInteraction => "Last Interaction",
            SortKey::Name => "Company Name",
        }
    }
}

/// The Activity Windows the toolbar offers, in days.
pub const ACTIVITY_WINDOWS: [u16; 4] = [7, 30, 60, 90];

/// The table's sort and filters: the page state in the query string (ADR 0001).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Filters {
    pub sort: SortKey,
    /// An Owner's name; `None` is all Owners.
    pub owner: Option<&'static str>,
    /// A Segment or Stage; `None` is any.
    pub stage: Option<Tag>,
    /// The Activity Window in days.
    pub window: u16,
}

impl Default for Filters {
    fn default() -> Self {
        Filters {
            sort: SortKey::default(),
            owner: None,
            stage: None,
            window: 90,
        }
    }
}

impl Filters {
    /// Reads the query values. They are user input: anything unknown falls back to its default.
    pub fn parse(
        sort: Option<&str>,
        owner: Option<&str>,
        stage: Option<&str>,
        window: Option<&str>,
    ) -> Self {
        let default = Filters::default();
        Filters {
            sort: SortKey::ALL
                .into_iter()
                .find(|k| Some(k.slug()) == sort)
                .unwrap_or(default.sort),
            owner: OWNERS.iter().map(|o| o.name).find(|n| Some(*n) == owner),
            stage: Tag::ALL.into_iter().find(|t| Some(t.label()) == stage),
            window: ACTIVITY_WINDOWS
                .into_iter()
                .find(|w| window.and_then(|v| v.parse().ok()) == Some(*w))
                .unwrap_or(default.window),
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Filters::default()
    }

    /// The page URL for these filters, leaving out defaults: `/?sort=name&window=30`.
    pub fn href(&self) -> String {
        let default = Filters::default();
        let mut pairs = Vec::new();
        if self.sort != default.sort {
            pairs.push(format!("sort={}", self.sort.slug()));
        }
        if let Some(owner) = self.owner {
            pairs.push(format!("owner={}", encode(owner)));
        }
        if let Some(stage) = self.stage {
            pairs.push(format!("stage={}", encode(stage.label())));
        }
        if self.window != default.window {
            pairs.push(format!("window={}", self.window));
        }
        if pairs.is_empty() {
            "/".to_owned()
        } else {
            format!("/?{}", pairs.join("&"))
        }
    }

    /// [`Filters::href`] with a Company Detail open.
    pub fn href_with_company(&self, id: &str) -> String {
        self.href_with("company", id)
    }

    /// [`Filters::href`] with an Owner's profile open.
    pub fn href_with_profile(&self, name: &str) -> String {
        self.href_with("profile", name)
    }

    fn href_with(&self, key: &str, value: &str) -> String {
        let href = self.href();
        let sep = if href == "/" { '?' } else { '&' };
        format!("{href}{sep}{key}={}", encode(value))
    }
}

/// Percent-encodes a query value (`Land & Expand` -> `Land%20%26%20Expand`).
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// The Companies the table shows for `filters`, in order (crmx's `filterCompanies`).
pub fn filter_companies(filters: &Filters) -> Vec<&'static Company> {
    let mut rows: Vec<_> = COMPANIES
        .iter()
        .filter(|c| filters.owner.is_none_or(|o| c.owner == o))
        .filter(|c| filters.stage.is_none_or(|t| c.tags.contains(&t)))
        .filter(|c| c.activity_days <= filters.window)
        .collect();
    // Stable, like crmx's: ties keep the built-in order.
    match filters.sort {
        SortKey::PipelineValue => rows.sort_by_key(|c| std::cmp::Reverse(c.pipeline_value)),
        SortKey::WinProbability => rows.sort_by_key(|c| std::cmp::Reverse(c.win_probability)),
        SortKey::OpenDeals => rows.sort_by_key(|c| std::cmp::Reverse(c.open_deals)),
        SortKey::LastInteraction => {
            rows.sort_by_key(|c| std::cmp::Reverse(c.last_interaction.date))
        }
        SortKey::Name => rows.sort_by_key(|c| c.name),
    }
    rows
}

/// The Company with this URL id, whatever the filters show (crmx opens hidden ones too).
pub fn company_by_id(id: &str) -> Option<&'static Company> {
    COMPANIES.iter().find(|c| c.id == id)
}

/// crmx's made-up email and phone, derived from the Owner's place in [`OWNERS`].
pub fn owner_contact(name: &str) -> (String, String) {
    if name == CURRENT_USER.name {
        return (
            "jensen.ackles@crm.com".to_owned(),
            "+1 (202) 184-5501".to_owned(),
        );
    }
    let i = OWNERS.iter().position(|o| o.name == name).unwrap_or(0);
    let email = format!("{}@crm.com", name.to_lowercase().replacen(' ', ".", 1));
    let phone = format!("+1 (202) {:03}-{:04}", 199 + i, (5520 + i * 37) % 10_000);
    (email, phone)
}

/// Pipeline Health: Discovery, Evaluation and Procurement percents (crmx's `companyHealth`).
pub fn pipeline_health(company: &Company) -> [u8; 3] {
    let p = f64::from(company.win_probability);
    [0.372, 0.651, 0.372].map(|share| (p * share).round() as u8)
}

/// Activity counts derived from Open Deals (crmx's `companyActivity`).
pub struct Activity {
    pub total: u32,
    pub touches: u32,
    pub emails: u32,
    pub meetings: u32,
    pub calls: u32,
}

pub fn company_activity(company: &Company) -> Activity {
    let deals = company.open_deals;
    Activity {
        total: deals * 15,
        touches: deals * 4,
        emails: deals + 4,
        meetings: deals.div_ceil(2),
        calls: deals + 1,
    }
}

pub struct ScoreCard {
    pub title: &'static str,
    pub description: &'static str,
    pub reviewer: &'static str,
    pub reviewer_avatar: Asset,
    pub updated: &'static str,
    pub verdict: &'static str,
    /// 0 to 5.
    pub stars: usize,
}

/// crmx shows the same Score Cards for every Company.
pub static SCORE_CARDS: [ScoreCard; 3] = [
    ScoreCard {
        title: "Business fit",
        description: "Evaluates how well the company aligns with our ideal customer profile.",
        reviewer: "Emma Green",
        reviewer_avatar: asset!("../../assets/avatars/detail-2.png"),
        updated: "Updated 2h ago",
        verdict: "High potential SN",
        stars: 4,
    },
    ScoreCard {
        title: "Technical fit",
        description: "Evaluates technical compatibility, security requirements, and integration readiness.",
        reviewer: "Ricky Brown",
        reviewer_avatar: asset!("../../assets/avatars/detail-3.png"),
        updated: "Updated 2h ago",
        verdict: "High potential SN",
        stars: 4,
    },
    ScoreCard {
        title: "Technical fit",
        description: "Evaluates technical compatibility, security requirements, and integration readiness.",
        reviewer: "Taylor Leroy",
        reviewer_avatar: asset!("../../assets/avatars/detail-1.png"),
        updated: "Updated 2h ago",
        verdict: "High potential SN",
        stars: 4,
    },
];

/// `rows` as CSV with crmx's columns: CRLF line ends and a UTF-8 BOM so spreadsheets
/// read accents correctly.
pub fn companies_csv(rows: &[&Company]) -> String {
    let mut out = String::from(
        "\u{FEFF}Company,Segment & Stage,Account Owner,Open Deals,Pipeline Value,Win Probability (%),Last Interaction Date,Last Interaction",
    );
    for c in rows {
        let tags: Vec<_> = c.tags.iter().map(|t| t.label()).collect();
        let cells = [
            c.name.to_owned(),
            tags.join("; "),
            c.owner.to_owned(),
            c.open_deals.to_string(),
            c.pipeline_value.to_string(),
            c.win_probability.to_string(),
            c.last_interaction.date.to_owned(),
            c.last_interaction.label.to_owned(),
        ];
        let cells: Vec<_> = cells.iter().map(|v| csv_cell(v)).collect();
        out.push_str("\r\n");
        out.push_str(&cells.join(","));
    }
    out
}

/// Quotes a cell when needed, and defuses spreadsheet formulas (a leading `=+-@`).
fn csv_cell(value: &str) -> String {
    let value = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{value}")
    } else {
        value.to_owned()
    };
    if value.contains([',', '"', '\r', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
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
        id: "lvmh",
        name: "LVMH",
        logo: asset!("../../assets/logos/lvmh.svg"),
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
        activity_days: 88,
    },
    Company {
        id: "disney",
        name: "Disney",
        logo: asset!("../../assets/logos/disney.svg"),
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
        activity_days: 87,
    },
    Company {
        id: "paypal",
        name: "Paypal",
        logo: asset!("../../assets/logos/paypal.svg"),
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
        activity_days: 84,
    },
    Company {
        id: "united-airlines",
        name: "United Airlines",
        logo: asset!("../../assets/logos/united-airlines.svg"),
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
        activity_days: 81,
    },
    Company {
        id: "apple",
        name: "Apple",
        logo: asset!("../../assets/logos/apple.svg"),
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
        activity_days: 83,
    },
    Company {
        id: "microsoft",
        name: "Microsoft",
        logo: asset!("../../assets/logos/microsoft.svg"),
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
        activity_days: 79,
    },
    Company {
        id: "airbnb",
        name: "Airbnb",
        logo: asset!("../../assets/logos/airbnb.svg"),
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
        activity_days: 78,
    },
    Company {
        id: "intercom",
        name: "Intercom",
        logo: asset!("../../assets/logos/intercom.svg"),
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
        activity_days: 74,
    },
    Company {
        id: "attio",
        name: "Attio",
        logo: asset!("../../assets/logos/attio.svg"),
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
        activity_days: 58,
    },
    Company {
        id: "google",
        name: "Google",
        logo: asset!("../../assets/logos/google.svg"),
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
        activity_days: 62,
    },
    Company {
        id: "netflix",
        name: "Netflix",
        logo: asset!("../../assets/logos/netflix.svg"),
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
        activity_days: 55,
    },
    Company {
        id: "spotify",
        name: "Spotify",
        logo: asset!("../../assets/logos/spotify.svg"),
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
        activity_days: 48,
    },
    Company {
        id: "shopify",
        name: "Shopify",
        logo: asset!("../../assets/logos/shopify.svg"),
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
        activity_days: 40,
    },
    Company {
        id: "zoom",
        name: "Zoom",
        logo: asset!("../../assets/logos/zoom.svg"),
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
        activity_days: 27,
    },
    Company {
        id: "slack",
        name: "Slack",
        logo: asset!("../../assets/logos/slack.svg"),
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
        activity_days: 24,
    },
    Company {
        id: "stripe",
        name: "Stripe",
        logo: asset!("../../assets/logos/stripe.svg"),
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
        activity_days: 8,
    },
    Company {
        id: "snowflake",
        name: "Snowflake",
        logo: asset!("../../assets/logos/snowflake.svg"),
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
        activity_days: 6,
    },
    Company {
        id: "hubspot",
        name: "Hubspot",
        logo: asset!("../../assets/logos/hubspot.svg"),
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
        activity_days: 2,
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

    fn names(filters: Filters) -> Vec<&'static str> {
        filter_companies(&filters).iter().map(|c| c.name).collect()
    }

    #[test]
    fn default_shows_every_company_by_pipeline_value() {
        let rows = names(Filters::default());
        assert_eq!(rows.len(), 18);
        assert_eq!(&rows[..3], ["Apple", "Snowflake", "Stripe"]);
    }

    #[test]
    fn sorts() {
        let by = |sort| {
            names(Filters {
                sort,
                ..Filters::default()
            })
        };
        assert_eq!(by(SortKey::Name)[..3], ["Airbnb", "Apple", "Attio"]);
        assert_eq!(by(SortKey::WinProbability)[0], "Microsoft"); // 86%
        assert_eq!(by(SortKey::OpenDeals)[0], "Shopify"); // 9 deals
        assert_eq!(by(SortKey::LastInteraction)[0], "Hubspot"); // Sept 18
    }

    #[test]
    fn filters_by_owner_and_stage() {
        let rows = names(Filters {
            owner: Some("Noah Lee"),
            ..Filters::default()
        });
        assert_eq!(rows, ["Stripe"]);
        // A Segment is offered in the Stage filter too.
        let smb = names(Filters {
            stage: Some(Tag::Segment(Segment::Smb)),
            ..Filters::default()
        });
        assert!(smb.contains(&"Google") && smb.len() < 18);
    }

    #[test]
    fn activity_window_is_inclusive() {
        let within = |window| {
            names(Filters {
                window,
                ..Filters::default()
            })
        };
        assert_eq!(within(7), ["Snowflake", "Hubspot"]); // 6 and 2 days
        assert_eq!(within(30).len(), 5); // + Zoom 27, Slack 24, Stripe 8
        assert_eq!(within(90).len(), 18); // LVMH at 88
    }

    #[test]
    fn parse_falls_back_on_unknown_values() {
        let f = Filters::parse(
            Some("name"),
            Some("Noah Lee"),
            Some("Land & Expand"),
            Some("30"),
        );
        assert_eq!(f.sort, SortKey::Name);
        assert_eq!(f.owner, Some("Noah Lee"));
        assert_eq!(f.stage, Some(Tag::Stage(Stage::LandAndExpand)));
        assert_eq!(f.window, 30);
        let junk = Filters::parse(Some("price"), Some("Nobody"), Some("x"), Some("45"));
        assert!(junk.is_default());
    }

    #[test]
    fn href_round_trips_and_omits_defaults() {
        assert_eq!(Filters::default().href(), "/");
        let f = Filters::parse(None, Some("Noah Lee"), Some("Land & Expand"), Some("7"));
        assert_eq!(
            f.href(),
            "/?owner=Noah%20Lee&stage=Land%20%26%20Expand&window=7"
        );
    }

    #[test]
    fn csv_escapes_commas_quotes_line_breaks_and_formulas() {
        assert_eq!(csv_cell("Acme"), "Acme");
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_cell("one\ntwo"), "\"one\ntwo\"");
        assert_eq!(csv_cell("=SUM(A1)"), "'=SUM(A1)");
        assert_eq!(csv_cell("-1,2"), "\"'-1,2\"");
    }

    #[test]
    fn csv_has_header_and_one_line_per_row() {
        let rows = filter_companies(&Filters {
            owner: Some("Noah Lee"),
            ..Filters::default()
        });
        let csv = companies_csv(&rows);
        let lines: Vec<_> = csv.split("\r\n").collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("\u{FEFF}Company,Segment & Stage,"));
        assert!(lines[1].starts_with("Stripe,"), "{}", lines[1]);
        assert!(lines[1].contains(",Noah Lee,"));
    }

    #[test]
    fn href_with_company_keeps_filters() {
        assert_eq!(
            Filters::default().href_with_company("apple"),
            "/?company=apple"
        );
        let f = Filters {
            sort: SortKey::Name,
            ..Filters::default()
        };
        assert_eq!(f.href_with_company("apple"), "/?sort=name&company=apple");
    }

    #[test]
    fn profile_matches_crmx() {
        assert_eq!(
            Filters::default().href_with_profile("Noah Lee"),
            "/?profile=Noah%20Lee"
        );
        assert!(profile_by_name("nope").is_none());
        assert_eq!(owner_role("Sarah Nguyen"), "Senior Account Executive");
        assert_eq!(owner_role("James Taylor"), "Account Executive");
        assert_eq!(owner_role(CURRENT_USER.name), "Head of Sales");
        // The Current User's profile covers every Company, largest Pipeline Value first.
        let all = profile_accounts(CURRENT_USER.name);
        assert_eq!(all.len(), COMPANIES.len());
        assert!(
            all.windows(2)
                .all(|w| w[0].pipeline_value >= w[1].pipeline_value)
        );
        let own = profile_accounts("Noah Lee");
        assert!(!own.is_empty() && own.iter().all(|c| c.owner == "Noah Lee"));
        assert_eq!(profile_totals(&[]), (0, 0, 0));
        let (deals, pipeline, _) = profile_totals(&all);
        assert_eq!(deals, COMPANIES.iter().map(|c| c.open_deals).sum::<u32>());
        assert_eq!(
            pipeline,
            COMPANIES.iter().map(|c| c.pipeline_value).sum::<u64>()
        );
    }

    #[test]
    fn company_by_id_finds_hidden_and_rejects_unknown() {
        assert_eq!(
            company_by_id("united-airlines").unwrap().name,
            "United Airlines"
        );
        assert!(company_by_id("nope").is_none());
    }

    #[test]
    fn detail_numbers_match_crmx() {
        // crmx: OWNERS[15] and companyHealth/companyActivity on Apple (82%, 6 deals).
        assert_eq!(
            owner_contact("Noah Lee"),
            (
                "noah.lee@crm.com".to_owned(),
                "+1 (202) 214-6075".to_owned()
            )
        );
        let apple = company_by_id("apple").unwrap();
        assert_eq!(pipeline_health(apple), [31, 53, 31]);
        let a = company_activity(apple);
        assert_eq!(
            (a.total, a.touches, a.emails, a.meetings, a.calls),
            (90, 24, 10, 3, 7)
        );
    }
}
