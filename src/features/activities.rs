//! Activities: Calls, Emails, Meetings and Notes logged with a Company (see GLOSSARY.md).
//! Each Workspace's Activities are read from Postgres on every request (ADR 0005); the Demo
//! Workspace's are built from the built-in Companies. A Company's Last Interaction and Activity
//! Window count are its newest Activity, which [`companies`] reads with the Company.

use sqlx::PgConnection;

use crate::features::{
    companies::{
        ACTIVITY_WINDOWS, COMPANIES, Company, INTERACTION_TYPES, Owner, companies, day_number,
        encode, iso_date, today,
    },
    db::{WorkspaceId, in_workspace, pool},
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

    fn parse(label: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.label() == label)
    }
}

#[derive(Clone, Debug)]
pub struct Activity {
    pub company: Company,
    pub kind: Kind,
    /// What it was about, as in a Last Interaction: `Demo`, `Pricing`, …
    pub label: &'static str,
    /// Days before the demo's [`TODAY`].
    pub days_ago: u16,
}

impl Activity {
    /// The Company's Owner logged it.
    pub fn owner(&self) -> &str {
        &self.company.owner
    }

    /// `YYYY-MM-DD`.
    pub fn date(&self) -> String {
        iso_date(today() - i64::from(self.days_ago))
    }
}

/// The Demo Workspace's Activities, newest first.
fn build(companies: &[Company]) -> Vec<Activity> {
    let mut out = Vec::new();
    for (ci, c) in companies.iter().enumerate() {
        // The newest is the Company's Last Interaction; 2 to 5 older ones follow it.
        out.push(Activity {
            company: c.clone(),
            kind: Kind::ALL[ci % Kind::ALL.len()],
            label: c.last_interaction.label,
            days_ago: c.activity_days,
        });
        for k in 1..=(2 + ci % 4) {
            out.push(Activity {
                company: c.clone(),
                kind: Kind::ALL[(ci + k) % Kind::ALL.len()],
                label: INTERACTION_TYPES[(ci * 5 + k) % INTERACTION_TYPES.len()],
                days_ago: c.activity_days + (k as u16) * (4 + (ci % 5) as u16 * 3),
            });
        }
    }
    out.sort_by_key(|a| a.days_ago);
    out
}

/// Seeds the Demo Workspace's built-in Companies with their Activities, unless a Company has some
/// already. Runs inside [`crate::features::companies::seed_demo`]'s transaction.
pub async fn seed_demo(tx: &mut PgConnection) -> sqlx::Result<()> {
    let activities = build(&COMPANIES[..]);
    let column = |f: fn(&Activity) -> String| activities.iter().map(f).collect::<Vec<_>>();
    // In reverse feed order: on one date the feed shows the last inserted first.
    sqlx::query(
        "insert into activities (workspace_id, company_id, kind, label, date)
         select w.id, a.company_id, a.kind, a.label, a.date::date
         from workspaces w,
              unnest($1::text[], $2::text[], $3::text[], $4::text[])
                  with ordinality as a(company_id, kind, label, date, n)
         where w.demo and not exists (
             select 1 from activities x where x.workspace_id = w.id and x.company_id = a.company_id
         )
         order by a.n desc",
    )
    .bind(column(|a| a.company.id.clone()))
    .bind(column(|a| a.kind.label().to_owned()))
    .bind(column(|a| a.label.to_owned()))
    .bind(column(Activity::date))
    .execute(tx)
    .await?;
    Ok(())
}

/// The Log Activity form's fields, as sent.
#[derive(serde::Deserialize)]
pub struct ActivityInput {
    pub company: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub label: String,
    pub date: String,
}

/// Logs an Activity with a Company of the Workspace, through `db` (the pool, or a transaction).
/// `false` means the Workspace has no such Company.
pub async fn log_activity<'c>(
    db: impl sqlx::PgExecutor<'c>,
    workspace: WorkspaceId,
    input: ActivityInput,
) -> sqlx::Result<Result<bool, &'static str>> {
    let Some(kind) = Kind::parse(&input.kind) else {
        return Ok(Err("Choose a Call, Email, Meeting or Note."));
    };
    if !INTERACTION_TYPES.contains(&input.label.as_str()) {
        return Ok(Err("Choose what it was about."));
    }
    // Round-tripped, so a day the month doesn't have is refused here and not by Postgres. Days
    // since it are a u16, which also refuses a date after today.
    let day = day_number(&input.date).filter(|d| iso_date(*d) == input.date);
    if !day.is_some_and(|d| u16::try_from(today() - d).is_ok()) {
        return Ok(Err("Enter a date up to today."));
    }
    let logged: Option<(i64,)> = in_workspace(
        "insert into activities (workspace_id, company_id, kind, label, date)
         select workspace_id, id, $3, $4, $5::date
         from companies where workspace_id = $1 and id = $2
         returning id",
        workspace,
    )
    .bind(input.company)
    .bind(kind.label())
    .bind(input.label)
    .bind(input.date)
    .fetch_optional(db)
    .await?;
    Ok(Ok(logged.is_some()))
}

/// A Workspace's Activities, newest first; on one date, the last logged comes first.
pub async fn activities(workspace: WorkspaceId) -> sqlx::Result<Vec<Activity>> {
    let companies = companies(workspace).await?;
    let rows: Vec<(String, String, String, String)> = in_workspace(
        "select company_id, kind, label, date::text from activities
         where workspace_id = $1 order by date desc, id desc",
        workspace,
    )
    .fetch_all(pool())
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(company, kind, label, date)| {
            Some(Activity {
                company: companies.iter().find(|c| c.id == company)?.clone(),
                kind: Kind::parse(&kind)?,
                label: INTERACTION_TYPES.into_iter().find(|t| *t == label)?,
                days_ago: u16::try_from(today() - day_number(&date)?).unwrap_or(0),
            })
        })
        .collect())
}

/// A Company's Last Interaction (date, label) and days since it, as [`companies`] read it: its
/// newest Activity, or what the New Company form stored for a Company with no Activities.
pub fn last_interaction(c: &Company) -> (String, &'static str, u16) {
    (
        c.last_interaction.date.clone(),
        c.last_interaction.label,
        c.activity_days,
    )
}

/// The feed's filters: page state in the query string (ADR 0001).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct FeedFilters {
    /// One of the Workspace's Owners; `None` is all Owners.
    pub owner: Option<String>,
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
    /// Reads the query values; anything unknown, such as an Owner not in `owners`, falls back to
    /// its default.
    pub fn parse(
        owner: Option<&str>,
        kind: Option<&str>,
        window: Option<&str>,
        owners: &[Owner],
    ) -> Self {
        FeedFilters {
            owner: owners
                .iter()
                .find(|o| Some(o.name.as_str()) == owner)
                .map(|o| o.name.clone()),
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
        if let Some(owner) = &self.owner {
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
pub async fn filter_activities(
    workspace: WorkspaceId,
    f: &FeedFilters,
) -> sqlx::Result<Vec<Activity>> {
    let mut rows = activities(workspace).await?;
    rows.retain(|a| f.owner.as_ref().is_none_or(|o| a.owner() == o));
    rows.retain(|a| f.kind.is_none_or(|k| a.kind == k));
    rows.retain(|a| a.days_ago <= f.window);
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{
        companies::{Filters, NewCompany, OWNERS, add_company, filter_companies, owners},
        db::demo_workspace,
        users,
    };

    /// The Demo Workspace's Activities as the seed builds them.
    fn demo() -> Vec<Activity> {
        build(&COMPANIES[..])
    }

    #[sqlx::test]
    async fn the_demo_feed_filters_narrow_and_round_trip(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        // Seeding again changes nothing.
        crate::features::companies::seed_demo().await.unwrap();
        let ws = demo_workspace().await.unwrap();
        let key = |a: &Activity| (a.company.id.clone(), a.kind, a.label, a.days_ago);
        let all = filter_activities(ws, &FeedFilters::default())
            .await
            .unwrap();
        let want: Vec<_> = demo()
            .iter()
            .filter(|a| a.days_ago <= 90)
            .map(key)
            .collect();
        assert_eq!(all.iter().map(key).collect::<Vec<_>>(), want);
        assert_eq!(activities(ws).await.unwrap().len(), demo().len());

        for kind in Kind::ALL {
            let f = FeedFilters {
                kind: Some(kind),
                ..FeedFilters::default()
            };
            let rows = filter_activities(ws, &f).await.unwrap();
            assert!(
                !rows.is_empty() && rows.iter().all(|a| a.kind == kind),
                "{kind:?}"
            );
        }
        let owners = owners(ws).await.unwrap();
        let parse = |o, k, w| FeedFilters::parse(o, k, w, &owners);
        let noah = filter_activities(ws, &parse(Some("Noah Lee"), None, None))
            .await
            .unwrap();
        assert!(!noah.is_empty() && noah.iter().all(|a| a.owner() == "Noah Lee"));
        let week = filter_activities(ws, &parse(None, None, Some("7")))
            .await
            .unwrap();
        assert!(!week.is_empty() && week.len() < all.len());
        assert!(week.iter().all(|a| a.days_ago <= 7));
        let f = parse(Some("Noah Lee"), Some("Email"), Some("30"));
        assert_eq!(
            f.href(),
            "/activities?owner=Noah%20Lee&type=Email&window=30"
        );
        assert_eq!(
            parse(Some("Nobody"), Some("Fax"), Some("45")),
            FeedFilters::default()
        );
        assert_eq!(FeedFilters::default().href(), "/activities");

        // Each seeded Company's Last Interaction is its newest stored Activity.
        for c in companies(ws).await.unwrap() {
            let b = COMPANIES.iter().find(|b| b.id == c.id).unwrap();
            assert_eq!(last_interaction(&c), last_interaction(b), "{}", c.id);
        }
    }

    #[sqlx::test]
    async fn another_workspaces_activities_never_appear_or_change_a_last_interaction(
        db: sqlx::PgPool,
    ) {
        crate::features::db::init(db).await.unwrap();
        let mut spaces = Vec::new();
        for (name, email) in [("Ana", "ana@example.com"), ("Ben", "ben@example.com")] {
            let user = users::sign_up(name, email, "correct horse")
                .await
                .unwrap()
                .unwrap();
            let ws = WorkspaceId(
                sqlx::query_scalar("select workspace_id from memberships where user_id = $1")
                    .bind(user)
                    .fetch_one(pool())
                    .await
                    .unwrap(),
            );
            let acme = add_company(
                ws,
                NewCompany {
                    name: "Acme".into(),
                    interaction_date: "2026-08-15".into(),
                    interaction_type: "Demo".into(),
                    ..NewCompany::default()
                },
            )
            .await
            .unwrap()
            .unwrap();
            spaces.push((ws, acme.id));
        }
        let [(ana, ana_acme), (ben, ben_acme)] = &spaces[..] else {
            unreachable!()
        };
        // Same id in both Workspaces, so only the Workspace tells them apart.
        assert_eq!(ana_acme, ben_acme);

        // No Activities: the Last Interaction entered in New Company stays.
        let acme = companies(*ana).await.unwrap().remove(0);
        assert_eq!(
            last_interaction(&acme),
            ("2026-08-15".to_owned(), "Demo", 30)
        );

        sqlx::query(
            "insert into activities (workspace_id, company_id, kind, label, date)
             values ($1, $2, 'Call', 'Pricing', date '2026-09-10')",
        )
        .bind(ben.0)
        .bind(ben_acme)
        .execute(pool())
        .await
        .unwrap();

        let bens = activities(*ben).await.unwrap();
        assert_eq!(
            bens.iter()
                .map(|a| (a.label, a.days_ago))
                .collect::<Vec<_>>(),
            [("Pricing", 4)]
        );
        let acme = companies(*ben).await.unwrap().remove(0);
        assert_eq!(
            last_interaction(&acme),
            ("2026-09-10".to_owned(), "Pricing", 4)
        );

        assert!(activities(*ana).await.unwrap().is_empty());
        let acme = companies(*ana).await.unwrap().remove(0);
        assert_eq!(
            last_interaction(&acme),
            ("2026-08-15".to_owned(), "Demo", 30)
        );
        let demo = demo_workspace().await.unwrap();
        assert!(
            activities(demo)
                .await
                .unwrap()
                .iter()
                .all(|a| a.label != "Pricing" || a.company.id != *ben_acme)
        );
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
        let all = demo();
        for c in COMPANIES.iter() {
            let mine: Vec<_> = all.iter().filter(|a| a.company.id == c.id).collect();
            assert!((3..=6).contains(&mine.len()), "{}: {}", c.id, mine.len());
            let a = mine[0];
            assert!(mine.iter().all(|m| m.days_ago >= a.days_ago));
            assert_eq!(a.days_ago, c.activity_days, "{}", c.id);
            assert_eq!(a.date(), c.last_interaction.date, "{}", c.id);
            assert_eq!(a.label, c.last_interaction.label, "{}", c.id);
        }
    }

    #[test]
    fn activity_windows_keep_the_same_rows() {
        // Each window shows exactly the Companies whose newest Activity falls inside it.
        let all = demo();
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
                .filter(|c| all.iter().find(|a| a.company.id == c.id).unwrap().days_ago <= window)
                .map(|c| c.id.as_str())
                .collect();
            ids.sort_unstable();
            want.sort_unstable();
            assert_eq!(ids, want, "{window}");
        }
    }
}
