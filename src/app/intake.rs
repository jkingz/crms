//! Intake: the webhook a voice agent posts each ended call to, and the page listing the Inbound
//! Calls it saved, where a Member replays a failed one; and the route a scheduler retries them by.

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{
        StatusCode,
        error::{SeeOther, bad_request, forbidden, not_found, see_other, unauthorized},
        page, path_param,
        request::{self, Bytes},
        route,
    },
    view::{View, view},
};

use crate::{
    app::{
        button, command_palette,
        contacts::{CELL, HEAD},
        gate, header, sidebar,
    },
    features::{
        companies::Filters,
        intake::{
            alert_if_stalled, bearer_is, config, inbound_calls, process, receive, replay,
            retry_due, verify,
        },
    },
};

/// Saves a signed Inbound Call as `received` and answers 202, then processes it in the
/// background. A bad or missing `X-Signature-256` is 401 and stores nothing; with intake
/// unconfigured, 404.
#[route(POST "/api/v1/intake/calls")]
async fn receive_call(cx: &Cx, body: Bytes) -> Result<StatusCode> {
    let Some((secret, workspace)) = config() else {
        return Err(not_found().into());
    };
    let signature = request::headers(cx)
        .get("x-signature-256")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if !verify(&secret, &body, signature) {
        return Err(unauthorized().into());
    }
    let id = receive(workspace, &body)
        .await?
        .map_err(|_| bad_request("the body is not JSON"))?;
    // Tests call `process` themselves, with the LLM's replies queued.
    if cfg!(not(test)) {
        tokio::spawn(async move {
            if let Err(e) = process(id).await {
                println!("Inbound Call {id} not processed: {e}");
            }
        });
    }
    Ok(StatusCode::ACCEPTED)
}

/// Retries the failed Inbound Calls that are due, then raises the alert if none get processed.
/// Vercel cron calls it (`vercel.json`) with `Authorization: Bearer <CRON_SECRET>`; anything else
/// is 401, and with no secret set, 404.
#[route(GET "/api/v1/intake/retry")]
async fn retry(cx: &Cx) -> Result<StatusCode> {
    let Some(secret) = std::env::var("CRON_SECRET").ok().filter(|s| !s.is_empty()) else {
        return Err(not_found().into());
    };
    let authorization = request::headers(cx)
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    if !bearer_is(&secret, authorization) {
        return Err(unauthorized().into());
    }
    retry_due().await?;
    alert_if_stalled().await?;
    Ok(StatusCode::NO_CONTENT)
}

path_param!(id);

/// Processes a failed Inbound Call again now, then shows how it went on `/intake`.
#[route(POST "/intake/{id}/replay")]
async fn replay_call(cx: &Cx) -> Result<SeeOther> {
    let user = gate::signed_in(cx).await?;
    if !is_intake(user.workspace) {
        return Err(not_found().into());
    }
    if user.is_demo() {
        return Err(forbidden().into());
    }
    let Ok(call) = id(cx).parse() else {
        return Err(not_found().into());
    };
    if !replay(user.workspace, call).await? {
        return Err(not_found().into());
    }
    Ok(see_other("/intake"))
}

/// Whether `workspace` is the one Inbound Calls go into; the sidebar links to Intake only then.
pub fn is_intake(workspace: crate::features::db::WorkspaceId) -> bool {
    config().is_some_and(|(_, w)| w == workspace)
}

#[page(with(Metadata::new().title("Intake · CRMS")))]
async fn intake(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    // Only Members of the intake Workspace see its Calls; to anyone else the page isn't there.
    if !is_intake(user.workspace) {
        return Err(not_found().into());
    }
    let rows = inbound_calls(user.workspace).await?;
    let table = Filters::default();
    Ok(view! {
        <main class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: table.clone(), current: "Intake", workspace: user.workspace, demo: user.is_demo())
            <section id="intake" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: table.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: table.clone(),
                    title: "Intake",
                    // Intake has no tab: no index selects one.
                    tab: usize::MAX,
                )
                <div class="border-border mt-4 min-h-0 flex-1 overflow-auto border-t">
                    <table class="w-full min-w-max text-[14px] leading-none">
                        <thead>
                            <tr>
                                <th scope="col" class=(HEAD)>"Received"</th>
                                <th scope="col" class=(HEAD)>"Caller"</th>
                                <th scope="col" class=(HEAD)>"Status"</th>
                                <th scope="col" class=(HEAD)>"Attempts"</th>
                                <th scope="col" class=(HEAD)>"Summary or reason"</th>
                                <th scope="col" class=(HEAD)><span class="sr-only">"Actions"</span></th>
                            </tr>
                        </thead>
                        <tbody>
                            for call in &rows {
                                <tr>
                                    <td class=(format!("{CELL} tabular-nums"))>(call.received.as_str())</td>
                                    <td class=(format!("{CELL} tabular-nums"))>(if call.caller.is_empty() { "Unknown" } else { call.caller.as_str() })</td>
                                    <td class=(format!("{CELL} text-soft"))>(status_label(&call.status, call.retrying))</td>
                                    <td class=(format!("{CELL} text-soft tabular-nums"))>(call.attempts)</td>
                                    <td class=(format!("{CELL} text-soft max-w-[560px] whitespace-normal"))>(call.detail.as_str())</td>
                                    <td class=(format!("{CELL} text-right"))>
                                        if call.status == "failed" && !user.is_demo() {
                                            <form method="post" action=(format!("/intake/{}/replay", call.id))>
                                                <button type="submit" data-busy="true" aria-label=(format!("Replay the Call received {}", call.received)) class=(button::secondary_sm())>"Replay"</button>
                                            </form>
                                        }
                                    </td>
                                </tr>
                            }
                            if rows.is_empty() {
                                <tr>
                                    <td colspan="6" class="caption-style text-muted-foreground h-[120px] text-center">"No Inbound Calls yet."</td>
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
            </section>
        </main>
        command_palette::command_palette(filters: table, demo: user.is_demo(), workspace: user.workspace)
    })
}

fn status_label(status: &str, retrying: bool) -> &'static str {
    match status {
        "failed" if retrying => "Failed, will retry",
        "received" => "Received",
        "processed" => "Processed",
        "failed" => "Failed",
        _ => "Unknown",
    }
}
