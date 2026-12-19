//! Attempt limits for sign-in, sign-up, API sign-in and the demo, checked before any password
//! hash runs, so a flood of guesses costs neither accounts nor CPU; and for the emails CRMS sends.

use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex, PoisonError},
    time::{Duration, Instant},
};

use topcoat::{context::Cx, router::request::client_ip};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Action {
    /// Browser and API sign-in share one budget.
    SignIn,
    SignUp,
    Demo,
    /// New verify links, per User.
    VerifyEmail,
    PasswordReset,
    /// Invites sent, per Admin.
    Invite,
}

impl Action {
    /// Attempts allowed per window.
    fn limit(self) -> (u32, Duration) {
        match self {
            Action::SignIn => (10, Duration::from_secs(15 * 60)),
            Action::SignUp => (5, Duration::from_secs(60 * 60)),
            Action::Demo => (30, Duration::from_secs(60 * 60)),
            Action::VerifyEmail => (3, Duration::from_secs(15 * 60)),
            Action::PasswordReset => (5, Duration::from_secs(15 * 60)),
            Action::Invite => (20, Duration::from_secs(60 * 60)),
        }
    }
}

/// What forms show instead of checking a password.
pub const MESSAGE: &str = "Too many attempts. Wait a few minutes and try again.";

// shortcut: counts live in this process; move them to Postgres if CRMS runs more than one instance.
/// Per action and key: when the window started and the attempts in it.
type Hits = HashMap<(Action, String), (Instant, u32)>;

static HITS: LazyLock<Mutex<Hits>> = LazyLock::new(Default::default);

/// Counts one attempt by `key`. Over the limit, returns the seconds until the window resets.
pub fn check(action: Action, key: &str) -> Result<(), u64> {
    check_at(action, key, Instant::now())
}

fn check_at(action: Action, key: &str, now: Instant) -> Result<(), u64> {
    let (max, window) = action.limit();
    let mut hits = HITS.lock().unwrap_or_else(PoisonError::into_inner);
    // Bounds memory under a spray of new keys.
    if hits.len() > 10_000 {
        hits.retain(|(a, _), (start, _)| now.duration_since(*start) < a.limit().1);
    }
    let (start, count) = hits.entry((action, key.to_owned())).or_insert((now, 0));
    if now.duration_since(*start) >= window {
        (*start, *count) = (now, 0);
    }
    if *count >= max {
        return Err((window - now.duration_since(*start)).as_secs().max(1));
    }
    *count += 1;
    Ok(())
}

/// The client's IP address as text; requests whose address is unknown share one key.
pub fn client(cx: &Cx) -> String {
    client_ip(cx).map_or_else(|| "unknown".to_owned(), |ip| ip.to_string())
}

/// Sign-in counts against both the client and the email, so neither many guesses from one
/// address nor a few from many addresses gets far.
pub fn check_sign_in(cx: &Cx, email: &str) -> Result<(), u64> {
    check_client_and_email(cx, Action::SignIn, email)
}

/// Asking for a reset link counts against both too, so nobody can flood one inbox.
pub fn check_password_reset(cx: &Cx, email: &str) -> Result<(), u64> {
    check_client_and_email(cx, Action::PasswordReset, email)
}

fn check_client_and_email(cx: &Cx, action: Action, email: &str) -> Result<(), u64> {
    check(action, &client(cx))?;
    check(action, &format!("email:{}", email.trim().to_lowercase()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_the_limit_then_refuses_until_the_window_resets() {
        let t0 = Instant::now();
        for _ in 0..5 {
            assert!(check_at(Action::SignUp, "203.0.113.9", t0).is_ok());
        }
        let wait = check_at(Action::SignUp, "203.0.113.9", t0).unwrap_err();
        assert_eq!(wait, 3600);
        // Another client and another action keep their own budgets.
        assert!(check_at(Action::SignUp, "203.0.113.10", t0).is_ok());
        assert!(check_at(Action::Demo, "203.0.113.9", t0).is_ok());
        let later = t0 + Duration::from_secs(3600);
        assert!(check_at(Action::SignUp, "203.0.113.9", later).is_ok());
    }
}
