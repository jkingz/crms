//! The JSON API under `/api/v1`, for the mobile app: the same `features/` functions the pages call.

use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{content::Json, error::unauthorized, header::AUTHORIZATION, request, route},
    session::{SessionLifetime, Token},
};

use crate::features::{
    companies::{Company, filter_companies},
    users::{self, User},
};

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct Issued {
    /// Sent back as `Authorization: Bearer <token>`.
    token: String,
}

/// Trades an email and password for a bearer token: a session like a browser's, without the
/// cookie. Only the token's hash is stored. A wrong email or password gets the same 401.
#[route(POST "/api/v1/auth")]
async fn auth(cx: &Cx, Json(input): Json<Credentials>) -> Result<Json<Issued>> {
    let Some(user_id) = users::sign_in(&input.email, &input.password).await? else {
        return Err(unauthorized().into());
    };
    let token = Token::random();
    users::start_session(user_id, &token.hash()[..], expires_at()).await?;
    Ok(Json(Issued {
        token: token.encode(),
    }))
}

/// The User whose bearer token the request carries; anyone else gets 401. Each use pushes the
/// token a full lifetime ahead, so only idle tokens expire, as with browser sessions.
async fn bearer_user(cx: &Cx) -> Result<User> {
    let token = request::headers(cx)
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .and_then(|t| Token::decode(t.trim()).ok());
    let Some(hash) = token.map(|t| t.hash()) else {
        return Err(unauthorized().into());
    };
    let Some(user) = users::session_user(&hash[..]).await? else {
        return Err(unauthorized().into());
    };
    users::extend_session(&hash[..], expires_at()).await?;
    Ok(user)
}

fn expires_at() -> SystemTime {
    SystemTime::now() + SessionLifetime::DEFAULT.0
}

/// One row of the Companies table.
// shortcut: no logo URL; add one when the app's list shows logos.
#[derive(Serialize)]
struct CompanyRow {
    id: &'static str,
    name: &'static str,
    /// Tag labels in display order; one is the Segment.
    tags: Vec<&'static str>,
    owner: &'static str,
    open_deals: u32,
    pipeline_value: u64,
    win_probability: u8,
    trend: [u8; 14],
    last_interaction_date: &'static str,
    last_interaction: &'static str,
    activity_days: u16,
}

impl From<&Company> for CompanyRow {
    fn from(c: &Company) -> Self {
        CompanyRow {
            id: c.id,
            name: c.name,
            tags: c.tags.iter().map(|t| t.label()).collect(),
            owner: c.owner,
            open_deals: c.open_deals,
            pipeline_value: c.pipeline_value,
            win_probability: c.win_probability,
            trend: c.trend,
            last_interaction_date: c.last_interaction.date,
            last_interaction: c.last_interaction.label,
            activity_days: c.activity_days,
        }
    }
}

/// The rows the Companies page shows for the same `sort`, `owner`, `stage` and `window` query.
/// Without a valid bearer token, 401.
#[route(GET "/api/v1/companies")]
async fn companies(cx: &Cx) -> Result<Json<Vec<CompanyRow>>> {
    bearer_user(cx).await?;
    let rows = filter_companies(&super::filters(cx)?);
    Ok(Json(rows.into_iter().map(CompanyRow::from).collect()))
}
