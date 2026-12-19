//! `/members`: the Workspace's Members, where an Admin invites more by email; and `/invite`, the
//! page an invite link opens (#128).

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{
        content::Form,
        error::{SeeOther, forbidden, see_other},
        page, query_params, request, route,
    },
    session,
    view::{View, component, view},
};

use crate::{
    app::{
        auth::{auth_card, emailed_link},
        button, command_palette,
        contacts::{CELL, HEAD},
        gate, header,
        new_company::INPUT,
        rate_limit, sidebar,
    },
    features::{
        companies::{Filters, encode},
        email,
        members::{accept_invite, invited_to, members, new_invite},
    },
};

#[query_params(error = bad_request)]
struct MembersQuery {
    /// How the last invite went: `sent`, `invalid`, `limited` or `failed`.
    invite: Option<String>,
}

#[page("/members", with(Metadata::new().title("Members · CRMS")))]
async fn members_page(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    let rows = members(user.workspace).await?;
    let status = match query_params::<MembersQuery>(cx)?.invite.as_deref() {
        Some("sent") => Some(("Invite sent. The link works once, for 7 days.", false)),
        Some("invalid") => Some(("Enter a valid email address.", true)),
        Some("limited") => Some((rate_limit::MESSAGE, true)),
        Some("failed") => Some(("We couldn't send the invite. Try again later.", true)),
        _ => None,
    };
    let table = Filters::default();
    Ok(view! {
        <main class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: table.clone(), current: "Members", workspace: user.workspace, demo: user.is_demo())
            <section id="members" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: table.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: table.clone(),
                    title: "Members",
                    // Members has no tab: no index selects one.
                    tab: usize::MAX,
                )
                if user.admin {
                    <div class="flex flex-col gap-2 px-4 pt-4">
                        if user.verified {
                            <form method="post" action="/members/invite" class="flex max-w-[480px] items-center gap-2">
                                <label for="invite-email" class="sr-only">"Email to invite"</label>
                                <input id="invite-email" name="email" type="email" required="required" maxlength="254" autocomplete="off" placeholder="name@company.com" class=(INPUT)>
                                <button type="submit" data-busy="true" class=(format!("{} shrink-0", button::primary_sm()))>"Invite"</button>
                            </form>
                        } else {
                            <p class="caption-style text-soft">"Verify your email to invite Members."</p>
                        }
                        if let Some((message, error)) = status {
                            <p role=(if error { "alert" } else { "status" }) class=(if error { "caption-style text-danger" } else { "caption-style text-soft" })>(message)</p>
                        }
                    </div>
                }
                <div class="border-border mt-4 min-h-0 flex-1 overflow-auto border-t">
                    <table class="w-full min-w-max text-[14px] leading-none">
                        <thead>
                            <tr>
                                <th scope="col" class=(HEAD)>"Name"</th>
                                <th scope="col" class=(HEAD)>"Email"</th>
                                <th scope="col" class=(HEAD)>"Role"</th>
                            </tr>
                        </thead>
                        <tbody>
                            for member in &rows {
                                <tr>
                                    <td class=(CELL)>(member.name.as_str())</td>
                                    <td class=(format!("{CELL} text-soft"))>(member.email.as_str())</td>
                                    <td class=(format!("{CELL} text-soft"))>(if member.admin { "Admin" } else { "Member" })</td>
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

#[derive(Deserialize)]
struct InviteForm {
    email: String,
}

/// Only a verified Admin may invite; anyone else gets 403.
#[route(POST "/members/invite")]
async fn invite(cx: &Cx, Form(input): Form<InviteForm>) -> Result<SeeOther> {
    let user = gate::signed_in(cx).await?;
    if !user.admin || !user.verified || user.is_demo() {
        return Err(forbidden().into());
    }
    if rate_limit::check(rate_limit::Action::Invite, &user.id.to_string()).is_err() {
        return Ok(see_other("/members?invite=limited"));
    }
    let Ok((to, token)) = new_invite(user.workspace, &input.email).await? else {
        return Ok(see_other("/members?invite=invalid"));
    };
    let url = emailed_link("/invite", &token);
    // The inviter's name is theirs to choose; the address it went from is what vouches for it.
    let text = format!(
        "{} ({}) invited you to their Workspace in CRMS. Open this link to join:\n\n{url}\n\n\
         It works once and expires in 7 days. If you don't know them, ignore this email.",
        user.name, user.email
    );
    Ok(
        match email::send(to, "You're invited to CRMS", text).await {
            Ok(()) => see_other("/members?invite=sent"),
            Err(e) => {
                println!("invite not sent: {e}");
                see_other("/members?invite=failed")
            }
        },
    )
}

#[query_params(error = bad_request)]
struct InviteQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
struct AcceptForm {
    token: String,
}

/// Only shows a button: mail scanners open links, and must not use one up. A signed-out visitor
/// signs in or up first and comes back here.
#[page("/invite", with(Metadata::new().title("Join a Workspace · CRMS")))]
async fn invite_page(cx: &Cx) -> Result<impl View> {
    let Some(token) = query_params::<InviteQuery>(cx)?.token.clone() else {
        return Err(see_other("/").into());
    };
    if gate::signed_in(cx).await?.is_demo() {
        // The Demo User can't join anything; they sign in as themselves.
        let here = request::uri(cx)
            .path_and_query()
            .map_or("/", |p| p.as_str());
        return Err(see_other(format!("/sign-in?next={}", encode(here))).into());
    }
    let workspace = invited_to(&token).await?;
    Ok(view! { accept_form(token: token, workspace: workspace) })
}

#[page(POST "/invite", with(Metadata::new().title("Join a Workspace · CRMS")))]
async fn accept(cx: &Cx, Form(input): Form<AcceptForm>) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    let Some(hash) = session::token_hash(cx).await? else {
        return Err(see_other(gate::WELCOME).into());
    };
    if accept_invite(&input.token, user.id, &hash[..])
        .await?
        .is_some()
    {
        return Err(see_other("/").into());
    }
    Ok(view! { accept_form(token: input.token, workspace: None) })
}

#[component]
async fn accept_form(cx: &Cx, token: String, workspace: Option<String>) -> Result<impl View> {
    let error = workspace
        .is_none()
        .then_some("This invite has expired or was already used. Ask an Admin for a new one.");
    Ok(view! {
        auth_card(
            title: "Join a Workspace",
            subtitle: "You'll join as a Member and see all of its Companies.",
            action: "/invite".to_owned(),
            error: error,
            submit: "Join Workspace",
            other: ("Not now?", "Go to CRMS", "/".to_owned()),
            <input type="hidden" name="token" value=(token)>
            if let Some(name) = workspace {
                <p class="lead-style font-medium wrap-anywhere">(name)</p>
            }
        )
    })
}
