//! The JSON API under `/api/v1`, for the mobile app: the same `features/` functions the pages call.

use serde::Serialize;
use topcoat::{
    Result,
    context::Cx,
    router::{content::Json, error::unauthorized, route},
};

use crate::{
    app::gate,
    features::companies::{Company, filter_companies},
};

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
/// Signed out gets 401, not the landing page.
#[route(GET "/api/v1/companies")]
async fn companies(cx: &Cx) -> Result<Json<Vec<CompanyRow>>> {
    // shortcut: session cookie only; bearer tokens come with /api/v1/auth (#18).
    if gate::current_user(cx).await?.is_none() {
        return Err(unauthorized().into());
    }
    let rows = filter_companies(&super::filters(cx)?);
    Ok(Json(rows.into_iter().map(CompanyRow::from).collect()))
}
