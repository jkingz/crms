//! Who may use the app: every page and route but the public ones calls [`signed_in`] first.

use topcoat::{Result, context::Cx, router::error::see_other, session};

use crate::features::users::session_user;

/// Where signed-out visitors go.
pub const WELCOME: &str = "/welcome";

/// The signed-in User's name, or None without a live session.
pub async fn current_user(cx: &Cx) -> Result<Option<String>> {
    let Some(hash) = session::token_hash(cx).await? else {
        return Ok(None);
    };
    Ok(session_user(&hash[..]).await?)
}

/// The signed-in User's name; anyone else is sent to the landing page. A 303, so a gated form post
/// arrives there as a GET.
pub async fn signed_in(cx: &Cx) -> Result<String> {
    current_user(cx)
        .await?
        .ok_or_else(|| see_other(WELCOME).into())
}
