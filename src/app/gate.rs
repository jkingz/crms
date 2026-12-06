//! Who may use the app: every page and route but the public ones calls [`signed_in`] first.

use topcoat::{
    Result,
    context::Cx,
    router::{Method, error::see_other, request},
    session,
};

use crate::features::{
    companies::encode,
    users::{User, extend_session, session_user},
};

/// Where signed-out visitors go.
pub const WELCOME: &str = "/welcome";

/// The signed-in User, or None without a live session. A live session is pushed a full
/// lifetime ahead, so it ends when idle, or 30 days after sign-in (`users::MAX_SESSION_DAYS`).
pub async fn current_user(cx: &Cx) -> Result<Option<User>> {
    let Some(hash) = session::token_hash(cx).await? else {
        return Ok(None);
    };
    let Some(user) = session_user(&hash[..]).await? else {
        return Ok(None);
    };
    if let Some(refreshed) = session::refresh(cx).await? {
        extend_session(&hash[..], refreshed.expires_at).await?;
    }
    Ok(Some(user))
}

/// The signed-in User; anyone else is sent to the landing page, which remembers the page
/// they asked for. A 303, so a gated form post arrives there as a GET.
pub async fn signed_in(cx: &Cx) -> Result<User> {
    if let Some(user) = current_user(cx).await? {
        return Ok(user);
    }
    let uri = request::uri(cx);
    let asked = uri.path_and_query().map_or("/", |p| p.as_str());
    let to = if *request::method(cx) == Method::GET && asked != "/" {
        format!("{WELCOME}?next={}", encode(asked))
    } else {
        WELCOME.to_owned()
    };
    Err(see_other(to).into())
}
