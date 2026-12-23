//! Notifications about a Workspace's Companies, or its stalled intake, read per User. They are
//! read from Postgres on every request (ADR 0005); the Demo Workspace's are the built-in ones. The messages cover the
//! five kinds (mention, Stage change, alert, update, invite); nothing renders by kind, so the
//! kind isn't stored.

use sqlx::PgConnection;

use crate::features::db::{WorkspaceId, in_workspace, pool};

// shortcut: the unread count is drawn as one sliding digit and the unread marks as bits, so only
// the newest 9 are listed; page them when CRMS raises Notifications (M24).
const LISTED: i64 = 9;

/// A Notification as one User sees it.
pub struct Notification {
    pub id: i64,
    /// An Owner name; alerts have none.
    pub actor: Option<String>,
    /// None for the alert that Inbound Calls stopped being processed, which is about no Company.
    pub company_id: Option<String>,
    pub message: String,
    pub quote: Option<String>,
    pub time: String,
    pub unread: bool,
}

struct BuiltIn {
    actor: Option<&'static str>,
    company: &'static str,
    message: &'static str,
    quote: Option<&'static str>,
    time: &'static str,
}

const BUILT_IN: [BuiltIn; 7] = [
    BuiltIn {
        actor: Some("Mark Darnalds"),
        company: "microsoft",
        message: "mentioned you on Microsoft",
        quote: Some(
            "Can you join the pilot review on Friday? Procurement wants a security walkthrough.",
        ),
        time: "2m ago",
    },
    BuiltIn {
        actor: Some("Sarah Nguyen"),
        company: "lvmh",
        message: "moved LVMH to Renewal",
        quote: None,
        time: "18m ago",
    },
    BuiltIn {
        actor: None,
        company: "slack",
        message: "Win probability for Slack dropped to 23%",
        quote: None,
        time: "1h ago",
    },
    BuiltIn {
        actor: Some("Emma Green"),
        company: "shopify",
        message: "updated the Business fit score card for Shopify",
        quote: None,
        time: "3h ago",
    },
    BuiltIn {
        actor: Some("Noah Lee"),
        company: "stripe",
        message: "logged a demo with Stripe",
        quote: None,
        time: "Yesterday",
    },
    BuiltIn {
        actor: None,
        company: "snowflake",
        message: "Pipeline value for Snowflake increased to $520,000",
        quote: None,
        time: "2d ago",
    },
    BuiltIn {
        actor: Some("Grace Miller"),
        company: "hubspot",
        message: "added you to the Hubspot account team",
        quote: None,
        time: "3d ago",
    },
];

/// The Demo User starts with this many unread, the newest.
const DEMO_UNREAD: i64 = 3;

/// Seeds the Demo Workspace's Notifications, unless a Company has one already, and marks all but
/// the first [`DEMO_UNREAD`] read for the Demo User. Runs inside
/// [`crate::features::companies::seed_demo`]'s transaction.
pub async fn seed_demo(tx: &mut PgConnection, demo_user: i64) -> sqlx::Result<()> {
    let column =
        |f: fn(&BuiltIn) -> Option<&'static str>| BUILT_IN.iter().map(f).collect::<Vec<_>>();
    // In list order, which ties on `created_at` keep.
    sqlx::query(
        "insert into notifications (workspace_id, company_id, actor, message, quote, time)
         select w.id, b.company_id, b.actor, b.message, b.quote, b.time
         from workspaces w,
              unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[])
                  with ordinality as b(company_id, actor, message, quote, time, n)
         where w.demo and not exists (
             select 1 from notifications x
             where x.workspace_id = w.id and x.company_id = b.company_id
         )
         order by b.n",
    )
    .bind(column(|b| Some(b.company)))
    .bind(column(|b| b.actor))
    .bind(column(|b| Some(b.message)))
    .bind(column(|b| b.quote))
    .bind(column(|b| Some(b.time)))
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "insert into read_notifications (user_id, notification_id)
         select $1, n.id from notifications n join workspaces w on w.id = n.workspace_id
         where w.demo order by n.id offset $2
         on conflict do nothing",
    )
    .bind(demo_user)
    .bind(DEMO_UNREAD)
    .execute(tx)
    .await?;
    Ok(())
}

/// The Workspace's newest Notifications, newest first, as the User has read them.
pub async fn notifications(workspace: WorkspaceId, user: i64) -> sqlx::Result<Vec<Notification>> {
    type Row = (
        i64,
        Option<String>,
        Option<String>,
        String,
        Option<String>,
        String,
        bool,
    );
    let rows: Vec<Row> = in_workspace(
        "select n.id, n.actor, n.company_id, n.message, n.quote, n.time, r.user_id is null
         from notifications n
         left join read_notifications r on r.notification_id = n.id and r.user_id = $2
         where n.workspace_id = $1 order by n.created_at desc, n.id limit $3",
        workspace,
    )
    .bind(user)
    .bind(LISTED)
    .fetch_all(pool())
    .await?;
    Ok(rows
        .into_iter()
        .map(
            |(id, actor, company_id, message, quote, time, unread)| Notification {
                id,
                actor,
                company_id,
                message,
                quote,
                time,
                unread,
            },
        )
        .collect())
}

/// Marks one read for the User; an id outside the Workspace (user input) changes nothing.
pub async fn mark_read(workspace: WorkspaceId, user: i64, id: i64) -> sqlx::Result<()> {
    in_workspace::<(i64,)>(
        "insert into read_notifications (user_id, notification_id)
         select $2, id from notifications where workspace_id = $1 and id = $3
         on conflict do nothing returning notification_id",
        workspace,
    )
    .bind(user)
    .bind(id)
    .fetch_optional(pool())
    .await?;
    Ok(())
}

/// Marks every one of the Workspace's Notifications read for the User.
pub async fn mark_all_read(workspace: WorkspaceId, user: i64) -> sqlx::Result<()> {
    in_workspace::<(i64,)>(
        "insert into read_notifications (user_id, notification_id)
         select $2, id from notifications where workspace_id = $1
         on conflict do nothing returning notification_id",
        workspace,
    )
    .bind(user)
    .fetch_all(pool())
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{
        companies::{self, OWNERS, builtin_company},
        db::demo_workspace,
        users,
    };

    #[test]
    fn every_notification_names_a_known_company_and_owner() {
        for n in &BUILT_IN {
            assert!(builtin_company(n.company).is_some(), "{}", n.company);
            if let Some(actor) = n.actor {
                assert!(OWNERS.iter().any(|o| o.name == actor), "{actor}");
            }
        }
    }

    async fn unread(workspace: WorkspaceId, user: i64) -> Vec<bool> {
        let list = notifications(workspace, user).await.unwrap();
        list.iter().map(|n| n.unread).collect()
    }

    #[sqlx::test]
    async fn read_state_is_each_users_own_and_stays_in_its_workspace(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        // Seeding again changes nothing.
        companies::seed_demo().await.unwrap();
        let demo = demo_workspace().await.unwrap();
        let demo_user = users::demo_user().await.unwrap();
        let seeded = [true, true, true, false, false, false, false];
        assert_eq!(unread(demo, demo_user).await, seeded);
        let list = notifications(demo, demo_user).await.unwrap();
        let companies: Vec<_> = list.iter().map(|n| n.company_id.as_deref()).collect();
        assert_eq!(companies, BUILT_IN.map(|b| Some(b.company)));

        // Two more Users of the Demo Workspace, each with their own read state.
        let mut ids = Vec::new();
        for (name, email) in [("Ana", "ana@example.com"), ("Ben", "ben@example.com")] {
            let user = users::sign_up(name, email, "correct horse")
                .await
                .unwrap()
                .unwrap();
            sqlx::query(
                "insert into memberships (workspace_id, user_id, role) values ($1, $2, 'member')",
            )
            .bind(demo.0)
            .bind(user)
            .execute(pool())
            .await
            .unwrap();
            ids.push(user);
        }
        let (ana, ben) = (ids[0], ids[1]);
        mark_read(demo, ana, list[1].id).await.unwrap();
        assert!(!unread(demo, ana).await[1]);
        assert!(unread(demo, ben).await[1]);
        mark_all_read(demo, ana).await.unwrap();
        assert_eq!(unread(demo, ana).await, [false; 7]);
        assert_eq!(unread(demo, ben).await, [true; 7]);

        // Ben's own Workspace has none, and can't mark the Demo Workspace's.
        let own = WorkspaceId(
            sqlx::query_scalar(
                "select workspace_id from memberships where user_id = $1 and workspace_id <> $2",
            )
            .bind(ben)
            .bind(demo.0)
            .fetch_one(pool())
            .await
            .unwrap(),
        );
        assert!(notifications(own, ben).await.unwrap().is_empty());
        mark_read(own, ben, list[0].id).await.unwrap();
        mark_all_read(own, ben).await.unwrap();
        assert_eq!(unread(demo, ben).await, [true; 7]);
    }
}
