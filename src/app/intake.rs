//! Intake: the webhook a voice agent posts each ended call to, and the page listing the Inbound
//! Calls it saved.

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{
        StatusCode,
        error::{bad_request, not_found, unauthorized},
        page,
        request::{self, Bytes},
        route,
    },
    view::{View, view},
};

use crate::{
    app::{
        command_palette,
        contacts::{CELL, HEAD},
        gate, header, sidebar,
    },
    features::{
        companies::Filters,
        intake::{config, inbound_calls, receive, verify},
    },
};

/// Saves a signed Inbound Call as `received` and answers 202 before anything processes it. A bad
/// or missing `X-Signature-256` is 401 and stores nothing; with intake unconfigured, 404.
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
    receive(workspace, &body)
        .await?
        .map_err(|_| bad_request("the body is not JSON"))?;
    Ok(StatusCode::ACCEPTED)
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
                            </tr>
                        </thead>
                        <tbody>
                            for call in &rows {
                                <tr>
                                    <td class=(format!("{CELL} tabular-nums"))>(call.received.as_str())</td>
                                    <td class=(format!("{CELL} tabular-nums"))>(if call.caller.is_empty() { "Unknown" } else { call.caller.as_str() })</td>
                                    <td class=(format!("{CELL} text-soft"))>(status_label(&call.status))</td>
                                </tr>
                            }
                            if rows.is_empty() {
                                <tr>
                                    <td colspan="3" class="caption-style text-muted-foreground h-[120px] text-center">"No Inbound Calls yet."</td>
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

fn status_label(status: &str) -> &'static str {
    match status {
        "received" => "Received",
        _ => "Unknown",
    }
}
