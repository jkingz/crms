//! Notifications to the Current User, converted from crmx's `data/notifications.ts`. The
//! messages cover the five kinds (mention, Stage change, alert, update, invite); nothing
//! renders by kind, so the kind isn't stored. Which are read is stored in Postgres (ADR 0002).

use std::sync::atomic::{AtomicU64, Ordering};

use crate::features::db::pool;

pub struct Notification {
    /// An Owner name; alerts have none.
    pub actor: Option<&'static str>,
    /// The Company's id.
    pub company: &'static str,
    pub message: &'static str,
    pub quote: Option<&'static str>,
    pub time: &'static str,
}

pub const NOTIFICATIONS: [Notification; 7] = [
    Notification {
        actor: Some("Mark Darnalds"),
        company: "microsoft",
        message: "mentioned you on Microsoft",
        quote: Some(
            "Can you join the pilot review on Friday? Procurement wants a security walkthrough.",
        ),
        time: "2m ago",
    },
    Notification {
        actor: Some("Sarah Nguyen"),
        company: "lvmh",
        message: "moved LVMH to Renewal",
        quote: None,
        time: "18m ago",
    },
    Notification {
        actor: None,
        company: "slack",
        message: "Win probability for Slack dropped to 23%",
        quote: None,
        time: "1h ago",
    },
    Notification {
        actor: Some("Emma Green"),
        company: "shopify",
        message: "updated the Business fit score card for Shopify",
        quote: None,
        time: "3h ago",
    },
    Notification {
        actor: Some("Noah Lee"),
        company: "stripe",
        message: "logged a demo with Stripe",
        quote: None,
        time: "Yesterday",
    },
    Notification {
        actor: None,
        company: "snowflake",
        message: "Pipeline value for Snowflake increased to $520,000",
        quote: None,
        time: "2d ago",
    },
    Notification {
        actor: Some("Grace Miller"),
        company: "hubspot",
        message: "added you to the Hubspot account team",
        quote: None,
        time: "3d ago",
    },
];

// The unread count is drawn as one sliding digit.
const _: () = assert!(NOTIFICATIONS.len() < 10);

/// crmx starts with the first three unread.
const FIRST_UNREAD: u64 = 0b111;

// shortcut: read state is shared by every visitor (there is one Current User until sign-in) and
// cached in this process, which is right only while one instance serves.
/// Bit i is set while `NOTIFICATIONS[i]` is unread; [`load`] fills it from Postgres.
static UNREAD: AtomicU64 = AtomicU64::new(FIRST_UNREAD);

pub fn unread() -> u64 {
    UNREAD.load(Ordering::Relaxed)
}

/// Reads which are read; [`crate::features::db::init`] calls it at startup.
pub async fn load() -> sqlx::Result<()> {
    let read: Vec<i16> = sqlx::query_scalar("select position from read_notifications")
        .fetch_all(pool())
        .await?;
    let unread = read
        .into_iter()
        .filter_map(|p| u32::try_from(p).ok())
        .fold(FIRST_UNREAD, |bits, p| {
            bits & !1u64.checked_shl(p).unwrap_or(0)
        });
    UNREAD.store(unread, Ordering::Relaxed);
    Ok(())
}

/// Marks one read; an index past the list (user input) changes nothing.
pub async fn mark_read(index: usize) -> sqlx::Result<()> {
    if index < NOTIFICATIONS.len() {
        sqlx::query("insert into read_notifications values ($1) on conflict do nothing")
            .bind(index as i16)
            .execute(pool())
            .await?;
        UNREAD.fetch_and(!(1 << index), Ordering::Relaxed);
    }
    Ok(())
}

pub async fn mark_all_read() -> sqlx::Result<()> {
    sqlx::query(
        "insert into read_notifications select generate_series(0, $1 - 1) on conflict do nothing",
    )
    .bind(NOTIFICATIONS.len() as i16)
    .execute(pool())
    .await?;
    UNREAD.store(0, Ordering::Relaxed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::companies::{OWNERS, company_by_id};

    #[test]
    fn every_notification_names_a_known_company_and_owner() {
        for n in &NOTIFICATIONS {
            assert!(company_by_id(n.company).is_some(), "{}", n.company);
            if let Some(actor) = n.actor {
                assert!(OWNERS.iter().any(|o| o.name == actor), "{actor}");
            }
        }
    }

    // One test, since the read state is a single static (nextest runs each test in its own process).
    #[sqlx::test]
    async fn marks_read_and_remembers_after_a_restart(pool: sqlx::PgPool) {
        crate::features::db::init(pool).await.unwrap();
        assert_eq!(unread(), 0b111);
        mark_read(1).await.unwrap();
        mark_read(64).await.unwrap();
        mark_read(usize::MAX).await.unwrap();
        assert_eq!(unread(), 0b101);
        // A restart: memory is reset, then reloaded.
        UNREAD.store(FIRST_UNREAD, Ordering::Relaxed);
        load().await.unwrap();
        assert_eq!(unread(), 0b101);
        mark_all_read().await.unwrap();
        UNREAD.store(FIRST_UNREAD, Ordering::Relaxed);
        load().await.unwrap();
        assert_eq!(unread(), 0);
    }
}
