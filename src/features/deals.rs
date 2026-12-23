//! Deals and their Phases (see GLOSSARY.md). Each Workspace's Deals are read from Postgres on
//! every request (ADR 0005); the Demo Workspace's are built from each built-in Company's figures,
//! so its open Deals add up to the Open Deals and Pipeline Value it had before Deals were stored.

use sqlx::PgConnection;

use crate::features::{
    companies::{
        COMPANIES, Company, Owner, Segment, TODAY, Tag, companies, day_number, encode, iso_date,
        owners, today,
    },
    db::{WorkspaceId, in_workspace, pool},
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

    fn parse(label: &str) -> Option<Phase> {
        Phase::ALL.into_iter().find(|p| p.label() == label)
    }
}

#[derive(Clone, Debug)]
pub struct Deal {
    pub id: i64,
    pub company: Company,
    pub name: String,
    pub value: u64,
    /// The close date as days since 1970-01-01.
    pub close_day: i64,
    pub phase: Phase,
    pub owner: String,
    /// The Win Probability while the Deal is open.
    pub estimate: u8,
}

impl Deal {
    /// Percent, 0 to 100: the estimate for an open Deal, 100 if Won, 0 if Lost.
    pub fn win_probability(&self) -> u8 {
        match self.phase {
            Phase::Won => 100,
            Phase::Lost => 0,
            _ => self.estimate,
        }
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

/// `total` in `n` equal shares, the first taking the remainder, so they sum to `total`.
fn shares(total: u64, n: u64) -> impl Iterator<Item = u64> {
    let share = total.checked_div(n).unwrap_or(0);
    (0..n).map(move |i| {
        if i == 0 {
            total - share * (n - 1)
        } else {
            share
        }
    })
}

/// The Demo Workspace's Deals, built from the built-in Companies' figures.
fn build(companies: &[Company]) -> Vec<Deal> {
    let mut out = Vec::new();
    for (ci, c) in companies.iter().enumerate() {
        let n = u64::from(c.open_deals);
        for (i, value) in shares(c.pipeline_value, n).enumerate() {
            out.push(Deal {
                id: 0,
                owner: c.owner.clone(),
                estimate: c.win_probability,
                company: c.clone(),
                name: NAMES[i % NAMES.len()].to_owned(),
                value,
                close_day: today() + ((ci * 17 + i * 41) % 170) as i64 + 7,
                phase: OPEN[(ci + i) % OPEN.len()],
            });
        }
        let won = ci % 2 == 0;
        out.push(Deal {
            id: 0,
            owner: c.owner.clone(),
            estimate: c.win_probability,
            company: c.clone(),
            name: "First contract".to_owned(),
            value: c.pipeline_value.checked_div(n).unwrap_or(0).max(25_000),
            close_day: today() - (5 + ((ci * 13) % 80) as i64),
            phase: if won { Phase::Won } else { Phase::Lost },
        });
    }
    out
}

/// Seeds the Demo Workspace's built-in Companies with their Deals, unless a Company has some
/// already. Runs inside [`crate::features::companies::seed_demo`]'s transaction.
pub async fn seed_demo(tx: &mut PgConnection) -> sqlx::Result<()> {
    let deals = build(&COMPANIES[..]);
    let column = |f: fn(&Deal) -> String| deals.iter().map(f).collect::<Vec<_>>();
    let values: Vec<_> = deals
        .iter()
        .map(|d| i64::try_from(d.value).unwrap_or(i64::MAX))
        .collect();
    // Older the further down the list, so newest-first keeps the built order.
    sqlx::query(
        "insert into deals (workspace_id, company_id, name, value, phase, close_date, created_at)
         select w.id, d.company_id, d.name, d.value, d.phase, d.close_date::date,
                timestamptz '2000-01-01' - make_interval(secs => d.n)
         from workspaces w,
              unnest($1::text[], $2::text[], $3::bigint[], $4::text[], $5::text[])
                  with ordinality as d(company_id, name, value, phase, close_date, n)
         where w.demo and not exists (
             select 1 from deals x where x.workspace_id = w.id and x.company_id = d.company_id
         )",
    )
    .bind(column(|d| d.company.id.clone()))
    .bind(column(|d| d.name.clone()))
    .bind(values)
    .bind(column(|d| d.phase.label().to_owned()))
    .bind(column(|d| iso_date(d.close_day)))
    .execute(tx)
    .await?;
    Ok(())
}

/// Adds a new Company's Open Deals: `n` Discovery Deals sharing `pipeline_value`, closing a week
/// after [`TODAY`]. Runs inside [`crate::features::companies::add_company`]'s transaction.
pub async fn add_open_deals(
    tx: &mut PgConnection,
    workspace: WorkspaceId,
    company_id: &str,
    n: u32,
    pipeline_value: u64,
) -> sqlx::Result<()> {
    for (i, value) in shares(pipeline_value, u64::from(n)).enumerate() {
        sqlx::query(
            "insert into deals (workspace_id, company_id, name, value, phase, close_date)
             values ($1, $2, $3, $4, $5, $6::date)",
        )
        .bind(workspace.0)
        .bind(company_id)
        .bind(NAMES[i % NAMES.len()])
        .bind(i64::try_from(value).unwrap_or(i64::MAX))
        .bind(Phase::Discovery.label())
        .bind(iso_date(today() + 7))
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}

/// The New Deal dialog's fields, as sent.
#[derive(Default, serde::Deserialize)]
pub struct NewDeal {
    pub company: String,
    pub name: String,
    pub value: String,
    pub win: String,
    pub date: String,
    pub phase: String,
    pub owner: String,
}

/// Adds a Deal to a Company of the Workspace. `false` means the Workspace has no such Company.
pub async fn add_deal(
    workspace: WorkspaceId,
    input: NewDeal,
) -> sqlx::Result<Result<bool, &'static str>> {
    let name = input.name.trim();
    if !(1..=120).contains(&name.chars().count()) {
        return Ok(Err("Enter a Deal name of up to 120 characters."));
    }
    // The cap keeps a column's total well inside u64.
    let Some(value) = input
        .value
        .parse::<f64>()
        .ok()
        .filter(|v| (0.0..=1e12).contains(v))
    else {
        return Ok(Err("Enter a value of 0 or more."));
    };
    let Some(win) = input.win.parse::<u8>().ok().filter(|w| *w <= 100) else {
        return Ok(Err("Enter a Win Probability from 0 to 100."));
    };
    // Round-tripped, so a day the month doesn't have is refused here and not by Postgres.
    // Only the Forecast's quarters, so no Deal is left out of it.
    let day = day_number(&input.date).filter(|d| iso_date(*d) == input.date);
    if !day.is_some_and(|d| Quarter::choices().iter().any(|q| q.contains(d))) {
        return Ok(Err("Enter a close date the Forecast covers."));
    }
    let Some(phase) = Phase::parse(&input.phase) else {
        return Ok(Err("Choose a Phase."));
    };
    if !owners(workspace)
        .await?
        .iter()
        .any(|o| o.name == input.owner)
    {
        return Ok(Err("Choose an Owner."));
    }
    let added: Option<(i64,)> = in_workspace(
        "insert into deals (workspace_id, company_id, name, value, phase, close_date,
             owner, win_probability)
         select workspace_id, id, $3, $4, $5, $6::date, $7, $8
         from companies where workspace_id = $1 and id = $2
         returning id",
        workspace,
    )
    .bind(input.company)
    .bind(name)
    .bind(value.round() as i64)
    .bind(phase.label())
    .bind(input.date)
    .bind(input.owner)
    .bind(i16::from(win))
    .fetch_optional(pool())
    .await?;
    Ok(Ok(added.is_some()))
}

/// Moves a Deal to another Phase. `false` means the Workspace has no such Deal.
pub async fn move_deal(workspace: WorkspaceId, id: i64, phase: &str) -> sqlx::Result<bool> {
    let Some(phase) = Phase::parse(phase) else {
        return Ok(false);
    };
    let moved: Option<(i64,)> = in_workspace(
        "update deals set phase = $3 where workspace_id = $1 and id = $2 returning id",
        workspace,
    )
    .bind(id)
    .bind(phase.label())
    .fetch_optional(pool())
    .await?;
    Ok(moved.is_some())
}

/// A Workspace's Deals, newest first; the seeded ones in built order.
pub async fn deals(workspace: WorkspaceId) -> sqlx::Result<Vec<Deal>> {
    deals_with(workspace, &companies(workspace).await?).await
}

/// [`deals`] for a caller that already holds the Workspace's Companies.
pub async fn deals_with(workspace: WorkspaceId, companies: &[Company]) -> sqlx::Result<Vec<Deal>> {
    #[expect(clippy::type_complexity, reason = "one row, read once, right here")]
    let rows: Vec<(
        i64,
        String,
        String,
        i64,
        String,
        i64,
        Option<String>,
        Option<i16>,
    )> = in_workspace(
        "select id, company_id, name, value, phase, (close_date - date '1970-01-01')::bigint,
                owner, win_probability
         from deals where workspace_id = $1 order by created_at desc, id",
        workspace,
    )
    .fetch_all(pool())
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(
            |(id, company, name, value, phase, close_day, owner, estimate)| {
                let company = companies.iter().find(|c| c.id == company)?.clone();
                Some(Deal {
                    id,
                    owner: owner.unwrap_or_else(|| company.owner.clone()),
                    estimate: estimate
                        .and_then(|p| u8::try_from(p).ok())
                        .unwrap_or(company.win_probability),
                    company,
                    name,
                    value: u64::try_from(value).unwrap_or(0),
                    close_day,
                    phase: Phase::parse(&phase)?,
                })
            },
        )
        .collect())
}

/// The Deals the board shows: `None` is every Owner or Segment.
pub async fn filter_deals(
    workspace: WorkspaceId,
    owner: Option<&str>,
    segment: Option<Segment>,
) -> sqlx::Result<Vec<Deal>> {
    let mut rows = deals(workspace).await?;
    rows.retain(|d| owner.is_none_or(|o| d.owner == o));
    rows.retain(|d| segment.is_none_or(|s| d.company.tags.contains(&Tag::Segment(s))));
    Ok(rows)
}

/// The Owner and Segment filters of the Deals Board and Contacts: page state in the query
/// string (ADR 0001).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BoardFilters {
    /// One of the Workspace's Owners; `None` is all Owners.
    pub owner: Option<String>,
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
    /// Reads the query values; anything unknown, such as an Owner not in `owners`, falls back to
    /// its default.
    pub fn parse(owner: Option<&str>, segment: Option<&str>, owners: &[Owner]) -> Self {
        BoardFilters {
            owner: owners
                .iter()
                .find(|o| Some(o.name.as_str()) == owner)
                .map(|o| o.name.clone()),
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
        if let Some(owner) = &self.owner {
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

    /// The first and last close dates the Forecast covers.
    pub fn date_range() -> (String, String) {
        let [first, .., last] = Quarter::choices();
        (
            iso_date(first.start()),
            iso_date(last.offset(1).start() - 1),
        )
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
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ForecastRow {
    pub owner: String,
    /// Summed value of open Deals.
    pub open: u64,
    /// Open value times Win Probability, in whole dollars.
    pub weighted: u64,
    /// Summed value of Won Deals.
    pub won: u64,
}

/// One row per Owner with an open or Won Deal closing in `quarter` (in `owners` order), and the
/// total, over the Workspace's Deals.
pub async fn forecast(
    workspace: WorkspaceId,
    owners: &[Owner],
    quarter: Quarter,
) -> sqlx::Result<(Vec<ForecastRow>, ForecastRow)> {
    Ok(forecast_of(&deals(workspace).await?, owners, quarter))
}

/// [`forecast`] over Deals the caller already holds.
pub fn forecast_of(
    deals: &[Deal],
    owners: &[Owner],
    quarter: Quarter,
) -> (Vec<ForecastRow>, ForecastRow) {
    let rows: Vec<ForecastRow> = owners
        .iter()
        .filter_map(|o| {
            let mine: Vec<_> = deals
                .iter()
                .filter(|d| d.owner == o.name && quarter.contains(d.close_day))
                .collect();
            let open = mine.iter().filter(|d| d.phase.is_open());
            let row = ForecastRow {
                owner: o.name.clone(),
                open: open.clone().map(|d| d.value).sum(),
                weighted: open
                    .map(|d| d.value * u64::from(d.win_probability()))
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
            owner: String::new(),
            open: t.open + r.open,
            weighted: t.weighted + r.weighted,
            won: t.won + r.won,
        });
    (rows, total)
}

/// The Deals Board badge: the Workspace's open Deals.
pub async fn open_deal_count(workspace: WorkspaceId) -> sqlx::Result<usize> {
    let (n,): (i64,) = in_workspace(
        "select count(*) from deals
         where workspace_id = $1 and phase in ('Discovery', 'Evaluation', 'Procurement')",
        workspace,
    )
    .fetch_one(pool())
    .await?;
    Ok(usize::try_from(n).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{
        companies::{OWNERS, owners},
        db::demo_workspace,
    };

    /// The Demo Workspace's Deals as the seed builds them.
    fn demo() -> &'static [Deal] {
        static DEMO: std::sync::LazyLock<Vec<Deal>> =
            std::sync::LazyLock::new(|| build(&COMPANIES[..]));
        &DEMO
    }

    #[test]
    fn open_deals_add_up_to_each_companys_figures() {
        for c in COMPANIES.iter() {
            let open: Vec<_> = demo()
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
            let closed = demo()
                .iter()
                .filter(|d| d.company.id == c.id && !d.phase.is_open())
                .count();
            assert_eq!(closed, 1, "{}", c.id);
        }
        for phase in Phase::ALL {
            assert!(demo().iter().any(|d| d.phase == phase), "{phase:?}");
        }
    }

    #[test]
    fn a_companys_deal_names_dont_repeat() {
        for c in COMPANIES.iter() {
            let mut names: Vec<_> = demo()
                .iter()
                .filter(|d| d.company.id == c.id && d.phase.is_open())
                .map(|d| d.name.as_str())
                .collect();
            let n = names.len();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), n, "{}", c.id);
        }
    }

    #[sqlx::test]
    async fn the_demo_workspace_shows_todays_board_badge_and_forecast(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        // Seeding again changes nothing.
        crate::features::companies::seed_demo().await.unwrap();
        let ws = demo_workspace().await.unwrap();
        let stored = deals(ws).await.unwrap();
        let key = |d: &Deal| {
            (
                d.company.id.clone(),
                d.name.clone(),
                d.value,
                d.close_day,
                d.phase,
            )
        };
        assert_eq!(
            stored.iter().map(key).collect::<Vec<_>>(),
            demo().iter().map(key).collect::<Vec<_>>()
        );
        // The board's columns: (count, total) per Phase, as before Deals were stored.
        let columns: Vec<_> = Phase::ALL
            .into_iter()
            .map(|p| {
                let v: Vec<_> = stored.iter().filter(|d| d.phase == p).collect();
                (v.len(), v.iter().map(|d| d.value).sum::<u64>())
            })
            .collect();
        assert_eq!(
            columns,
            [
                (31, 1_823_947),
                (28, 1_509_781),
                (31, 1_804_866),
                (9, 692_916),
                (9, 622_383)
            ]
        );
        assert_eq!(open_deal_count(ws).await.unwrap(), 90);
        // Forecast totals (open, weighted, won) for each offered quarter.
        let owners = owners(ws).await.unwrap();
        let mut totals = Vec::new();
        for q in Quarter::choices() {
            let (_, t) = forecast(ws, &owners, q).await.unwrap();
            totals.push((t.open, t.weighted, t.won));
        }
        assert_eq!(
            totals,
            [
                (0, 0, 65_743),
                (380_092, 188_706, 627_173),
                (2_477_813, 1_359_441, 0),
                (2_280_689, 1_133_001, 0)
            ]
        );

        let noah = filter_deals(ws, Some("Noah Lee"), None).await.unwrap();
        assert!(!noah.is_empty() && noah.iter().all(|d| d.owner == "Noah Lee"));
        let smb = filter_deals(ws, None, Some(Segment::Smb)).await.unwrap();
        assert!(!smb.is_empty());
        assert!(
            smb.iter()
                .all(|d| d.company.tags.contains(&Tag::Segment(Segment::Smb)))
        );
        assert!(
            filter_deals(ws, Some("Nobody"), None)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn shares_sum_to_the_total_and_the_first_takes_the_remainder() {
        assert_eq!(
            shares(90_001, 3).collect::<Vec<_>>(),
            [30_001, 30_000, 30_000]
        );
        assert_eq!(shares(2, 3).collect::<Vec<_>>(), [2, 0, 0]);
        assert_eq!(shares(5, 0).count(), 0);
    }

    #[test]
    fn board_filters_round_trip_and_ignore_junk() {
        assert_eq!(BoardFilters::default().href(), "/deals");
        let f = BoardFilters::parse(Some("Noah Lee"), Some("Mid-Market"), &OWNERS[..]);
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
            BoardFilters::parse(Some("Nobody"), Some("Pilot"), &OWNERS[..]),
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
        for d in demo() {
            let n = Quarter::choices()
                .into_iter()
                .filter(|q| q.contains(d.close_day))
                .count();
            assert_eq!(n, 1, "{} {}", d.company.id, d.name);
        }
    }

    #[test]
    fn forecast_sums_open_weighted_and_won_per_owner() {
        let forecast = |q| forecast_of(demo(), &OWNERS[..], q);
        for quarter in Quarter::choices() {
            let (rows, total) = forecast(quarter);
            for r in &rows {
                let mine: Vec<_> = demo()
                    .iter()
                    .filter(|d| d.owner == r.owner && quarter.contains(d.close_day))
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
        let (rows, _) = forecast_of(demo(), &OWNERS[..], Quarter::current());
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
