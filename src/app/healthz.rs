use std::time::Duration;

use topcoat::{
    Result,
    context::Cx,
    router::{StatusCode, route},
};

use crate::features::db::pool;

/// Health check for UptimeRobot and the host: 503 when the database doesn't answer within two
/// seconds, so an instance that can't serve pages shows as down.
#[route(GET)]
async fn healthz(cx: &Cx) -> Result<(StatusCode, &'static str)> {
    let ping = sqlx::query("select 1").execute(pool());
    Ok(
        match tokio::time::timeout(Duration::from_secs(2), ping).await {
            Ok(Ok(_)) => (StatusCode::OK, "ok"),
            _ => (StatusCode::SERVICE_UNAVAILABLE, "database unreachable"),
        },
    )
}
