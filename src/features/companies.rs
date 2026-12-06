//! Companies, Owners and Tags (see GLOSSARY.md). The demo data is compiled in; Companies added
//! with the form are stored in Postgres (ADR 0002). Every Company has exactly one Segment.

use std::sync::{PoisonError, RwLock};

use topcoat::asset::{Asset, asset};

use crate::features::activities::last_interaction;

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

pub struct Owner {
    pub name: &'static str,
    pub avatar: Asset,
    pub team: Team,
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

pub struct Interaction {
    /// ISO date, `YYYY-MM-DD`.
    pub date: &'static str,
    pub label: &'static str,
}

/// A Company's logo: a built-in file, one uploaded with the New Company form (served from
/// `/logos/{id}`), or none (its initial is shown).
pub enum Logo {
    Asset(Asset),
    /// White artwork, darkened in light mode so it stays visible.
    Mono(Asset),
    Uploaded {
        content_type: &'static str,
        bytes: &'static [u8],
    },
    None,
}

pub struct Company {
    /// URL slug: `?company=<id>`.
    pub id: &'static str,
    pub name: &'static str,
    pub logo: Logo,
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

pub fn owner(name: &str) -> &'static Owner {
    OWNERS.iter().find(|o| o.name == name).unwrap_or(&OWNERS[0])
}

/// An Owner: `?profile=<name>`. An unknown name opens nothing.
pub fn profile_by_name(name: &str) -> Option<&'static Owner> {
    OWNERS.iter().find(|o| o.name == name)
}

/// Demo roles: anyone not an Owner (a Current User) is Head of Sales, every third Owner a senior one.
pub fn owner_role(name: &str) -> &'static str {
    match OWNERS.iter().position(|o| o.name == name) {
        None => "Head of Sales",
        Some(i) if i % 3 == 0 => "Senior Account Executive",
        Some(_) => "Account Executive",
    }
}

/// The Companies on a profile, by Pipeline Value: an Owner's, or every one for the Current User
/// (`None`).
pub fn profile_accounts(owner: Option<&str>) -> Vec<&'static Company> {
    let mut rows: Vec<_> = companies()
        .into_iter()
        .filter(|c| owner.is_none_or(|o| c.owner == o))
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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Filters {
    pub sort: SortKey,
    /// An Owner's name; `None` is all Owners.
    pub owner: Option<&'static str>,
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
    /// Reads the query values. They are user input: anything unknown falls back to its default.
    pub fn parse(
        sort: Option<&str>,
        owner: Option<&str>,
        stage: Option<&str>,
        window: Option<&str>,
        team: Option<&str>,
        segment: Option<&str>,
    ) -> Self {
        let default = Filters::default();
        Filters {
            sort: SortKey::ALL
                .into_iter()
                .find(|k| Some(k.slug()) == sort)
                .unwrap_or(default.sort),
            owner: OWNERS.iter().map(|o| o.name).find(|n| Some(*n) == owner),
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
        if let Some(owner) = self.owner {
            pairs.push(("owner", owner.to_owned()));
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

/// The Companies the table shows for `filters`, in order.
pub fn filter_companies(filters: &Filters) -> Vec<&'static Company> {
    let mut rows: Vec<_> = companies()
        .into_iter()
        .filter(|c| filters.owner.is_none_or(|o| c.owner == o))
        .filter(|c| filters.team.is_none_or(|t| owner(c.owner).team == t))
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
        SortKey::Name => rows.sort_by_key(|c| c.name),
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
pub fn keep_selected<'a>(rows: Vec<&'a Company>, ids: &[&str]) -> Vec<&'a Company> {
    if ids.is_empty() {
        return rows;
    }
    rows.into_iter().filter(|c| ids.contains(&c.id)).collect()
}

/// The Company with this URL id, whatever the filters show (hidden ones open too).
pub fn company_by_id(id: &str) -> Option<&'static Company> {
    companies().into_iter().find(|c| c.id == id)
}

/// Demo email and phone, derived from the Owner's place in [`OWNERS`].
pub fn owner_contact(name: &str) -> (String, String) {
    let i = OWNERS.iter().position(|o| o.name == name).unwrap_or(0);
    let email = format!("{}@crm.com", name.to_lowercase().replacen(' ', ".", 1));
    let phone = format!("+1 (202) {:03}-{:04}", 199 + i, (5520 + i * 37) % 10_000);
    (email, phone)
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

pub static OWNERS: [Owner; 18] = [
    Owner {
        name: "Sarah Nguyen",
        avatar: asset!("../../assets/avatars/avatar-1.png"),
        team: Team::StrategicAes,
    },
    Owner {
        name: "James Taylor",
        avatar: asset!("../../assets/avatars/avatar-2.png"),
        team: Team::StrategicAes,
    },
    Owner {
        name: "Maria Keller",
        avatar: asset!("../../assets/avatars/avatar-3.png"),
        team: Team::StrategicAes,
    },
    Owner {
        name: "Nia Jameson",
        avatar: asset!("../../assets/avatars/avatar-4.png"),
        team: Team::StrategicAes,
    },
    Owner {
        name: "Alex Santos",
        avatar: asset!("../../assets/avatars/avatar-5.png"),
        team: Team::StrategicAes,
    },
    Owner {
        name: "Mark Darnalds",
        avatar: asset!("../../assets/avatars/avatar-6.png"),
        team: Team::StrategicAes,
    },
    Owner {
        name: "Drew Nash",
        avatar: asset!("../../assets/avatars/avatar-7.png"),
        team: Team::MidMarket,
    },
    Owner {
        name: "Lina Wong",
        avatar: asset!("../../assets/avatars/avatar-8.png"),
        team: Team::MidMarket,
    },
    Owner {
        name: "Jamie Fox",
        avatar: asset!("../../assets/avatars/avatar-9.png"),
        team: Team::MidMarket,
    },
    Owner {
        name: "Kate Chen",
        avatar: asset!("../../assets/avatars/avatar-10.png"),
        team: Team::MidMarket,
    },
    Owner {
        name: "Ricky Brown",
        avatar: asset!("../../assets/avatars/avatar-1.png"),
        team: Team::MidMarket,
    },
    Owner {
        name: "Hannah Mills",
        avatar: asset!("../../assets/avatars/avatar-2.png"),
        team: Team::MidMarket,
    },
    Owner {
        name: "Emma Green",
        avatar: asset!("../../assets/avatars/avatar-3.png"),
        team: Team::Sdr,
    },
    Owner {
        name: "Oliver Chan",
        avatar: asset!("../../assets/avatars/avatar-4.png"),
        team: Team::Sdr,
    },
    Owner {
        name: "Ava Brooks",
        avatar: asset!("../../assets/avatars/avatar-5.png"),
        team: Team::Sdr,
    },
    Owner {
        name: "Noah Lee",
        avatar: asset!("../../assets/avatars/avatar-6.png"),
        team: Team::Sdr,
    },
    Owner {
        name: "Grace Miller",
        avatar: asset!("../../assets/avatars/avatar-7.png"),
        team: Team::Sdr,
    },
    Owner {
        name: "Chloe Park",
        avatar: asset!("../../assets/avatars/avatar-8.png"),
        team: Team::Sdr,
    },
];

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

/// The table's row selection is a 64-bit mask, so it holds 64 Companies at most.
pub const MAX_COMPANIES: usize = 64;

// shortcut: added Companies are leaked into `&'static` (at most 64, so bounded) and cached in
// this process, which is right only while one instance serves; query per request if it scales out.
/// Companies added with the New Company form, newest first, as stored in Postgres (ADR 0002).
static ADDED: RwLock<Vec<&'static Company>> = RwLock::new(Vec::new());

/// Held across an add, so two at once can't take the same id or pass the 64-row cap.
static ADDING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Every Company: the added ones, newest first, then the built-in ones.
pub fn companies() -> Vec<&'static Company> {
    let added = ADDED.read().unwrap_or_else(PoisonError::into_inner);
    added.iter().copied().chain(COMPANIES.iter()).collect()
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
}

/// Validates and stores a new Company. A blank name, a bad logo or a full table is refused
/// with a message for the form (the inner `Err`); other values fall back to the form's
/// defaults. The outer `Err` is a database failure.
pub async fn add_company(
    input: NewCompany,
) -> sqlx::Result<Result<&'static Company, &'static str>> {
    let _adding = ADDING.lock().await;
    let n = ADDED.read().unwrap_or_else(PoisonError::into_inner).len();
    let slug = slugify(input.name.trim());
    let id = format!(
        "{}-{}",
        if slug.is_empty() { "company" } else { &slug },
        n + 1
    );
    // Before `build`, which leaks the logo's bytes.
    if n + COMPANIES.len() >= MAX_COMPANIES {
        return Ok(Err("The table is full."));
    }
    let company = match build(id, input) {
        Ok(company) => company,
        Err(message) => return Ok(Err(message)),
    };
    let [segment, stage] = company.tags else {
        unreachable!("build gives a Segment and a Stage")
    };
    let (logo_type, logo) = match &company.logo {
        Logo::Uploaded {
            content_type,
            bytes,
        } => (Some(*content_type), Some(*bytes)),
        _ => (None, None),
    };
    sqlx::query(
        "insert into companies (id, name, segment, stage, owner, open_deals, pipeline_value, win_probability, interaction_date, interaction_type, logo_type, logo)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9::date, $10, $11, $12)",
    )
    .bind(company.id)
    .bind(company.name)
    .bind(segment.label())
    .bind(stage.label())
    .bind(company.owner)
    .bind(i32::try_from(company.open_deals).unwrap_or(i32::MAX))
    .bind(i64::try_from(company.pipeline_value).unwrap_or(i64::MAX))
    .bind(i16::from(company.win_probability))
    .bind(company.last_interaction.date)
    .bind(company.last_interaction.label)
    .bind(logo_type)
    .bind(logo)
    .execute(crate::features::db::pool())
    .await?;
    let company: &'static Company = Box::leak(Box::new(company));
    ADDED
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(0, company);
    Ok(Ok(company))
}

/// Reads the stored Companies into memory, replacing what was there; [`crate::features::db::init`]
/// calls it at startup. Stored rows pass through the same rules as the form, so they come back
/// exactly as they were added.
#[expect(
    clippy::print_stderr,
    reason = "no logger yet; stderr is what Render keeps"
)]
pub async fn load() -> sqlx::Result<()> {
    let rows: Vec<StoredCompany> = sqlx::query_as(
        "select id, name, segment, stage, owner, open_deals, pipeline_value, win_probability,
                interaction_date::text as interaction_date, interaction_type, logo_type, logo
         from companies order by created_at desc, id desc",
    )
    .fetch_all(crate::features::db::pool())
    .await?;
    let loaded = rows
        .into_iter()
        .filter_map(|r| {
            let id = r.id.clone();
            build(id, r.into())
                .inspect_err(|e| eprintln!("skipping a stored Company: {e}"))
                .ok()
        })
        .map(|c| &*Box::leak(Box::new(c)))
        .collect();
    *ADDED.write().unwrap_or_else(PoisonError::into_inner) = loaded;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct StoredCompany {
    id: String,
    name: String,
    segment: String,
    stage: String,
    owner: String,
    open_deals: i32,
    pipeline_value: i64,
    win_probability: i16,
    interaction_date: String,
    interaction_type: String,
    logo_type: Option<String>,
    logo: Option<Vec<u8>>,
}

impl From<StoredCompany> for NewCompany {
    fn from(r: StoredCompany) -> Self {
        NewCompany {
            name: r.name,
            segment: r.segment,
            stage: r.stage,
            owner: r.owner,
            pipeline_value: r.pipeline_value.to_string(),
            open_deals: r.open_deals.to_string(),
            win_probability: r.win_probability.to_string(),
            interaction_date: r.interaction_date,
            interaction_type: r.interaction_type,
            logo: r.logo_type.zip(r.logo),
        }
    }
}

/// The New Company form's rules: values to a Company with this id, or a message for the form.
fn build(id: String, input: NewCompany) -> Result<Company, &'static str> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Enter a company name.");
    }
    if name.chars().count() > 80 {
        return Err("Keep the company name under 80 characters.");
    }
    let logo = match input.logo {
        None => Logo::None,
        Some((content_type, bytes)) => {
            let content_type = LOGO_TYPES
                .into_iter()
                .find(|t| *t == content_type)
                .ok_or("Use a PNG, JPG, WebP or SVG image.")?;
            if bytes.len() > LOGO_MAX_BYTES {
                return Err("Keep the image under 2 MB.");
            }
            Logo::Uploaded {
                content_type,
                bytes: Box::leak(bytes.into_boxed_slice()),
            }
        }
    };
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
    let today = today();
    let date = input.interaction_date.trim();
    let (date, days) = match day_number(date) {
        Some(day) if day <= today => (date.to_owned(), today - day),
        _ => (TODAY.to_owned(), 0),
    };
    Ok(Company {
        id: Box::leak(id.into_boxed_str()),
        name: Box::leak(name.to_owned().into_boxed_str()),
        logo,
        tags: Box::leak(Box::new([segment, stage])),
        owner: owner(&input.owner).name,
        open_deals: u32::try_from(whole(&input.open_deals)).unwrap_or(u32::MAX),
        pipeline_value: whole(&input.pipeline_value),
        win_probability: input
            .win_probability
            .trim()
            .parse::<u8>()
            .map_or(50, |v| v.min(100)),
        // The default Activity Trend for a new Company.
        trend: [4, 4, 5, 5, 2, 7, 11, 7, 5, 7, 5, 3, 7, 14],
        last_interaction: Interaction {
            date: Box::leak(date.into_boxed_str()),
            label: INTERACTION_TYPES
                .into_iter()
                .find(|t| *t == input.interaction_type)
                .unwrap_or(INTERACTION_TYPES[0]),
        },
        activity_days: u16::try_from(days).unwrap_or(u16::MAX),
    })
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

pub static COMPANIES: [Company; 18] = [
    Company {
        id: "lvmh",
        name: "LVMH",
        logo: Logo::Mono(asset!("../../assets/logos/lvmh.svg")),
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
            date: "2026-06-18",
            label: "QBR Call",
        },
        activity_days: 88,
    },
    Company {
        id: "disney",
        name: "Disney",
        logo: Logo::Mono(asset!("../../assets/logos/disney.svg")),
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
            date: "2026-06-19",
            label: "Demo",
        },
        activity_days: 87,
    },
    Company {
        id: "paypal",
        name: "Paypal",
        logo: Logo::Asset(asset!("../../assets/logos/paypal.svg")),
        tags: &[Tag::Segment(Segment::Enterprise)],
        owner: "Maria Keller",
        open_deals: 5,
        pipeline_value: 124232,
        win_probability: 22,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-06-22",
            label: "Security",
        },
        activity_days: 84,
    },
    Company {
        id: "united-airlines",
        name: "United Airlines",
        logo: Logo::Mono(asset!("../../assets/logos/united-airlines.svg")),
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
            date: "2026-06-25",
            label: "Legal",
        },
        activity_days: 81,
    },
    Company {
        id: "apple",
        name: "Apple",
        logo: Logo::Mono(asset!("../../assets/logos/apple.svg")),
        tags: &[Tag::Segment(Segment::Enterprise), Tag::Stage(Stage::Pilot)],
        owner: "Alex Santos",
        open_deals: 6,
        pipeline_value: 530111,
        win_probability: 82,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-06-23",
            label: "Exec",
        },
        activity_days: 83,
    },
    Company {
        id: "microsoft",
        name: "Microsoft",
        logo: Logo::Asset(asset!("../../assets/logos/microsoft.svg")),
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
            date: "2026-06-27",
            label: "Pilot",
        },
        activity_days: 79,
    },
    Company {
        id: "airbnb",
        name: "Airbnb",
        logo: Logo::Asset(asset!("../../assets/logos/airbnb.svg")),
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
            date: "2026-06-28",
            label: "Pricing",
        },
        activity_days: 78,
    },
    Company {
        id: "intercom",
        name: "Intercom",
        logo: Logo::Asset(asset!("../../assets/logos/intercom.svg")),
        tags: &[Tag::Segment(Segment::Enterprise)],
        owner: "Lina Wong",
        open_deals: 5,
        pipeline_value: 230112,
        win_probability: 61,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-07-02",
            label: "Product",
        },
        activity_days: 74,
    },
    Company {
        id: "attio",
        name: "Attio",
        logo: Logo::Asset(asset!("../../assets/logos/attio.svg")),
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
            date: "2026-07-18",
            label: "Pricing",
        },
        activity_days: 58,
    },
    Company {
        id: "google",
        name: "Google",
        logo: Logo::Asset(asset!("../../assets/logos/google.svg")),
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
            date: "2026-07-14",
            label: "Renewal",
        },
        activity_days: 62,
    },
    Company {
        id: "netflix",
        name: "Netflix",
        logo: Logo::Asset(asset!("../../assets/logos/netflix.svg")),
        tags: &[Tag::Segment(Segment::MidMarket)],
        owner: "Ricky Brown",
        open_deals: 3,
        pipeline_value: 221221,
        win_probability: 72,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-07-21",
            label: "Pilot",
        },
        activity_days: 55,
    },
    Company {
        id: "spotify",
        name: "Spotify",
        logo: Logo::Asset(asset!("../../assets/logos/spotify.svg")),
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
            date: "2026-07-28",
            label: "Expansion",
        },
        activity_days: 48,
    },
    Company {
        id: "shopify",
        name: "Shopify",
        logo: Logo::Asset(asset!("../../assets/logos/shopify.svg")),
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
            date: "2026-08-05",
            label: "Renewal",
        },
        activity_days: 40,
    },
    Company {
        id: "zoom",
        name: "Zoom",
        logo: Logo::Asset(asset!("../../assets/logos/zoom.svg")),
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
            date: "2026-08-18",
            label: "Partner",
        },
        activity_days: 27,
    },
    Company {
        id: "slack",
        name: "Slack",
        logo: Logo::Asset(asset!("../../assets/logos/slack.svg")),
        tags: &[Tag::Segment(Segment::MidMarket), Tag::Stage(Stage::CoSell)],
        owner: "Ava Brooks",
        open_deals: 4,
        pipeline_value: 333221,
        win_probability: 23,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-08-21",
            label: "Discovery",
        },
        activity_days: 24,
    },
    Company {
        id: "stripe",
        name: "Stripe",
        logo: Logo::Asset(asset!("../../assets/logos/stripe.svg")),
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
            date: "2026-09-06",
            label: "Demo",
        },
        activity_days: 8,
    },
    Company {
        id: "snowflake",
        name: "Snowflake",
        logo: Logo::Asset(asset!("../../assets/logos/snowflake.svg")),
        tags: &[Tag::Segment(Segment::Enterprise)],
        owner: "Grace Miller",
        open_deals: 6,
        pipeline_value: 520000,
        win_probability: 24,
        trend: [4, 4, 10, 5, 2, 7, 11, 7, 11, 7, 11, 7, 7, 14],
        last_interaction: Interaction {
            date: "2026-09-08",
            label: "Pricing",
        },
        activity_days: 6,
    },
    Company {
        id: "hubspot",
        name: "Hubspot",
        logo: Logo::Asset(asset!("../../assets/logos/hubspot.svg")),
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
            date: "2026-09-12",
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
    fn split_tags_keeps_two_within_budget() {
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
    }

    #[test]
    fn filters_by_segment_and_keeps_segments_out_of_stage() {
        let smb = names(Filters {
            segment: Some(Tag::Segment(Segment::Smb)),
            ..Filters::default()
        });
        assert!(smb.contains(&"Google") && smb.len() < 18);
        for segment in Tag::ALL.into_iter().filter(|t| t.is_segment()) {
            let f = Filters {
                segment: Some(segment),
                ..Filters::default()
            };
            assert!(
                filter_companies(&f)
                    .iter()
                    .all(|c| c.tags.contains(&segment))
            );
            assert_eq!(f.active_count(), 1);
        }
        // Each list accepts only its own kind of Tag.
        let f = Filters::parse(None, None, Some("SMB"), None, None, Some("Pilot"));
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
        let f = Filters::parse(Some("name"), Some("nope"), None, Some("30"), None, None);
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
        );
        assert_eq!(f.sort, SortKey::Name);
        assert_eq!(f.owner, Some("Noah Lee"));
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
            let rows = filter_companies(&f);
            assert!(!rows.is_empty(), "{team:?}");
            assert!(rows.iter().all(|c| owner(c.owner).team == team));
            assert_eq!(f.active_count(), 1);
        }
        let all = filter_companies(&Filters::default()).len();
        let split: usize = Team::ALL
            .into_iter()
            .map(|team| {
                filter_companies(&Filters {
                    team: Some(team),
                    ..Filters::default()
                })
                .len()
            })
            .sum();
        assert_eq!(split, all);
        // Team and Owner combine: an Owner outside the Team leaves nothing.
        let none = filter_companies(&Filters {
            team: Some(Team::Sdr),
            owner: Some(OWNERS[0].name),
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
    fn export_keeps_only_ticked_rows_in_table_order() {
        let rows = filter_companies(&Filters::default());
        assert_eq!(keep_selected(rows.clone(), &[]).len(), rows.len());
        let ids = selected_ids("sort=name&id=stripe&id=nope&id=apple&idx=zoom");
        assert_eq!(ids, ["stripe", "nope", "apple"]);
        let kept: Vec<_> = keep_selected(rows, &ids).iter().map(|c| c.id).collect();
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

    // nextest runs each test in its own process, so the cache starts empty.
    #[sqlx::test]
    async fn add_company_validates_lists_first_and_survives_a_restart(pool: sqlx::PgPool) {
        crate::features::db::init(pool).await.unwrap();
        assert_eq!(
            add_company(NewCompany {
                name: "  ".into(),
                ..NewCompany::default()
            })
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
        assert!(add_company(bad_logo).await.unwrap().is_err());

        let acme = add_company(NewCompany {
            name: " Acme  Inc. ".into(),
            segment: "SMB".into(),
            stage: "Nope".into(),
            owner: "Noah Lee".into(),
            pipeline_value: "250000.4".into(),
            open_deals: "-3".into(),
            win_probability: "250".into(),
            interaction_date: "2026-08-15".into(),
            interaction_type: "Demo".into(),
            logo: Some(("image/png".into(), vec![1, 2, 3])),
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!((acme.id, acme.name), ("acme-inc-1", "Acme  Inc."));
        assert_eq!(
            acme.tags,
            [Tag::Segment(Segment::Smb), Tag::Stage(Stage::NewLogo)]
        );
        assert_eq!(acme.owner, "Noah Lee");
        assert_eq!(
            (acme.pipeline_value, acme.open_deals, acme.win_probability),
            (250_000, 0, 100)
        );
        assert_eq!(
            (acme.last_interaction.label, acme.activity_days),
            ("Demo", 30)
        );
        assert!(matches!(
            acme.logo,
            Logo::Uploaded {
                content_type: "image/png",
                ..
            }
        ));
        assert_eq!(companies()[0].id, "acme-inc-1");
        assert_eq!(
            company_by_id("acme-inc-1").map(|c| c.name),
            Some("Acme  Inc.")
        );

        // A future date falls back to today.
        let later = add_company(NewCompany {
            name: "Later".into(),
            interaction_date: "2030-01-01".into(),
            ..NewCompany::default()
        })
        .await
        .unwrap()
        .unwrap();
        assert_eq!(
            (later.last_interaction.date, later.activity_days),
            (TODAY, 0)
        );
        assert_eq!(later.owner, OWNERS[0].name);
        assert!(matches!(later.logo, Logo::None));

        // A restart: memory is emptied, then reloaded from Postgres.
        ADDED.write().unwrap().clear();
        load().await.unwrap();
        let ids: Vec<_> = companies().iter().take(3).map(|c| c.id).collect();
        assert_eq!(ids, ["later-2", "acme-inc-1", COMPANIES[0].id]);
        let acme = company_by_id("acme-inc-1").unwrap();
        assert_eq!(
            (
                acme.pipeline_value,
                acme.win_probability,
                acme.activity_days
            ),
            (250_000, 100, 30)
        );
        assert!(matches!(
            acme.logo,
            Logo::Uploaded {
                content_type: "image/png",
                bytes: [1, 2, 3]
            }
        ));

        // The table holds 64 rows.
        while companies().len() < MAX_COMPANIES {
            add_company(NewCompany {
                name: "Filler".into(),
                ..NewCompany::default()
            })
            .await
            .unwrap()
            .unwrap();
        }
        assert!(
            add_company(NewCompany {
                name: "One more".into(),
                ..NewCompany::default()
            })
            .await
            .unwrap()
            .is_err()
        );
    }

    #[test]
    fn profile_roles_accounts_and_totals() {
        assert_eq!(
            Filters::default().href_with_profile("Noah Lee"),
            "/?profile=Noah%20Lee"
        );
        assert!(profile_by_name("nope").is_none());
        assert_eq!(owner_role("Sarah Nguyen"), "Senior Account Executive");
        assert_eq!(owner_role("James Taylor"), "Account Executive");
        assert_eq!(owner_role("Ana"), "Head of Sales");
        // The Current User's profile covers every Company, largest Pipeline Value first.
        let all = profile_accounts(None);
        assert_eq!(all.len(), COMPANIES.len());
        assert!(
            all.windows(2)
                .all(|w| w[0].pipeline_value >= w[1].pipeline_value)
        );
        let own = profile_accounts(Some("Noah Lee"));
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
    fn detail_numbers() {
        // OWNERS[15], and Pipeline Health and activity on Apple (82%, 6 deals).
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
