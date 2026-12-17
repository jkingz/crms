//! Companies, Owners and Tags (see GLOSSARY.md). Each Workspace's Companies and Owners are read
//! from Postgres on every request (ADR 0005); the built-in ones below seed the Demo Workspace.
//! Every Company has exactly one Segment.

use std::sync::LazyLock;

use topcoat::asset::{Asset, asset};

use crate::features::{
    activities::{self, last_interaction},
    contacts,
    db::{WorkspaceId, in_workspace, pool},
    deals, notifications,
    users::{self, DEMO_EMAIL},
};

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
    /// Segments, then Stages, in display order; the Stage filter offers all of them.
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

    pub fn is_segment(self) -> bool {
        matches!(self, Tag::Segment(_))
    }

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

/// A Member of the Workspace who is not the Demo User. Only the Demo Workspace's built-in Owners
/// have an avatar and a Team; the others show their initial.
#[derive(Clone, PartialEq, Debug)]
pub struct Owner {
    pub name: String,
    pub avatar: Option<Asset>,
    pub team: Option<Team>,
}

impl Owner {
    /// Shown where the Owner has no avatar.
    pub fn initial(&self) -> String {
        self.name
            .chars()
            .next()
            .unwrap_or_default()
            .to_uppercase()
            .to_string()
    }
}

/// A group of Owners; the sidebar's Team items filter the table to one (`?team=`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Team {
    StrategicAes,
    MidMarket,
    Sdr,
}

impl Team {
    pub const ALL: [Team; 3] = [Team::StrategicAes, Team::MidMarket, Team::Sdr];

    /// The value in `?team=`.
    pub fn slug(self) -> &'static str {
        match self {
            Team::StrategicAes => "strategic-aes",
            Team::MidMarket => "mid-market",
            Team::Sdr => "sdr",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Team::StrategicAes => "Strategic AEs",
            Team::MidMarket => "Mid Market",
            Team::Sdr => "SDR Team",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Interaction {
    /// ISO date, `YYYY-MM-DD`.
    pub date: String,
    pub label: &'static str,
}

/// A Company's logo: a built-in file, one uploaded with the New Company form (served from
/// `/logos/{id}`), or none (its initial is shown).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Logo {
    Asset(Asset),
    /// White artwork, darkened in light mode so it stays visible.
    Mono(Asset),
    Uploaded,
    None,
}

#[derive(Clone, Debug)]
pub struct Company {
    /// URL slug: `?company=<id>`, unique within its Workspace.
    pub id: String,
    pub name: String,
    pub logo: Logo,
    /// In display order; exactly one is a Segment.
    pub tags: Vec<Tag>,
    /// An [`Owner`] name.
    pub owner: String,
    pub open_deals: u32,
    pub pipeline_value: u64,
    /// Percent, 0 to 100.
    pub win_probability: u8,
    pub trend: [u8; 14],
    pub last_interaction: Interaction,
    /// Days since the last activity, compared with the Activity Window.
    pub activity_days: u16,
}

/// A built-in Company, as compiled in.
pub fn builtin_company(id: &str) -> Option<&'static Company> {
    COMPANIES.iter().find(|c| c.id == id)
}

/// The Owner a Company names; one who has left the Workspace keeps the name, without avatar or Team.
pub fn owner_of(owners: &[Owner], name: &str) -> Owner {
    profile_by_name(owners, name).unwrap_or_else(|| Owner {
        name: name.to_owned(),
        avatar: None,
        team: None,
    })
}

/// An Owner: `?profile=<name>`. An unknown name opens nothing.
pub fn profile_by_name(owners: &[Owner], name: &str) -> Option<Owner> {
    owners.iter().find(|o| o.name == name).cloned()
}

/// The Companies on a profile, by Pipeline Value: an Owner's, or every one for the Current User
/// (`None`).
pub fn profile_accounts(rows: Vec<Company>, owner: Option<&str>) -> Vec<Company> {
    let mut rows: Vec<_> = rows
        .into_iter()
        .filter(|c| owner.is_none_or(|o| c.owner == o))
        .collect();
    rows.sort_by_key(|c| std::cmp::Reverse(c.pipeline_value));
    rows
}

/// Open Deals, Pipeline Value and average Win Probability (rounded) over `accounts`.
pub fn profile_totals(accounts: &[Company]) -> (u32, u64, u8) {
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
/// 20-character budget, but always at least one.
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

/// `"2026-02-21"` -> `"Feb 21"` (September is abbreviated "Sept").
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

/// The five ways the table sorts. Numbers and dates sort high to low, names A to Z.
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
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Filters {
    pub sort: SortKey,
    /// An Owner's name; `None` is all Owners.
    pub owner: Option<String>,
    /// `None` is every Team; combines with `owner`.
    pub team: Option<Team>,
    /// A Segment Tag; `None` is any.
    pub segment: Option<Tag>,
    /// A Stage Tag; `None` is any.
    pub stage: Option<Tag>,
    /// The Activity Window in days.
    pub window: u16,
}

impl Default for Filters {
    fn default() -> Self {
        Filters {
            sort: SortKey::default(),
            owner: None,
            team: None,
            segment: None,
            stage: None,
            window: 90,
        }
    }
}

impl Filters {
    /// Reads the query values. They are user input: anything unknown, such as an Owner not in
    /// `owners`, falls back to its default.
    pub fn parse(
        sort: Option<&str>,
        owner: Option<&str>,
        stage: Option<&str>,
        window: Option<&str>,
        team: Option<&str>,
        segment: Option<&str>,
        owners: &[Owner],
    ) -> Self {
        let default = Filters::default();
        Filters {
            sort: SortKey::ALL
                .into_iter()
                .find(|k| Some(k.slug()) == sort)
                .unwrap_or(default.sort),
            owner: owners
                .iter()
                .find(|o| Some(o.name.as_str()) == owner)
                .map(|o| o.name.clone()),
            team: Team::ALL.into_iter().find(|t| Some(t.slug()) == team),
            segment: Tag::ALL
                .into_iter()
                .find(|t| t.is_segment() && Some(t.label()) == segment),
            stage: Tag::ALL
                .into_iter()
                .find(|t| !t.is_segment() && Some(t.label()) == stage),
            window: ACTIVITY_WINDOWS
                .into_iter()
                .find(|w| window.and_then(|v| v.parse().ok()) == Some(*w))
                .unwrap_or(default.window),
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Filters::default()
    }

    /// How many filters differ from their default; the sort isn't a filter.
    pub fn active_count(&self) -> usize {
        let default = Filters::default();
        [
            self.owner.is_some(),
            self.team.is_some(),
            self.segment.is_some(),
            self.stage.is_some(),
            self.window != default.window,
        ]
        .into_iter()
        .filter(|b| *b)
        .count()
    }

    /// The query values that differ from their default, not yet encoded.
    pub fn pairs(&self) -> Vec<(&'static str, String)> {
        let default = Filters::default();
        let mut pairs = Vec::new();
        if self.sort != default.sort {
            pairs.push(("sort", self.sort.slug().to_owned()));
        }
        if let Some(owner) = &self.owner {
            pairs.push(("owner", owner.clone()));
        }
        if let Some(team) = self.team {
            pairs.push(("team", team.slug().to_owned()));
        }
        if let Some(segment) = self.segment {
            pairs.push(("segment", segment.label().to_owned()));
        }
        if let Some(stage) = self.stage {
            pairs.push(("stage", stage.label().to_owned()));
        }
        if self.window != default.window {
            pairs.push(("window", self.window.to_string()));
        }
        pairs
    }

    /// The page URL for these filters, leaving out defaults: `/?sort=name&window=30`.
    pub fn href(&self) -> String {
        let pairs: Vec<_> = self
            .pairs()
            .into_iter()
            .map(|(k, v)| format!("{k}={}", encode(&v)))
            .collect();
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
pub fn encode(value: &str) -> String {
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

/// The Companies of `rows` the table shows for `filters`, in order. An Owner without a Team
/// matches no Team.
pub fn filter_companies(rows: Vec<Company>, filters: &Filters, owners: &[Owner]) -> Vec<Company> {
    let mut rows: Vec<_> = rows
        .into_iter()
        .filter(|c| filters.owner.as_ref().is_none_or(|o| c.owner == *o))
        .filter(|c| {
            filters.team.is_none_or(|t| {
                owners
                    .iter()
                    .any(|o| o.name == c.owner && o.team == Some(t))
            })
        })
        .filter(|c| filters.segment.is_none_or(|t| c.tags.contains(&t)))
        .filter(|c| filters.stage.is_none_or(|t| c.tags.contains(&t)))
        .filter(|c| last_interaction(c).2 <= filters.window)
        .collect();
    // Stable: ties keep the built-in order.
    match filters.sort {
        SortKey::PipelineValue => rows.sort_by_key(|c| std::cmp::Reverse(c.pipeline_value)),
        SortKey::WinProbability => rows.sort_by_key(|c| std::cmp::Reverse(c.win_probability)),
        SortKey::OpenDeals => rows.sort_by_key(|c| std::cmp::Reverse(c.open_deals)),
        SortKey::LastInteraction => {
            rows.sort_by_cached_key(|c| std::cmp::Reverse(last_interaction(c).0))
        }
        SortKey::Name => rows.sort_by(|a, b| a.name.cmp(&b.name)),
    }
    rows
}

/// The `id=` values of a query string: the rows ticked for Export selected.
pub fn selected_ids(query: &str) -> Vec<&str> {
    query
        .split('&')
        .filter_map(|pair| pair.strip_prefix("id="))
        .collect()
}

/// `rows` limited to `ids`, in table order; no ids keeps every row. Unknown ids match nothing.
pub fn keep_selected(rows: Vec<Company>, ids: &[&str]) -> Vec<Company> {
    if ids.is_empty() {
        return rows;
    }
    rows.into_iter()
        .filter(|c| ids.contains(&c.id.as_str()))
        .collect()
}

/// The Workspace's Company with this URL id, whatever the filters show (hidden ones open too).
pub async fn company_by_id(workspace: WorkspaceId, id: &str) -> sqlx::Result<Option<Company>> {
    Ok(companies(workspace).await?.into_iter().find(|c| c.id == id))
}

/// Pipeline Health: Discovery, Evaluation and Procurement percents, derived from Win Probability.
pub fn pipeline_health(company: &Company) -> [u8; 3] {
    let p = f64::from(company.win_probability);
    [0.372, 0.651, 0.372].map(|share| (p * share).round() as u8)
}

/// Activity counts derived from Open Deals.
pub struct ActivityCounts {
    pub total: u32,
    pub touches: u32,
    pub emails: u32,
    pub meetings: u32,
    pub calls: u32,
}

pub fn company_activity(company: &Company) -> ActivityCounts {
    let deals = company.open_deals;
    ActivityCounts {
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

/// The demo shows the same Score Cards for every Company.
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

/// `rows` as CSV, one column per table column: CRLF line ends and a UTF-8 BOM so spreadsheets
/// read accents correctly.
pub fn companies_csv(rows: &[Company]) -> String {
    let mut out = String::from(
        "\u{FEFF}Company,Segment & Stage,Account Owner,Open Deals,Pipeline Value,Win Probability (%),Last Interaction Date,Last Interaction",
    );
    for c in rows {
        let tags: Vec<_> = c.tags.iter().map(|t| t.label()).collect();
        let cells = [
            c.name.clone(),
            tags.join("; "),
            c.owner.clone(),
            c.open_deals.to_string(),
            c.pipeline_value.to_string(),
            c.win_probability.to_string(),
            last_interaction(c).0,
            last_interaction(c).1.to_owned(),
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

pub static OWNERS: LazyLock<[Owner; 18]> = LazyLock::new(|| {
    [
        Owner {
            name: "Sarah Nguyen".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-1.png")),
            team: Some(Team::StrategicAes),
        },
        Owner {
            name: "James Taylor".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-2.png")),
            team: Some(Team::StrategicAes),
        },
        Owner {
            name: "Maria Keller".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-3.png")),
            team: Some(Team::StrategicAes),
        },
        Owner {
            name: "Nia Jameson".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-4.png")),
            team: Some(Team::StrategicAes),
        },
        Owner {
            name: "Alex Santos".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-5.png")),
            team: Some(Team::StrategicAes),
        },
        Owner {
            name: "Mark Darnalds".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-6.png")),
            team: Some(Team::StrategicAes),
        },
        Owner {
            name: "Drew Nash".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-7.png")),
            team: Some(Team::MidMarket),
        },
        Owner {
            name: "Lina Wong".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-8.png")),
            team: Some(Team::MidMarket),
        },
        Owner {
            name: "Jamie Fox".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-9.png")),
            team: Some(Team::MidMarket),
        },
        Owner {
            name: "Kate Chen".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-10.png")),
            team: Some(Team::MidMarket),
        },
        Owner {
            name: "Ricky Brown".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-1.png")),
            team: Some(Team::MidMarket),
        },
        Owner {
            name: "Hannah Mills".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-2.png")),
            team: Some(Team::MidMarket),
        },
        Owner {
            name: "Emma Green".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-3.png")),
            team: Some(Team::Sdr),
        },
        Owner {
            name: "Oliver Chan".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-4.png")),
            team: Some(Team::Sdr),
        },
        Owner {
            name: "Ava Brooks".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-5.png")),
            team: Some(Team::Sdr),
        },
        Owner {
            name: "Noah Lee".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-6.png")),
            team: Some(Team::Sdr),
        },
        Owner {
            name: "Grace Miller".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-7.png")),
            team: Some(Team::Sdr),
        },
        Owner {
            name: "Chloe Park".into(),
            avatar: Some(asset!("../../assets/avatars/avatar-8.png")),
            team: Some(Team::Sdr),
        },
    ]
});

/// The demo's fixed "today": a new Company's days since activity is measured from it.
pub const TODAY: &str = "2026-09-14";

/// [`TODAY`] as a day number.
#[expect(
    clippy::expect_used,
    reason = "TODAY is a compiled-in date; day_number_counts_days parses it"
)]
pub fn today() -> i64 {
    day_number(TODAY).expect("TODAY is a valid date")
}

/// The Last Interaction kinds the New Company form offers.
pub const INTERACTION_TYPES: [&str; 12] = [
    "Discovery",
    "Demo",
    "Pricing",
    "Security",
    "Legal",
    "Product",
    "Pilot",
    "Exec",
    "QBR Call",
    "Partner",
    "Renewal",
    "Expansion",
];

/// The image types and size a logo upload may have.
pub const LOGO_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/webp", "image/svg+xml"];
pub const LOGO_MAX_BYTES: usize = 2 * 1024 * 1024;

/// The most Open Deals the New Company form takes.
const MAX_NEW_OPEN_DEALS: u64 = 100;

/// The table's row selection is a 64-bit mask, so it holds 64 Companies at most.
pub const MAX_COMPANIES: usize = 64;

/// A Workspace's Companies: the added ones, newest first, then the seeded built-in ones in their
/// order. Uploaded logo bytes stay in Postgres; `/logos/{id}` serves them.
pub async fn companies(workspace: WorkspaceId) -> sqlx::Result<Vec<Company>> {
    // Open Deals and Pipeline Value add up from the Company's open Deals.
    let rows: Vec<StoredCompany> = in_workspace(
        "select c.id, c.name, c.tags, c.owner, d.open_deals, d.pipeline_value, c.win_probability,
                c.trend, coalesce(a.date, c.interaction_date)::text as interaction_date,
                coalesce(a.label, c.interaction_type) as interaction_type,
                c.logo is not null as uploaded
         from companies c
         cross join lateral (
             select count(*)::int as open_deals, coalesce(sum(value), 0)::bigint as pipeline_value
             from deals
             where workspace_id = c.workspace_id and company_id = c.id
               and phase in ('Discovery', 'Evaluation', 'Procurement')
         ) d
         -- The Last Interaction is the newest Activity, else what the New Company form stored.
         left join lateral (
             select date, label from activities
             where workspace_id = c.workspace_id and company_id = c.id
             order by date desc, id desc limit 1
         ) a on true
         where c.workspace_id = $1 order by c.created_at desc, c.id desc",
        workspace,
    )
    .fetch_all(pool())
    .await?;
    Ok(rows.into_iter().map(Company::from).collect())
}

/// How many Companies a Workspace has.
pub async fn company_count(workspace: WorkspaceId) -> sqlx::Result<usize> {
    let (n,): (i64,) = in_workspace(
        "select count(*) from companies where workspace_id = $1",
        workspace,
    )
    .fetch_one(pool())
    .await?;
    Ok(usize::try_from(n).unwrap_or(0))
}

/// A Workspace's Owners: its Members but the Demo User, oldest first. In the Demo Workspace they
/// are the built-in Owners, with their avatars.
pub async fn owners(workspace: WorkspaceId) -> sqlx::Result<Vec<Owner>> {
    let rows: Vec<(String, Option<String>, bool)> = in_workspace(
        "select u.name, m.team, w.demo from memberships m
         join users u on u.id = m.user_id join workspaces w on w.id = m.workspace_id
         where m.workspace_id = $1 and u.email <> $2 order by m.created_at, u.id",
        workspace,
    )
    .bind(DEMO_EMAIL)
    .fetch_all(pool())
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, team, demo)| Owner {
            avatar: demo
                .then(|| OWNERS.iter().find(|o| o.name == name)?.avatar)
                .flatten(),
            team: Team::ALL
                .into_iter()
                .find(|t| Some(t.slug()) == team.as_deref()),
            name,
        })
        .collect())
}

/// What an Owner Profile and the Company Detail show about an Owner, besides their name and avatar.
pub struct OwnerDetails {
    pub title: String,
    pub email: String,
    pub phone: Option<String>,
}

/// `None` for a name that isn't one of the Workspace's Owners, such as one who has left.
pub async fn owner_details(
    workspace: WorkspaceId,
    name: &str,
) -> sqlx::Result<Option<OwnerDetails>> {
    let row: Option<(String, String, Option<String>)> = in_workspace(
        "select coalesce(m.title, initcap(m.role)), coalesce(m.contact_email, u.email), m.phone
         from memberships m join users u on u.id = m.user_id
         where m.workspace_id = $1 and u.name = $2 and u.email <> $3
         order by m.created_at, u.id limit 1",
        workspace,
    )
    .bind(name)
    .bind(DEMO_EMAIL)
    .fetch_optional(pool())
    .await?;
    Ok(row.map(|(title, email, phone)| OwnerDetails {
        title,
        email,
        phone,
    }))
}

/// An uploaded logo of the Workspace's Company: (content type, bytes).
pub async fn uploaded_logo(
    workspace: WorkspaceId,
    id: &str,
) -> sqlx::Result<Option<(&'static str, Vec<u8>)>> {
    let row: Option<(String, Vec<u8>)> = in_workspace(
        "select logo_type, logo from companies
         where workspace_id = $1 and id = $2 and logo is not null",
        workspace,
    )
    .bind(id)
    .fetch_optional(pool())
    .await?;
    // The form stored one of LOGO_TYPES.
    Ok(row.and_then(|(content_type, bytes)| {
        Some((LOGO_TYPES.into_iter().find(|t| *t == content_type)?, bytes))
    }))
}

/// Seeds the Demo Workspace with the built-in Owners, as Members no password signs in as, and
/// the built-in Companies and their Deals. Idempotent; [`crate::features::db::init`] runs it at startup.
pub async fn seed_demo() -> sqlx::Result<()> {
    // Before the transaction, so seeding holds one connection at a time.
    let demo_user = users::demo_user().await?;
    let mut tx = pool().begin().await?;
    for (i, o) in OWNERS.iter().enumerate() {
        // Made up, like the rest of the demo: every third Owner is a senior one.
        let title = if i % 3 == 0 {
            "Senior Account Executive"
        } else {
            "Account Executive"
        };
        let email = format!("{}@crm.com", o.name.to_lowercase().replacen(' ', ".", 1));
        let phone = format!("+1 (202) {:03}-{:04}", 199 + i, (5520 + i * 37) % 10_000);
        sqlx::query(
            "with u as (
                 insert into users (name, email, password_hash) values ($1, $2, '!')
                 on conflict (email) do update set password_hash = excluded.password_hash
                 returning id
             )
             insert into memberships
                 (workspace_id, user_id, role, team, title, contact_email, phone)
             select w.id, u.id, 'member', $3, $4, $5, $6 from workspaces w, u where w.demo
             on conflict (workspace_id, user_id) do update set title = excluded.title,
                 contact_email = excluded.contact_email, phone = excluded.phone",
        )
        .bind(&o.name)
        .bind(format!("{}@owners.crms.invalid", slugify(&o.name)))
        .bind(o.team.map(Team::slug))
        .bind(title)
        .bind(email)
        .bind(phone)
        .execute(&mut *tx)
        .await?;
    }
    for (i, c) in COMPANIES.iter().enumerate() {
        let tags: Vec<_> = c.tags.iter().map(|t| t.label()).collect();
        let trend: Vec<_> = c.trend.iter().map(|v| i16::from(*v)).collect();
        // Older the further down the list, so newest-first keeps the built-in order.
        sqlx::query(
            "insert into companies (workspace_id, id, name, tags, owner, win_probability, trend,
                 interaction_date, interaction_type, created_at)
             select w.id, $1, $2, $3, $4, $5, $6, $7::date, $8,
                    timestamptz '2000-01-01' - make_interval(secs => $9)
             from workspaces w where w.demo
             on conflict do nothing",
        )
        .bind(&c.id)
        .bind(&c.name)
        .bind(tags)
        .bind(&c.owner)
        .bind(i16::from(c.win_probability))
        .bind(trend)
        .bind(&c.last_interaction.date)
        .bind(c.last_interaction.label)
        .bind(i as f64)
        .execute(&mut *tx)
        .await?;
    }
    deals::seed_demo(&mut tx).await?;
    contacts::seed_demo(&mut tx).await?;
    activities::seed_demo(&mut tx).await?;
    notifications::seed_demo(&mut tx, demo_user).await?;
    tx.commit().await
}

/// The New Company form's raw values. They are user input: [`add_company`] validates them.
#[derive(Default)]
pub struct NewCompany {
    pub name: String,
    pub segment: String,
    pub stage: String,
    pub owner: String,
    pub pipeline_value: String,
    pub open_deals: String,
    pub win_probability: String,
    pub interaction_date: String,
    pub interaction_type: String,
    /// Content type and bytes, when a file was chosen.
    pub logo: Option<(String, Vec<u8>)>,
    /// The edit form's Remove logo; a chosen file wins over it.
    pub remove_logo: bool,
}

/// Validates and stores a new Company in the Workspace. A blank name, a bad logo or a full table
/// is refused with a message for the form (the inner `Err`); other values fall back to the
/// form's defaults, and an Owner not in the Workspace to its first. The outer `Err` is a
/// database failure.
pub async fn add_company(
    workspace: WorkspaceId,
    input: NewCompany,
) -> sqlx::Result<Result<Company, &'static str>> {
    // Read first, so an add holds one connection at a time.
    let owners = owners(workspace).await?;
    let mut tx = pool().begin().await?;
    // Held until commit, on any instance: two adds at once can't take the same id or pass the cap.
    sqlx::query("select pg_advisory_xact_lock($1)")
        .bind(workspace.0)
        .execute(&mut *tx)
        .await?;
    // The next id suffix is past the highest, not the count: a delete would repeat one.
    let (n, last): (i64, i64) = in_workspace(
        "select count(*), coalesce(max(substring(id from '-([0-9]+)$')::bigint), 0)
         from companies where workspace_id = $1",
        workspace,
    )
    .fetch_one(&mut *tx)
    .await?;
    let n = usize::try_from(n).unwrap_or(0);
    if n >= MAX_COMPANIES {
        return Ok(Err("The table is full."));
    }
    let slug = slugify(input.name.trim());
    let id = format!(
        "{}-{}",
        if slug.is_empty() { "company" } else { &slug },
        last + 1
    );
    let (company, logo) = match build(id, input, &owners) {
        Ok(built) => built,
        Err(message) => return Ok(Err(message)),
    };
    let tags: Vec<_> = company.tags.iter().map(|t| t.label()).collect();
    let (logo_type, logo) = logo.unzip();
    sqlx::query(
        "insert into companies (workspace_id, id, name, tags, owner, win_probability,
             interaction_date, interaction_type, logo_type, logo)
         values ($1, $2, $3, $4, $5, $6, $7::date, $8, $9, $10)",
    )
    .bind(workspace.0)
    .bind(&company.id)
    .bind(&company.name)
    .bind(tags)
    .bind(&company.owner)
    .bind(i16::from(company.win_probability))
    .bind(&company.last_interaction.date)
    .bind(company.last_interaction.label)
    .bind(logo_type)
    .bind(logo)
    .execute(&mut *tx)
    .await?;
    deals::add_open_deals(
        &mut tx,
        workspace,
        &company.id,
        company.open_deals,
        company.pipeline_value,
    )
    .await?;
    tx.commit().await?;
    Ok(Ok(company))
}

/// Changes a Company of the Workspace by the New Company form's rules. `false` means the
/// Workspace has no such Company. The id stays, as do its Deals, which give Open Deals and Pipeline
/// Value, so the edit form sends neither. A logo changes only with a new file or Remove logo.
// shortcut: Stages beyond the first are dropped, and Last Interaction shows only while the Company
// has no Activity; the form can give a Company neither yet, so revisit with Log an Activity (#125).
pub async fn update_company(
    workspace: WorkspaceId,
    id: &str,
    input: NewCompany,
) -> sqlx::Result<Result<bool, &'static str>> {
    let Some(current) = company_by_id(workspace, id).await? else {
        return Ok(Ok(false));
    };
    let mut owners = owners(workspace).await?;
    // An Owner who has left stays unless another is chosen.
    if input.owner == current.owner {
        owners.push(owner_of(&owners, &current.owner));
    }
    let remove_logo = input.remove_logo && input.logo.is_none();
    let (company, logo) = match build(current.id, input, &owners) {
        Ok(built) => built,
        Err(message) => return Ok(Err(message)),
    };
    let tags: Vec<_> = company.tags.iter().map(|t| t.label()).collect();
    let (logo_type, logo) = logo.unzip();
    let updated: Option<(String,)> = in_workspace(
        "update companies set name = $3, tags = $4, owner = $5, win_probability = $6,
             interaction_date = $7::date, interaction_type = $8,
             logo_type = case when $9 then null else coalesce($10, logo_type) end,
             logo = case when $9 then null else coalesce($11, logo) end
         where workspace_id = $1 and id = $2 returning id",
        workspace,
    )
    .bind(company.id)
    .bind(company.name)
    .bind(tags)
    .bind(company.owner)
    .bind(i16::from(company.win_probability))
    .bind(company.last_interaction.date)
    .bind(company.last_interaction.label)
    .bind(remove_logo)
    .bind(logo_type)
    .bind(logo)
    .fetch_optional(pool())
    .await?;
    Ok(Ok(updated.is_some()))
}

/// Deletes a Company of the Workspace; its Deals, Contacts, Activities and Notifications go with
/// it (`on delete cascade`). `false` means the Workspace has no such Company.
pub async fn delete_company(workspace: WorkspaceId, id: &str) -> sqlx::Result<bool> {
    let deleted: Option<(String,)> = in_workspace(
        "delete from companies where workspace_id = $1 and id = $2 returning id",
        workspace,
    )
    .bind(id)
    .fetch_optional(pool())
    .await?;
    Ok(deleted.is_some())
}

#[derive(sqlx::FromRow)]
struct StoredCompany {
    id: String,
    name: String,
    tags: Vec<String>,
    owner: String,
    open_deals: i32,
    pipeline_value: i64,
    win_probability: i16,
    trend: Vec<i16>,
    interaction_date: String,
    interaction_type: String,
    uploaded: bool,
}

impl From<StoredCompany> for Company {
    fn from(r: StoredCompany) -> Self {
        // Form ids end in `-<n>` and built-in ones don't, so only a seeded Company of the Demo
        // Workspace finds its built-in logo.
        let logo = if r.uploaded {
            Logo::Uploaded
        } else {
            builtin_company(&r.id).map_or(Logo::None, |c| c.logo)
        };
        let days = day_number(&r.interaction_date).map_or(0, |day| today() - day);
        Company {
            logo,
            tags: r
                .tags
                .iter()
                .filter_map(|l| Tag::ALL.into_iter().find(|t| t.label() == l))
                .collect(),
            open_deals: u32::try_from(r.open_deals).unwrap_or(0),
            pipeline_value: u64::try_from(r.pipeline_value).unwrap_or(0),
            win_probability: u8::try_from(r.win_probability).unwrap_or(0),
            trend: std::array::from_fn(|i| {
                r.trend
                    .get(i)
                    .and_then(|v| u8::try_from(*v).ok())
                    .unwrap_or(0)
            }),
            last_interaction: Interaction {
                label: INTERACTION_TYPES
                    .into_iter()
                    .find(|t| *t == r.interaction_type)
                    .unwrap_or(INTERACTION_TYPES[0]),
                date: r.interaction_date,
            },
            activity_days: u16::try_from(days).unwrap_or(0),
            id: r.id,
            name: r.name,
            owner: r.owner,
        }
    }
}

/// An uploaded logo that passed the form's rules: (content type, bytes).
type Upload = (&'static str, Vec<u8>);

/// The New Company form's rules: values to a Company with this id and its logo, or a message for
/// the form.
fn build(
    id: String,
    input: NewCompany,
    owners: &[Owner],
) -> Result<(Company, Option<Upload>), &'static str> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Enter a company name.");
    }
    if name.chars().count() > 80 {
        return Err("Keep the company name under 80 characters.");
    }
    let upload = match input.logo {
        None => None,
        Some((content_type, bytes)) => {
            let content_type = LOGO_TYPES
                .into_iter()
                .find(|t| *t == content_type)
                .ok_or("Use a PNG, JPG, WebP or SVG image.")?;
            if bytes.len() > LOGO_MAX_BYTES {
                return Err("Keep the image under 2 MB.");
            }
            Some((content_type, bytes))
        }
    };
    let owner = owners
        .iter()
        .find(|o| o.name == input.owner)
        .or(owners.first())
        .ok_or("Choose an account owner.")?;
    let pick = |value: &str, default: Tag, segment: bool| {
        Tag::ALL
            .into_iter()
            .find(|t| matches!(t, Tag::Segment(_)) == segment && t.label() == value)
            .unwrap_or(default)
    };
    let segment = pick(&input.segment, Tag::Segment(Segment::Enterprise), true);
    let stage = pick(&input.stage, Tag::Stage(Stage::NewLogo), false);
    let whole = |value: &str| {
        value
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map_or(0, |v| v.max(0.0).round() as u64)
    };
    // Each Open Deal becomes a row, so a typo can't add millions.
    let open_deals = whole(&input.open_deals);
    if open_deals > MAX_NEW_OPEN_DEALS {
        return Err("Enter at most 100 open deals.");
    }
    // Pipeline Value is the sum of open Deals, so a value with none would be dropped.
    if open_deals == 0 && whole(&input.pipeline_value) > 0 {
        return Err("Add at least one open deal to hold the Pipeline Value.");
    }
    let today = today();
    let date = input.interaction_date.trim();
    let (date, days) = match day_number(date) {
        Some(day) if day <= today => (date.to_owned(), today - day),
        _ => (TODAY.to_owned(), 0),
    };
    let company = Company {
        id,
        name: name.to_owned(),
        logo: if upload.is_some() {
            Logo::Uploaded
        } else {
            Logo::None
        },
        tags: vec![segment, stage],
        owner: owner.name.clone(),
        open_deals: u32::try_from(open_deals).unwrap_or(0),
        // Pipeline Value is the sum of the open Deals, so with none there is none.
        pipeline_value: if open_deals == 0 {
            0
        } else {
            whole(&input.pipeline_value)
        },
        win_probability: input
            .win_probability
            .trim()
            .parse::<u8>()
            .map_or(50, |v| v.min(100)),
        // The default Activity Trend for a new Company; the column's default too.
        trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
        last_interaction: Interaction {
            date,
            label: INTERACTION_TYPES
                .into_iter()
                .find(|t| *t == input.interaction_type)
                .unwrap_or(INTERACTION_TYPES[0]),
        },
        activity_days: u16::try_from(days).unwrap_or(u16::MAX),
    };
    Ok((company, upload))
}

/// Lower case, runs of spaces to `-`, other symbols dropped.
fn slugify(name: &str) -> String {
    let mut out = String::new();
    for c in name.trim().to_lowercase().chars() {
        if c.is_alphanumeric() || c == '_' {
            out.push(c);
        } else if (c.is_whitespace() || c == '-') && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// The `YYYY-MM-DD` date of a day since 1970-01-01 (Howard Hinnant's `civil_from_days`).
pub fn iso_date(day: i64) -> String {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days since 1970-01-01 for a `YYYY-MM-DD` date (Howard Hinnant's `days_from_civil`).
pub fn day_number(iso: &str) -> Option<i64> {
    let b = iso.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return None;
    }
    let y: i64 = iso[0..4].parse().ok()?;
    let m: i64 = iso[5..7].parse().ok()?;
    let d: i64 = iso[8..10].parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// The built-in Companies the Demo Workspace is seeded with.
pub static COMPANIES: LazyLock<[Company; 18]> = LazyLock::new(|| {
    [
        Company {
            id: "lvmh".into(),
            name: "LVMH".into(),
            logo: Logo::Mono(asset!("../../assets/logos/lvmh.svg")),
            tags: vec![
                Tag::Segment(Segment::Enterprise),
                Tag::Stage(Stage::Upsell),
                Tag::Stage(Stage::Expansion),
                Tag::Stage(Stage::Renewal),
            ],
            owner: "Sarah Nguyen".into(),
            open_deals: 7,
            pipeline_value: 420000,
            win_probability: 70,
            trend: [4, 4, 10, 3, 2, 4, 7, 4, 11, 4, 11, 7, 4, 14],
            last_interaction: Interaction {
                date: "2026-06-18".into(),
                label: "QBR Call",
            },
            activity_days: 88,
        },
        Company {
            id: "disney".into(),
            name: "Disney".into(),
            logo: Logo::Mono(asset!("../../assets/logos/disney.svg")),
            tags: vec![
                Tag::Segment(Segment::Enterprise),
                Tag::Stage(Stage::NewLogo),
            ],
            owner: "James Taylor".into(),
            open_deals: 4,
            pipeline_value: 311242,
            win_probability: 51,
            trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
            last_interaction: Interaction {
                date: "2026-06-19".into(),
                label: "Demo",
            },
            activity_days: 87,
        },
        Company {
            id: "paypal".into(),
            name: "Paypal".into(),
            logo: Logo::Asset(asset!("../../assets/logos/paypal.svg")),
            tags: vec![Tag::Segment(Segment::Enterprise)],
            owner: "Maria Keller".into(),
            open_deals: 5,
            pipeline_value: 124232,
            win_probability: 22,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-06-22".into(),
                label: "Security",
            },
            activity_days: 84,
        },
        Company {
            id: "united-airlines".into(),
            name: "United Airlines".into(),
            logo: Logo::Mono(asset!("../../assets/logos/united-airlines.svg")),
            tags: vec![
                Tag::Segment(Segment::Enterprise),
                Tag::Stage(Stage::Renewal),
            ],
            owner: "Nia Jameson".into(),
            open_deals: 2,
            pipeline_value: 221231,
            win_probability: 77,
            trend: [4, 4, 5, 12, 5, 7, 11, 3, 11, 3, 11, 3, 7, 14],
            last_interaction: Interaction {
                date: "2026-06-25".into(),
                label: "Legal",
            },
            activity_days: 81,
        },
        Company {
            id: "apple".into(),
            name: "Apple".into(),
            logo: Logo::Mono(asset!("../../assets/logos/apple.svg")),
            tags: vec![Tag::Segment(Segment::Enterprise), Tag::Stage(Stage::Pilot)],
            owner: "Alex Santos".into(),
            open_deals: 6,
            pipeline_value: 530111,
            win_probability: 82,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-06-23".into(),
                label: "Exec",
            },
            activity_days: 83,
        },
        Company {
            id: "microsoft".into(),
            name: "Microsoft".into(),
            logo: Logo::Asset(asset!("../../assets/logos/microsoft.svg")),
            tags: vec![
                Tag::Segment(Segment::Strategic),
                Tag::Stage(Stage::Expansion),
            ],
            owner: "Mark Darnalds".into(),
            open_deals: 8,
            pipeline_value: 320222,
            win_probability: 86,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-06-27".into(),
                label: "Pilot",
            },
            activity_days: 79,
        },
        Company {
            id: "airbnb".into(),
            name: "Airbnb".into(),
            logo: Logo::Asset(asset!("../../assets/logos/airbnb.svg")),
            tags: vec![
                Tag::Stage(Stage::Upsell),
                Tag::Stage(Stage::Expansion),
                Tag::Segment(Segment::Smb),
                Tag::Stage(Stage::Pilot),
            ],
            owner: "Drew Nash".into(),
            open_deals: 3,
            pipeline_value: 122230,
            win_probability: 51,
            trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
            last_interaction: Interaction {
                date: "2026-06-28".into(),
                label: "Pricing",
            },
            activity_days: 78,
        },
        Company {
            id: "intercom".into(),
            name: "Intercom".into(),
            logo: Logo::Asset(asset!("../../assets/logos/intercom.svg")),
            tags: vec![Tag::Segment(Segment::Enterprise)],
            owner: "Lina Wong".into(),
            open_deals: 5,
            pipeline_value: 230112,
            win_probability: 61,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-07-02".into(),
                label: "Product",
            },
            activity_days: 74,
        },
        Company {
            id: "attio".into(),
            name: "Attio".into(),
            logo: Logo::Asset(asset!("../../assets/logos/attio.svg")),
            tags: vec![
                Tag::Segment(Segment::MidMarket),
                Tag::Stage(Stage::Upsell),
                Tag::Stage(Stage::Renewal),
                Tag::Stage(Stage::CoSell),
            ],
            owner: "Jamie Fox".into(),
            open_deals: 2,
            pipeline_value: 420222,
            win_probability: 38,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-07-18".into(),
                label: "Pricing",
            },
            activity_days: 58,
        },
        Company {
            id: "google".into(),
            name: "Google".into(),
            logo: Logo::Asset(asset!("../../assets/logos/google.svg")),
            tags: vec![
                Tag::Segment(Segment::Smb),
                Tag::Stage(Stage::Expansion),
                Tag::Stage(Stage::Pilot),
            ],
            owner: "Kate Chen".into(),
            open_deals: 8,
            pipeline_value: 112277,
            win_probability: 24,
            trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
            last_interaction: Interaction {
                date: "2026-07-14".into(),
                label: "Renewal",
            },
            activity_days: 62,
        },
        Company {
            id: "netflix".into(),
            name: "Netflix".into(),
            logo: Logo::Asset(asset!("../../assets/logos/netflix.svg")),
            tags: vec![Tag::Segment(Segment::MidMarket)],
            owner: "Ricky Brown".into(),
            open_deals: 3,
            pipeline_value: 221221,
            win_probability: 72,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-07-21".into(),
                label: "Pilot",
            },
            activity_days: 55,
        },
        Company {
            id: "spotify".into(),
            name: "Spotify".into(),
            logo: Logo::Asset(asset!("../../assets/logos/spotify.svg")),
            tags: vec![
                Tag::Stage(Stage::LandAndExpand),
                Tag::Stage(Stage::Expansion),
                Tag::Segment(Segment::Strategic),
            ],
            owner: "Hannah Mills".into(),
            open_deals: 5,
            pipeline_value: 170991,
            win_probability: 55,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-07-28".into(),
                label: "Expansion",
            },
            activity_days: 48,
        },
        Company {
            id: "shopify".into(),
            name: "Shopify".into(),
            logo: Logo::Asset(asset!("../../assets/logos/shopify.svg")),
            tags: vec![
                Tag::Segment(Segment::MidMarket),
                Tag::Stage(Stage::CoSell),
                Tag::Stage(Stage::Expansion),
            ],
            owner: "Emma Green".into(),
            open_deals: 9,
            pipeline_value: 139007,
            win_probability: 45,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-08-05".into(),
                label: "Renewal",
            },
            activity_days: 40,
        },
        Company {
            id: "zoom".into(),
            name: "Zoom".into(),
            logo: Logo::Asset(asset!("../../assets/logos/zoom.svg")),
            tags: vec![
                Tag::Segment(Segment::MidMarket),
                Tag::Stage(Stage::Expansion),
                Tag::Stage(Stage::LandAndExpand),
                Tag::Stage(Stage::Renewal),
            ],
            owner: "Oliver Chan".into(),
            open_deals: 8,
            pipeline_value: 289921,
            win_probability: 38,
            trend: [4, 4, 5, 12, 5, 7, 11, 3, 11, 3, 11, 3, 7, 14],
            last_interaction: Interaction {
                date: "2026-08-18".into(),
                label: "Partner",
            },
            activity_days: 27,
        },
        Company {
            id: "slack".into(),
            name: "Slack".into(),
            logo: Logo::Asset(asset!("../../assets/logos/slack.svg")),
            tags: vec![Tag::Segment(Segment::MidMarket), Tag::Stage(Stage::CoSell)],
            owner: "Ava Brooks".into(),
            open_deals: 4,
            pipeline_value: 333221,
            win_probability: 23,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-08-21".into(),
                label: "Discovery",
            },
            activity_days: 24,
        },
        Company {
            id: "stripe".into(),
            name: "Stripe".into(),
            logo: Logo::Asset(asset!("../../assets/logos/stripe.svg")),
            tags: vec![
                Tag::Stage(Stage::Expansion),
                Tag::Segment(Segment::Smb),
                Tag::Stage(Stage::Upsell),
                Tag::Stage(Stage::Pilot),
            ],
            owner: "Noah Lee".into(),
            open_deals: 3,
            pipeline_value: 442231,
            win_probability: 44,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-09-06".into(),
                label: "Demo",
            },
            activity_days: 8,
        },
        Company {
            id: "snowflake".into(),
            name: "Snowflake".into(),
            logo: Logo::Asset(asset!("../../assets/logos/snowflake.svg")),
            tags: vec![Tag::Segment(Segment::Enterprise)],
            owner: "Grace Miller".into(),
            open_deals: 6,
            pipeline_value: 520000,
            win_probability: 24,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-09-08".into(),
                label: "Pricing",
            },
            activity_days: 6,
        },
        Company {
            id: "hubspot".into(),
            name: "Hubspot".into(),
            logo: Logo::Asset(asset!("../../assets/logos/hubspot.svg")),
            tags: vec![
                Tag::Segment(Segment::MidMarket),
                Tag::Stage(Stage::Expansion),
                Tag::Stage(Stage::CoSell),
                Tag::Stage(Stage::Renewal),
                Tag::Stage(Stage::Pilot),
            ],
            owner: "Chloe Park".into(),
            open_deals: 2,
            pipeline_value: 210123,
            win_probability: 52,
            trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
            last_interaction: Interaction {
                date: "2026-09-12".into(),
                label: "QBR Call",
            },
            activity_days: 2,
        },
    ]
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{db::demo_workspace, users};

    /// The built-in Companies and Owners, as the Demo Workspace holds them.
    fn builtin() -> (Vec<Company>, Vec<Owner>) {
        (COMPANIES.to_vec(), OWNERS.to_vec())
    }

    fn rows(filters: &Filters) -> Vec<Company> {
        let (rows, owners) = builtin();
        filter_companies(rows, filters, &owners)
    }

    #[test]
    fn every_company_has_exactly_one_segment() {
        for company in COMPANIES.iter() {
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
        for company in COMPANIES.iter() {
            assert!(OWNERS.iter().any(|o| o.name == company.owner));
        }
    }

    #[test]
    fn formats() {
        assert_eq!(format_money(420000), "420,000");
        assert_eq!(format_money(999), "999");
        assert_eq!(format_date("2026-09-03"), "Sept 3");
    }

    #[test]
    fn split_tags_keeps_two_within_budget() {
        // LVMH: Enterprise, Upsell, Expansion, Renewal
        let (shown, hidden) = split_tags(&COMPANIES[0].tags);
        assert_eq!((shown.len(), hidden), (2, 2));
    }

    fn names(filters: Filters) -> Vec<String> {
        rows(&filters).into_iter().map(|c| c.name).collect()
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
            owner: Some("Noah Lee".into()),
            ..Filters::default()
        });
        assert_eq!(rows, ["Stripe"]);
    }

    #[test]
    fn filters_by_segment_and_keeps_segments_out_of_stage() {
        let smb = names(Filters {
            segment: Some(Tag::Segment(Segment::Smb)),
            ..Filters::default()
        });
        assert!(smb.iter().any(|n| n == "Google") && smb.len() < 18);
        for segment in Tag::ALL.into_iter().filter(|t| t.is_segment()) {
            let f = Filters {
                segment: Some(segment),
                ..Filters::default()
            };
            assert!(rows(&f).iter().all(|c| c.tags.contains(&segment)));
            assert_eq!(f.active_count(), 1);
        }
        // Each list accepts only its own kind of Tag.
        let f = Filters::parse(None, None, Some("SMB"), None, None, Some("Pilot"), &[]);
        assert_eq!((f.stage, f.segment), (None, None));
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
    fn active_count_ignores_sort() {
        assert_eq!(Filters::default().active_count(), 0);
        let f = Filters::parse(
            Some("name"),
            Some("nope"),
            None,
            Some("30"),
            None,
            None,
            &OWNERS[..],
        );
        assert_eq!(f.active_count(), 1);
    }

    #[test]
    fn parse_falls_back_on_unknown_values() {
        let f = Filters::parse(
            Some("name"),
            Some("Noah Lee"),
            Some("Land & Expand"),
            Some("30"),
            Some("sdr"),
            Some("SMB"),
            &OWNERS[..],
        );
        assert_eq!(f.sort, SortKey::Name);
        assert_eq!(f.owner.as_deref(), Some("Noah Lee"));
        assert_eq!(f.stage, Some(Tag::Stage(Stage::LandAndExpand)));
        assert_eq!(f.window, 30);
        assert_eq!(f.team, Some(Team::Sdr));
        assert_eq!(f.segment, Some(Tag::Segment(Segment::Smb)));
        let junk = Filters::parse(
            Some("price"),
            Some("Nobody"),
            Some("x"),
            Some("45"),
            Some("nope"),
            Some("y"),
            &OWNERS[..],
        );
        assert!(junk.is_default());
    }

    #[test]
    fn href_round_trips_and_omits_defaults() {
        assert_eq!(Filters::default().href(), "/");
        let f = Filters::parse(
            None,
            Some("Noah Lee"),
            Some("Land & Expand"),
            Some("7"),
            Some("mid-market"),
            Some("Mid-Market"),
            &OWNERS[..],
        );
        assert_eq!(
            f.href(),
            "/?owner=Noah%20Lee&team=mid-market&segment=Mid-Market&stage=Land%20%26%20Expand&window=7"
        );
    }

    #[test]
    fn team_filter_keeps_only_its_owners_companies() {
        for team in Team::ALL {
            let f = Filters {
                team: Some(team),
                ..Filters::default()
            };
            let kept = rows(&f);
            assert!(!kept.is_empty(), "{team:?}");
            assert!(
                kept.iter()
                    .all(|c| owner_of(&OWNERS[..], &c.owner).team == Some(team))
            );
            assert_eq!(f.active_count(), 1);
        }
        let all = rows(&Filters::default()).len();
        let split: usize = Team::ALL
            .into_iter()
            .map(|team| {
                rows(&Filters {
                    team: Some(team),
                    ..Filters::default()
                })
                .len()
            })
            .sum();
        assert_eq!(split, all);
        // Team and Owner combine: an Owner outside the Team leaves nothing.
        let none = rows(&Filters {
            team: Some(Team::Sdr),
            owner: Some(OWNERS[0].name.clone()),
            ..Filters::default()
        });
        assert!(none.is_empty());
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
        let noah = rows(&Filters {
            owner: Some("Noah Lee".into()),
            ..Filters::default()
        });
        let csv = companies_csv(&noah);
        let lines: Vec<_> = csv.split("\r\n").collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("\u{FEFF}Company,Segment & Stage,"));
        assert!(lines[1].starts_with("Stripe,"), "{}", lines[1]);
        assert!(lines[1].contains(",Noah Lee,"));
    }

    #[test]
    fn export_keeps_only_ticked_rows_in_table_order() {
        let rows = rows(&Filters::default());
        assert_eq!(keep_selected(rows.clone(), &[]).len(), rows.len());
        let ids = selected_ids("sort=name&id=stripe&id=nope&id=apple&idx=zoom");
        assert_eq!(ids, ["stripe", "nope", "apple"]);
        let kept: Vec<_> = keep_selected(rows, &ids)
            .into_iter()
            .map(|c| c.id)
            .collect();
        assert_eq!(kept, ["apple", "stripe"]); // Pipeline Value order; "nope" ignored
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
    fn day_number_counts_days() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(
            day_number("2026-09-14").unwrap() - day_number("2026-08-15").unwrap(),
            30
        );
        assert_eq!(
            day_number("2024-03-01").unwrap() - day_number("2024-02-28").unwrap(),
            2
        );
        assert_eq!(day_number("2026-13-01"), None);
        assert_eq!(day_number("nope"), None);
    }

    async fn workspace_of(user: i64) -> WorkspaceId {
        WorkspaceId(
            sqlx::query_scalar("select workspace_id from memberships where user_id = $1")
                .bind(user)
                .fetch_one(pool())
                .await
                .unwrap(),
        )
    }

    #[sqlx::test]
    async fn add_company_validates_and_stores_in_its_workspace_only(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ws = workspace_of(ana).await;
        assert!(companies(ws).await.unwrap().is_empty());
        assert_eq!(
            add_company(
                ws,
                NewCompany {
                    name: "  ".into(),
                    ..NewCompany::default()
                }
            )
            .await
            .unwrap()
            .err(),
            Some("Enter a company name.")
        );
        let bad_logo = NewCompany {
            name: "Acme".into(),
            logo: Some(("text/html".into(), b"<script>".to_vec())),
            ..NewCompany::default()
        };
        assert!(add_company(ws, bad_logo).await.unwrap().is_err());

        // A Pipeline Value needs an open Deal to hold it.
        let no_deals = NewCompany {
            name: "Acme".into(),
            pipeline_value: "250000".into(),
            open_deals: "-3".into(),
            ..NewCompany::default()
        };
        assert_eq!(
            add_company(ws, no_deals).await.unwrap().err(),
            Some("Add at least one open deal to hold the Pipeline Value.")
        );

        let acme = add_company(
            ws,
            NewCompany {
                name: " Acme  Inc. ".into(),
                segment: "SMB".into(),
                stage: "Nope".into(),
                owner: "Ana".into(),
                pipeline_value: "250000.4".into(),
                open_deals: "2".into(),
                win_probability: "250".into(),
                interaction_date: "2026-08-15".into(),
                interaction_type: "Demo".into(),
                logo: Some(("image/png".into(), vec![1, 2, 3])),
                remove_logo: false,
            },
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!((&acme.id[..], &acme.name[..]), ("acme-inc-1", "Acme  Inc."));
        assert_eq!(
            acme.tags,
            [Tag::Segment(Segment::Smb), Tag::Stage(Stage::NewLogo)]
        );
        assert_eq!(acme.owner, "Ana");
        assert_eq!(
            (acme.pipeline_value, acme.open_deals, acme.win_probability),
            (250_000, 2, 100)
        );
        assert_eq!(
            (acme.last_interaction.label, acme.activity_days),
            ("Demo", 30)
        );
        assert_eq!(acme.logo, Logo::Uploaded);

        // A future date falls back to today; an Owner outside the Workspace to its first.
        let later = add_company(
            ws,
            NewCompany {
                name: "Later".into(),
                owner: "Noah Lee".into(),
                interaction_date: "2030-01-01".into(),
                ..NewCompany::default()
            },
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            (&later.last_interaction.date[..], later.activity_days),
            (TODAY, 0)
        );
        assert_eq!(later.owner, "Ana");
        assert_eq!(later.logo, Logo::None);

        // Read back from Postgres, newest first, as they were added.
        let stored = companies(ws).await.unwrap();
        let ids: Vec<_> = stored.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["later-2", "acme-inc-1"]);
        let acme = company_by_id(ws, "acme-inc-1").await.unwrap().unwrap();
        assert_eq!(
            (
                acme.pipeline_value,
                acme.win_probability,
                acme.activity_days,
                acme.logo
            ),
            (250_000, 100, 30, Logo::Uploaded)
        );
        assert_eq!(
            uploaded_logo(ws, "acme-inc-1").await.unwrap(),
            Some(("image/png", vec![1, 2, 3]))
        );
        assert_eq!(owners(ws).await.unwrap()[0].name, "Ana");

        // Another Workspace doesn't see them.
        let demo = demo_workspace().await.unwrap();
        assert!(company_by_id(demo, "acme-inc-1").await.unwrap().is_none());
        assert!(uploaded_logo(demo, "acme-inc-1").await.unwrap().is_none());

        // The table holds 64 rows.
        while company_count(ws).await.unwrap() < MAX_COMPANIES {
            add_company(
                ws,
                NewCompany {
                    name: "Filler".into(),
                    ..NewCompany::default()
                },
            )
            .await
            .unwrap()
            .unwrap();
        }
        assert!(
            add_company(
                ws,
                NewCompany {
                    name: "One more".into(),
                    ..NewCompany::default()
                }
            )
            .await
            .unwrap()
            .is_err()
        );
    }

    #[sqlx::test]
    async fn two_adds_at_once_take_different_ids(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ws = workspace_of(ana).await;
        let add = || {
            add_company(
                ws,
                NewCompany {
                    name: "Acme".into(),
                    ..NewCompany::default()
                },
            )
        };
        let (a, b) = tokio::join!(add(), add());
        let mut ids = [a.unwrap().unwrap().id, b.unwrap().unwrap().id];
        ids.sort();
        assert_eq!(ids, ["acme-1", "acme-2"]);
    }

    #[sqlx::test]
    async fn edit_and_delete_touch_only_that_workspaces_company(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ben = users::sign_up("Ben", "ben@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let (a, b) = (workspace_of(ana).await, workspace_of(ben).await);
        let new = |name: &str| NewCompany {
            name: name.into(),
            open_deals: "1".into(),
            pipeline_value: "500".into(),
            logo: Some(("image/png".into(), vec![1])),
            ..NewCompany::default()
        };
        for (ws, name) in [(a, "Acme"), (a, "Acme"), (b, "Acme")] {
            add_company(ws, new(name)).await.unwrap().unwrap();
        }
        let edit = |name: &str| NewCompany {
            name: name.into(),
            segment: "SMB".into(),
            ..NewCompany::default()
        };

        // Ben can't reach the id only Ana has.
        assert_eq!(
            update_company(b, "acme-2", edit("Mine")).await.unwrap(),
            Ok(false)
        );
        assert!(!delete_company(b, "acme-2").await.unwrap());
        assert_eq!(
            company_by_id(a, "acme-2").await.unwrap().unwrap().name,
            "Acme"
        );

        assert_eq!(
            update_company(a, "acme-1", edit(" ")).await.unwrap(),
            Err("Enter a company name.")
        );
        assert_eq!(
            update_company(a, "acme-1", edit("Zed")).await.unwrap(),
            Ok(true)
        );
        let zed = company_by_id(a, "acme-1").await.unwrap().unwrap();
        assert_eq!(
            (
                &zed.name[..],
                zed.tags[0],
                zed.open_deals,
                zed.pipeline_value,
                zed.logo
            ),
            ("Zed", Tag::Segment(Segment::Smb), 1, 500, Logo::Uploaded)
        );
        let remove = NewCompany {
            remove_logo: true,
            ..edit("Zed")
        };
        update_company(a, "acme-1", remove).await.unwrap().unwrap();
        assert!(uploaded_logo(a, "acme-1").await.unwrap().is_none());

        // Deleting takes the Company's dependent rows, and only in Ana's Workspace.
        sqlx::raw_sql(
            "insert into contacts (workspace_id, company_id, name, title, email, phone)
                 select workspace_id, id, 'C', 't', 'e', 'p' from companies where id = 'acme-1';
             insert into activities (workspace_id, company_id, kind, label, date)
                 select workspace_id, id, 'Call', 'Demo', current_date from companies where id = 'acme-1';
             insert into notifications (workspace_id, company_id, message, time)
                 select workspace_id, id, 'm', 'now' from companies where id = 'acme-1';
             insert into read_notifications (user_id, notification_id)
                 select m.user_id, n.id from notifications n
                 join memberships m using (workspace_id) join companies c
                     on c.workspace_id = n.workspace_id and c.id = n.company_id
                 where c.id = 'acme-1';",
        )
        .execute(pool())
        .await
        .unwrap();
        assert!(delete_company(a, "acme-1").await.unwrap());
        for table in ["deals", "contacts", "activities", "notifications"] {
            let left: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "select count(*) from {table} where workspace_id = $1 and company_id = 'acme-1'"
            )))
            .bind(a.0)
            .fetch_one(pool())
            .await
            .unwrap();
            assert_eq!(left, 0, "{table}");
        }
        assert!(company_by_id(b, "acme-1").await.unwrap().is_some());
        // Ana's read mark went with her Notification; Ben's rows stay.
        let left: (i64, i64, i64, i64) = sqlx::query_as(
            "select (select count(*) from contacts), (select count(*) from activities),
                    (select count(*) from notifications where workspace_id = $1),
                    (select count(*) from read_notifications r join notifications n
                        on n.id = r.notification_id where n.workspace_id = $1)",
        )
        .bind(b.0)
        .fetch_one(pool())
        .await
        .unwrap();
        // The demo's built-in rows are in contacts and activities too.
        let demo = demo_workspace().await.unwrap();
        let demo_rows: (i64, i64) = sqlx::query_as(
            "select (select count(*) from contacts where workspace_id = $1),
                    (select count(*) from activities where workspace_id = $1)",
        )
        .bind(demo.0)
        .fetch_one(pool())
        .await
        .unwrap();
        assert_eq!(
            (left.0 - demo_rows.0, left.1 - demo_rows.1, left.2, left.3),
            (1, 1, 1, 1)
        );

        // With acme-2 left, the next add doesn't take its id.
        delete_company(a, "acme-2").await.unwrap();
        add_company(a, new("Acme")).await.unwrap().unwrap();
        add_company(a, new("Acme")).await.unwrap().unwrap();
        delete_company(a, "acme-1").await.unwrap();
        assert_eq!(
            add_company(a, new("Acme")).await.unwrap().unwrap().id,
            "acme-3"
        );
    }

    #[sqlx::test]
    async fn the_demo_workspace_holds_the_built_in_companies_and_owners(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        // Seeding again changes nothing.
        seed_demo().await.unwrap();
        let demo = demo_workspace().await.unwrap();
        let (want, want_owners) = builtin();
        let got = companies(demo).await.unwrap();
        assert_eq!(got.len(), want.len());
        for (g, w) in got.iter().zip(&want) {
            assert_eq!(
                (&g.id, &g.name, &g.tags, &g.owner, g.logo, g.trend),
                (&w.id, &w.name, &w.tags, &w.owner, w.logo, w.trend)
            );
            assert_eq!(
                (g.open_deals, g.pipeline_value, g.win_probability),
                (w.open_deals, w.pipeline_value, w.win_probability)
            );
            assert_eq!(
                (
                    &g.last_interaction.date,
                    g.last_interaction.label,
                    g.activity_days
                ),
                (
                    &w.last_interaction.date,
                    w.last_interaction.label,
                    w.activity_days
                )
            );
        }
        // The Demo User is a Member but not an Owner.
        users::demo_user().await.unwrap();
        assert_eq!(owners(demo).await.unwrap(), want_owners);
        assert_eq!(
            company_by_id(demo, "united-airlines")
                .await
                .unwrap()
                .unwrap()
                .name,
            "United Airlines"
        );
        assert!(company_by_id(demo, "nope").await.unwrap().is_none());
        let details = |ws, name| async move {
            let d = owner_details(ws, name).await.unwrap()?;
            Some((d.title, d.email, d.phone))
        };
        assert_eq!(
            details(demo, "Noah Lee").await,
            Some((
                "Senior Account Executive".to_owned(),
                "noah.lee@crm.com".to_owned(),
                Some("+1 (202) 214-6075".to_owned())
            ))
        );
        assert_eq!(
            details(demo, "James Taylor").await.unwrap().0,
            "Account Executive"
        );
        // A real Member shows their own email and role, and no made-up phone, even under a
        // built-in Owner's name.
        let noah = users::sign_up("Noah Lee", "noah@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            details(workspace_of(noah).await, "Noah Lee").await,
            Some(("Admin".to_owned(), "noah@example.com".to_owned(), None))
        );
        assert_eq!(details(demo, "Nobody").await, None);
        // No password signs in as a built-in Owner.
        assert!(
            users::sign_in("noah-lee@owners.crms.invalid", "!")
                .await
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn profile_roles_accounts_and_totals() {
        assert_eq!(
            Filters::default().href_with_profile("Noah Lee"),
            "/?profile=Noah%20Lee"
        );
        assert!(profile_by_name(&OWNERS[..], "nope").is_none());
        // The Current User's profile covers every Company, largest Pipeline Value first.
        let all = profile_accounts(COMPANIES.to_vec(), None);
        assert_eq!(all.len(), COMPANIES.len());
        assert!(
            all.windows(2)
                .all(|w| w[0].pipeline_value >= w[1].pipeline_value)
        );
        let own = profile_accounts(COMPANIES.to_vec(), Some("Noah Lee"));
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
    fn detail_numbers() {
        // Pipeline Health and activity on Apple (82%, 6 deals).
        let apple = builtin_company("apple").unwrap();
        assert_eq!(pipeline_health(apple), [31, 53, 31]);
        let a = company_activity(apple);
        assert_eq!(
            (a.total, a.touches, a.emails, a.meetings, a.calls),
            (90, 24, 10, 3, 7)
        );
    }
}
