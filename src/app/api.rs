//! The JSON API under `/api/v1`, for the mobile app: the same `features/` functions the pages call.

use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{
        StatusCode,
        content::Json,
        error::{not_found, too_many_requests, unauthorized},
        header::AUTHORIZATION,
        path_param, request, route,
    },
    session::{SessionLifetime, Token},
};

use crate::features::{
    activities::last_interaction,
    companies::{
        Company, SCORE_CARDS, companies as stored, company_activity, company_by_id,
        filter_companies, owner_details, owners, pipeline_health, profile_accounts,
        profile_by_name, profile_totals,
    },
    db::WorkspaceId,
    notifications::{mark_all_read, mark_read, notifications as stored_notifications},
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
    super::rate_limit::check_sign_in(cx, &input.email).map_err(too_many_requests)?;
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
/// token a full lifetime ahead, so it ends when idle or 30 days after it was issued, as with
/// browser sessions.
pub(super) async fn bearer_user(cx: &Cx) -> Result<User> {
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
pub(super) struct CompanyRow {
    id: String,
    name: String,
    /// Tag labels in display order; one is the Segment.
    tags: Vec<&'static str>,
    owner: String,
    open_deals: u32,
    pipeline_value: u64,
    win_probability: u8,
    trend: [u8; 14],
    last_interaction_date: String,
    last_interaction: &'static str,
    activity_days: u16,
}

impl From<Company> for CompanyRow {
    fn from(c: Company) -> Self {
        let last = last_interaction(&c);
        CompanyRow {
            tags: c.tags.iter().map(|t| t.label()).collect(),
            id: c.id,
            name: c.name,
            owner: c.owner,
            open_deals: c.open_deals,
            pipeline_value: c.pipeline_value,
            win_probability: c.win_probability,
            trend: c.trend,
            last_interaction_date: last.0,
            last_interaction: last.1,
            activity_days: last.2,
        }
    }
}

/// The rows the Companies page shows for the same `sort`, `owner`, `segment`, `stage` and `window` query.
/// Without a valid bearer token, 401.
#[route(GET "/api/v1/companies")]
async fn companies(cx: &Cx) -> Result<Json<Vec<CompanyRow>>> {
    let workspace = bearer_user(cx).await?.workspace;
    let owners = owners(workspace).await?;
    let filters = super::filters(cx, &owners)?;
    let rows = filter_companies(stored(workspace).await?, &filters, &owners);
    Ok(Json(rows.into_iter().map(CompanyRow::from).collect()))
}

path_param!(id);
path_param!(name);

#[derive(Serialize)]
struct Contact {
    name: String,
    role: String,
    email: String,
    phone: String,
}

/// Blank where there is nothing to show: no phone is stored, or the Owner has left.
async fn contact(workspace: WorkspaceId, name: &str) -> Result<Contact> {
    let (role, email, phone) = owner_details(workspace, name)
        .await?
        .map_or_else(Default::default, |d| {
            (d.title, d.email, d.phone.unwrap_or_default())
        });
    Ok(Contact {
        name: name.to_owned(),
        role,
        email,
        phone,
    })
}

#[derive(Serialize)]
struct PipelineHealth {
    /// Percents, as the sheet's three bars.
    discovery: u8,
    evaluation: u8,
    procurement: u8,
}

#[derive(Serialize)]
struct Activity {
    total: u32,
    touches: u32,
    emails: u32,
    meetings: u32,
    calls: u32,
}

#[derive(Serialize)]
struct ScoreCardJson {
    title: &'static str,
    description: &'static str,
    reviewer: &'static str,
    updated: &'static str,
    verdict: &'static str,
    stars: usize,
}

/// What the Company Detail sheet shows.
#[derive(Serialize)]
pub(super) struct CompanyDetail {
    #[serde(flatten)]
    company: CompanyRow,
    owner: Contact,
    pipeline_health: PipelineHealth,
    activity: Activity,
    score_cards: Vec<ScoreCardJson>,
}

/// One Company's detail; an unknown id is 404.
#[route(GET "/api/v1/companies/{id}")]
async fn company(cx: &Cx) -> Result<Json<CompanyDetail>> {
    let workspace = bearer_user(cx).await?.workspace;
    let Some(c) = company_by_id(workspace, id(cx)).await? else {
        return Err(not_found().into());
    };
    Ok(Json(company_detail(workspace, c).await?))
}

pub(super) async fn company_detail(workspace: WorkspaceId, c: Company) -> Result<CompanyDetail> {
    let [discovery, evaluation, procurement] = pipeline_health(&c);
    let a = company_activity(&c);
    Ok(CompanyDetail {
        owner: contact(workspace, &c.owner).await?,
        company: c.into(),
        pipeline_health: PipelineHealth {
            discovery,
            evaluation,
            procurement,
        },
        activity: Activity {
            total: a.total,
            touches: a.touches,
            emails: a.emails,
            meetings: a.meetings,
            calls: a.calls,
        },
        score_cards: SCORE_CARDS
            .iter()
            .map(|s| ScoreCardJson {
                title: s.title,
                description: s.description,
                reviewer: s.reviewer,
                updated: s.updated,
                verdict: s.verdict,
                stars: s.stars,
            })
            .collect(),
    })
}

#[derive(Serialize)]
struct Totals {
    accounts: usize,
    open_deals: u32,
    pipeline_value: u64,
    /// Average Win Probability, rounded.
    win_probability: u8,
}

/// What the Owner Profile sheet shows.
#[derive(Serialize)]
struct OwnerProfile {
    #[serde(flatten)]
    contact: Contact,
    totals: Totals,
    /// By Pipeline Value, largest first.
    accounts: Vec<CompanyRow>,
}

/// One Owner's profile; an unknown name is 404.
// shortcut: no Current User profile ("Team pipeline", every Company); add /api/v1/me when the app
// shows one.
#[route(GET "/api/v1/owners/{name}")]
async fn owner_profile(cx: &Cx) -> Result<Json<OwnerProfile>> {
    let workspace = bearer_user(cx).await?.workspace;
    let Some(o) = profile_by_name(&owners(workspace).await?, name(cx)) else {
        return Err(not_found().into());
    };
    let accounts = profile_accounts(stored(workspace).await?, Some(&o.name));
    let (open_deals, pipeline_value, win_probability) = profile_totals(&accounts);
    Ok(Json(OwnerProfile {
        contact: contact(workspace, &o.name).await?,
        totals: Totals {
            accounts: accounts.len(),
            open_deals,
            pipeline_value,
            win_probability,
        },
        accounts: accounts.into_iter().map(CompanyRow::from).collect(),
    }))
}

#[derive(Serialize)]
struct NotificationJson {
    /// Mark it read at `/api/v1/notifications/{id}/read`.
    id: i64,
    /// An Owner name; alerts have none.
    actor: Option<String>,
    /// None for the alert that Inbound Calls stopped being processed.
    company: Option<String>,
    company_name: Option<String>,
    message: String,
    quote: Option<String>,
    time: String,
    unread: bool,
}

/// The Notifications popover's list, newest first.
#[route(GET "/api/v1/notifications")]
async fn notifications(cx: &Cx) -> Result<Json<Vec<NotificationJson>>> {
    let user = bearer_user(cx).await?;
    let rows = stored(user.workspace).await?;
    Ok(Json(
        stored_notifications(user.workspace, user.id)
            .await?
            .into_iter()
            .map(|n| NotificationJson {
                id: n.id,
                actor: n.actor,
                company_name: rows
                    .iter()
                    .find(|c| Some(&c.id) == n.company_id.as_ref())
                    .map(|c| c.name.clone()),
                company: n.company_id,
                message: n.message,
                quote: n.quote,
                time: n.time,
                unread: n.unread,
            })
            .collect(),
    ))
}

/// Marks one Notification read; an id the list doesn't hold is 404. The Demo User changes nothing.
#[route(POST "/api/v1/notifications/{id}/read")]
async fn read_notification(cx: &Cx) -> Result<StatusCode> {
    let user = bearer_user(cx).await?;
    let listed = stored_notifications(user.workspace, user.id).await?;
    let asked = id(cx).parse().ok();
    let Some(n) = listed.iter().find(|n| Some(n.id) == asked) else {
        return Err(not_found().into());
    };
    if !user.is_demo() {
        mark_read(user.workspace, user.id, n.id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Marks every Notification read. The Demo User changes nothing.
#[route(POST "/api/v1/notifications/read")]
async fn read_all_notifications(cx: &Cx) -> Result<StatusCode> {
    let user = bearer_user(cx).await?;
    if !user.is_demo() {
        mark_all_read(user.workspace, user.id).await?;
    }
    Ok(StatusCode::NO_CONTENT)
}
