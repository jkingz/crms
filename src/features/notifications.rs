//! Notifications to the Current User, converted from crmx's `data/notifications.ts`. The
//! messages cover the five kinds (mention, Stage change, alert, update, invite); nothing
//! renders by kind, so the kind isn't stored.

use std::sync::atomic::{AtomicU64, Ordering};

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

// shortcut: read state is one bitmask in server memory, shared by every visitor and reset on
// restart; the database in M8 replaces it.
/// Bit i is set while `NOTIFICATIONS[i]` is unread. crmx starts with the first three unread.
static UNREAD: AtomicU64 = AtomicU64::new(0b111);

pub fn unread() -> u64 {
    UNREAD.load(Ordering::Relaxed)
}

/// Marks one read; an index past the list (user input) changes nothing.
pub fn mark_read(index: usize) {
    if index < NOTIFICATIONS.len() {
        UNREAD.fetch_and(!(1 << index), Ordering::Relaxed);
    }
}

pub fn mark_all_read() {
    UNREAD.store(0, Ordering::Relaxed);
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

    // One test, since the read state is a single static.
    #[test]
    fn marks_read() {
        assert_eq!(unread(), 0b111);
        mark_read(1);
        mark_read(64);
        mark_read(usize::MAX);
        assert_eq!(unread(), 0b101);
        mark_all_read();
        assert_eq!(unread(), 0);
    }
}
