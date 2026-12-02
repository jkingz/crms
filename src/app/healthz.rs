use topcoat::{Result, context::Cx, router::route};

/// Render's health check.
#[route(GET)]
async fn healthz(cx: &Cx) -> Result<&'static str> {
    Ok("ok")
}
