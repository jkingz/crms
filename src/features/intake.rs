//! Inbound Calls (see GLOSSARY.md): a voice agent's ended phone calls, posted to a signed webhook
//! and saved raw before anything processes them.

use ring::hmac;

use crate::features::db::{WorkspaceId, in_workspace, pool};

/// The shared secret and the Workspace Calls go into, from `INTAKE_SECRET` and
/// `INTAKE_WORKSPACE_ID`; None while either is unset or the id isn't a number, which turns the
/// webhook off.
// shortcut: one secret and one Workspace for the whole app; give each Workspace its own secret
// when a second customer connects a voice agent.
pub fn config() -> Option<(String, WorkspaceId)> {
    let secret = std::env::var("INTAKE_SECRET")
        .ok()
        .filter(|s| !s.is_empty())?;
    let workspace = std::env::var("INTAKE_WORKSPACE_ID").ok()?.parse().ok()?;
    Some((secret, WorkspaceId(workspace)))
}

/// Whether `signature` is `sha256=<hex>` of the HMAC-SHA256 of `body` keyed by `secret`, compared
/// in constant time.
// shortcut: no timestamp in the signature, so a captured request can be sent again and is stored
// twice; sign a timestamp too once Calls come from outside the demo.
pub fn verify(secret: &str, body: &[u8], signature: &str) -> bool {
    let Some(tag) = signature
        .strip_prefix("sha256=")
        .and_then(|h| hex::decode(h).ok())
    else {
        return false;
    };
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hmac::verify(&key, body, &tag).is_ok()
}

/// What `receive` refuses.
#[derive(Debug, PartialEq, Eq)]
pub struct NotJson;

/// Saves `body` as a `received` Inbound Call in `workspace`. A body Postgres won't take as JSON
/// is refused and nothing is stored.
pub async fn receive(workspace: WorkspaceId, body: &[u8]) -> sqlx::Result<Result<(), NotJson>> {
    let Ok(text) = std::str::from_utf8(body) else {
        return Ok(Err(NotJson));
    };
    let saved =
        sqlx::query("insert into inbound_calls (workspace_id, payload) values ($1, $2::jsonb)")
            .bind(workspace.0)
            .bind(text)
            .execute(pool())
            .await;
    match saved {
        Ok(_) => Ok(Ok(())),
        // Class 22, data exception: not JSON, or JSON Postgres can't store (a \u0000).
        Err(sqlx::Error::Database(e)) if e.code().is_some_and(|c| c.starts_with("22")) => {
            Ok(Err(NotJson))
        }
        Err(e) => Err(e),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct InboundCall {
    /// `YYYY-MM-DD HH:MM UTC`.
    pub received: String,
    /// The payload's `caller`, or empty without one.
    pub caller: String,
    pub status: String,
}

/// A Workspace's Inbound Calls, newest first.
// shortcut: every Call on one page; paginate when a Workspace has hundreds.
pub async fn inbound_calls(workspace: WorkspaceId) -> sqlx::Result<Vec<InboundCall>> {
    in_workspace(
        "select to_char(received_at at time zone 'UTC', 'YYYY-MM-DD HH24:MI') || ' UTC' as received,
            coalesce(payload->>'caller', '') as caller, status
         from inbound_calls where workspace_id = $1 order by received_at desc, id desc",
        workspace,
    )
    .fetch_all(pool())
    .await
}

/// The header a caller sends for `body`.
#[cfg(test)]
pub fn sign(secret: &str, body: &[u8]) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    format!("sha256={}", hex::encode(hmac::sign(&key, body)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_secrets_signature_of_this_exact_body_verifies() {
        let body = br#"{"caller":"+63 917 555 0100"}"#;
        let good = sign("s3cret", body);
        assert!(verify("s3cret", body, &good));
        assert!(!verify("other", body, &good));
        assert!(!verify(
            "s3cret",
            br#"{"caller":"+63 917 555 0199"}"#,
            &good
        ));
        assert!(!verify("s3cret", body, good.trim_start_matches("sha256=")));
        assert!(!verify("s3cret", body, "sha256=zz"));
        assert!(!verify("s3cret", body, ""));
    }
}
