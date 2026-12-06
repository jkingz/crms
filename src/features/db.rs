//! The Postgres pool (ADR 0002), and the Workspace every query on Workspace rows goes through.

use std::sync::OnceLock;

use sqlx::{
    PgPool, Postgres,
    postgres::{PgArguments, PgRow},
    query::QueryAs,
};

use crate::features::{companies, notifications};

static POOL: OnceLock<PgPool> = OnceLock::new();

#[expect(
    clippy::expect_used,
    reason = "main runs db::init before serving; a missing pool is a startup bug"
)]
pub fn pool() -> &'static PgPool {
    POOL.get().expect("db::init ran at startup")
}

/// Migrates, seeds the Demo Workspace, then loads stored data. Call once, before serving.
#[expect(
    clippy::expect_used,
    reason = "a second init is a startup bug, not a runtime error"
)]
pub async fn init(pool: PgPool) -> sqlx::Result<()> {
    sqlx::migrate!().run(&pool).await?;
    POOL.set(pool).expect("db::init runs once");
    companies::seed_demo().await?;
    super::users::delete_ended_sessions().await?;
    notifications::load().await
}

/// A Workspace's id. Pages get it from the Current User's session, never from the request.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceId(pub i64);

/// Every query on Workspace rows goes through here (ADR 0005): it binds the Workspace as `$1`,
/// and the SQL must filter on `workspace_id = $1`. Bind the other parameters after it.
pub fn in_workspace<O>(
    sql: &'static str,
    workspace: WorkspaceId,
) -> QueryAs<'static, Postgres, O, PgArguments>
where
    O: for<'r> sqlx::FromRow<'r, PgRow>,
{
    debug_assert!(
        sql.contains("workspace_id = $1"),
        "a Workspace query filters on workspace_id = $1: {sql}"
    );
    sqlx::query_as(sql).bind(workspace.0)
}

/// The Demo Workspace, whose Companies the landing page previews.
pub async fn demo_workspace() -> sqlx::Result<WorkspaceId> {
    sqlx::query_scalar("select id from workspaces where demo")
        .fetch_one(pool())
        .await
        .map(WorkspaceId)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::users;

    async fn add_company(id: &str, workspace: i64) {
        sqlx::query(
            "insert into companies (id, name, tags, owner, win_probability, interaction_date,
                interaction_type, workspace_id)
             values ($1, $1, '{SMB}', 'Ana', 0, current_date, 'Call', $2)",
        )
        .bind(id)
        .bind(workspace)
        .execute(pool())
        .await
        .unwrap();
    }

    #[sqlx::test]
    async fn in_workspace_reads_only_that_workspaces_rows(db: PgPool) {
        init(db).await.unwrap();
        let ana = users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ben = users::sign_up("Ben", "ben@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let workspace = |user: i64| async move {
            WorkspaceId(
                sqlx::query_scalar("select workspace_id from memberships where user_id = $1")
                    .bind(user)
                    .fetch_one(pool())
                    .await
                    .unwrap(),
            )
        };
        let (a, b) = (workspace(ana).await, workspace(ben).await);
        assert_ne!(a, b);
        add_company("acme", a.0).await;
        add_company("globex", b.0).await;

        let sql = "select id from companies where workspace_id = $1 order by id";
        let rows: Vec<(String,)> = in_workspace(sql, a).fetch_all(pool()).await.unwrap();
        assert_eq!(rows, [("acme".to_owned(),)]);
        let rows: Vec<(String,)> = in_workspace(sql, b).fetch_all(pool()).await.unwrap();
        assert_eq!(rows, [("globex".to_owned(),)]);
    }

    #[sqlx::test(migrations = false)]
    async fn existing_users_get_workspaces_and_added_companies_go_to_the_earliest(db: PgPool) {
        let run = |sql: &'static str| sqlx::raw_sql(sql).execute(&db);
        run(include_str!(
            "../../migrations/0001_companies_and_read_notifications.sql"
        ))
        .await
        .unwrap();
        run(include_str!("../../migrations/0002_users_and_sessions.sql"))
            .await
            .unwrap();
        run(include_str!("../../migrations/0003_session_start.sql"))
            .await
            .unwrap();
        run(
            "insert into users (name, email, password_hash, created_at) values
                ('Demo User', 'demo@crms.invalid', '!', now() - interval '3 days'),
                ('Ben', 'ben@example.com', 'x', now() - interval '1 day'),
                ('Ana', 'ana@example.com', 'x', now() - interval '2 days');
             insert into sessions (token_hash, user_id, expires_at)
                select sha256(email::bytea), id, now() + interval '1 day' from users;
             insert into companies (id, name, segment, stage, owner, open_deals, pipeline_value,
                win_probability, interaction_date, interaction_type)
             values ('acme', 'Acme', 'SMB', 'Lead', 'Ana', 0, 0, 0, current_date, 'Call');",
        )
        .await
        .unwrap();
        run(include_str!("../../migrations/0004_workspaces.sql"))
            .await
            .unwrap();

        let members: Vec<(String, String, String)> = sqlx::query_as(
            "select u.name, w.name, m.role from memberships m
             join users u on u.id = m.user_id join workspaces w on w.id = m.workspace_id
             order by u.name",
        )
        .fetch_all(&db)
        .await
        .unwrap();
        let members: Vec<_> = members
            .iter()
            .map(|(u, w, r)| (u.as_str(), w.as_str(), r.as_str()))
            .collect();
        assert_eq!(
            members,
            [
                ("Ana", "Ana's Workspace", "admin"),
                ("Ben", "Ben's Workspace", "admin"),
                ("Demo User", "Demo Workspace", "member"),
            ]
        );
        // Ana is the earliest User who isn't the Demo User.
        let owner: String = sqlx::query_scalar(
            "select w.name from companies c join workspaces w on w.id = c.workspace_id",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(owner, "Ana's Workspace");
        // Every session now looks at its User's Workspace.
        let unmatched: i64 = sqlx::query_scalar(
            "select count(*) from sessions s
             left join memberships m on m.workspace_id = s.workspace_id and m.user_id = s.user_id
             where m.user_id is null",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert_eq!(unmatched, 0);
    }

    #[sqlx::test(migrations = false)]
    async fn added_companies_get_deals_that_add_up_to_their_figures(db: PgPool) {
        for sql in [
            include_str!("../../migrations/0001_companies_and_read_notifications.sql"),
            include_str!("../../migrations/0002_users_and_sessions.sql"),
            include_str!("../../migrations/0003_session_start.sql"),
            include_str!("../../migrations/0004_workspaces.sql"),
            include_str!("../../migrations/0005_companies_per_workspace.sql"),
            "insert into workspaces (name) values ('Ana''s Workspace');
             insert into companies (workspace_id, id, name, tags, owner, open_deals,
                pipeline_value, win_probability, interaction_date, interaction_type)
             select id, 'acme-1', 'Acme', '{SMB}', 'Ana', 3, 100, 50, current_date, 'Call'
             from workspaces where not demo;
             insert into companies (workspace_id, id, name, tags, owner, open_deals,
                pipeline_value, win_probability, interaction_date, interaction_type)
             select id, 'zeta-2', 'Zeta', '{SMB}', 'Ana', 0, 500, 50, current_date, 'Call'
             from workspaces where not demo;",
            include_str!("../../migrations/0006_deals_per_workspace.sql"),
        ] {
            sqlx::raw_sql(sql).execute(&db).await.unwrap();
        }
        let deals: Vec<(String, i64, String)> =
            sqlx::query_as("select name, value, phase from deals order by id")
                .fetch_all(&db)
                .await
                .unwrap();
        let deals: Vec<_> = deals
            .iter()
            .map(|(n, v, p)| (n.as_str(), *v, p.as_str()))
            .collect();
        assert_eq!(
            deals,
            [
                ("Platform rollout", 34, "Discovery"),
                ("Seat expansion", 33, "Discovery"),
                ("Security add-on", 33, "Discovery"),
                // Zeta had a Pipeline Value but no Open Deals: one Deal keeps the value.
                ("Platform rollout", 500, "Discovery"),
            ]
        );
    }

    #[sqlx::test(migrations = false)]
    async fn unassigned_companies_go_to_the_demo_workspace_with_their_tags(db: PgPool) {
        for sql in [
            include_str!("../../migrations/0001_companies_and_read_notifications.sql"),
            include_str!("../../migrations/0002_users_and_sessions.sql"),
            include_str!("../../migrations/0003_session_start.sql"),
            "insert into companies (id, name, segment, stage, owner, open_deals, pipeline_value,
                win_probability, interaction_date, interaction_type)
             values ('acme-1', 'Acme', 'SMB', 'Pilot', 'Ana', 0, 0, 0, current_date, 'Call');",
            include_str!("../../migrations/0004_workspaces.sql"),
            include_str!("../../migrations/0005_companies_per_workspace.sql"),
        ] {
            sqlx::raw_sql(sql).execute(&db).await.unwrap();
        }
        let (demo, tags): (bool, Vec<String>) = sqlx::query_as(
            "select w.demo, c.tags from companies c join workspaces w on w.id = c.workspace_id",
        )
        .fetch_one(&db)
        .await
        .unwrap();
        assert!(demo);
        assert_eq!(tags, ["SMB", "Pilot"]);
    }
}
