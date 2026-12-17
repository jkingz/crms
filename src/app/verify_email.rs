//! `/verify-email`: the page a verify link opens, and the banner that offers a new link (#126).

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{
        content::Form,
        error::{SeeOther, forbidden, see_other},
        page, query_params, route,
    },
    view::{View, component, view},
};

use crate::{
    app::{auth::auth_card, button, gate, public_url, rate_limit},
    features::{companies::encode, email, users},
};

/// Emails the User a new verify link.
pub async fn send_link(user_id: i64) -> Result<()> {
    let (to, token) = users::new_verification(user_id).await?;
    // The configured address, not the request's Host, which a visitor controls.
    let url = format!(
        "{}/verify-email?token={}",
        public_url().trim_end_matches('/'),
        encode(&token)
    );
    // No name in the text: anyone can sign up with any name and someone else's address.
    let text = format!(
        "Open this link to verify your email for CRMS:\n\n{url}\n\n\
         It works once and expires in 24 hours. If you didn't sign up for CRMS, ignore this email."
    );
    email::send(to, "Verify your email for CRMS", text).await
}

#[query_params(error = bad_request)]
struct LinkQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
struct VerifyForm {
    token: String,
}

/// Only shows a button: mail scanners open links, and must not use one up.
#[page(with(Metadata::new().title("Verify your email · CRMS")))]
async fn verify_email(cx: &Cx) -> Result<impl View> {
    let Some(token) = query_params::<LinkQuery>(cx)?.token.clone() else {
        return Err(see_other("/").into());
    };
    Ok(view! { verify_form(token: token, error: None) })
}

#[page(POST, with(Metadata::new().title("Verify your email · CRMS")))]
async fn use_link(cx: &Cx, Form(input): Form<VerifyForm>) -> Result<impl View> {
    if users::verify_email(&input.token).await? {
        // Sends a signed-in User on to the Companies page.
        return Err(see_other("/sign-in").into());
    }
    Ok(view! {
        verify_form(
            token: input.token,
            error: Some("This link has expired or was already used. Sign in to send a new one."),
        )
    })
}

#[component]
async fn verify_form(cx: &Cx, token: String, error: Option<&'static str>) -> Result<impl View> {
    Ok(view! {
        auth_card(
            title: "Verify your email",
            subtitle: "Confirm that this address is yours.",
            action: "/verify-email".to_owned(),
            error: error,
            submit: "Verify email",
            other: ("Already verified?", "Sign in", "/sign-in".to_owned()),
            <input type="hidden" name="token" value=(token)>
        )
    })
}

#[route(POST "/verify-email/resend")]
async fn resend(cx: &Cx) -> Result<SeeOther> {
    let user = gate::signed_in(cx).await?;
    // The Demo User has no inbox.
    if user.is_demo() {
        return Err(forbidden().into());
    }
    if user.verified {
        return Ok(see_other("/"));
    }
    if rate_limit::check(rate_limit::Action::VerifyEmail, &user.id.to_string()).is_err() {
        return Ok(see_other("/?verify=limited"));
    }
    Ok(see_other(after_sending(
        send_link(user.id).await,
        "/?verify=sent",
    )))
}

/// `sent`, or the page whose banner says the email failed. The User is signed in either way and
/// can send another.
pub fn after_sending(result: Result<()>, sent: &'static str) -> &'static str {
    match result {
        Ok(()) => sent,
        Err(e) => {
            println!("verify email not sent: {e}");
            "/?verify=failed"
        }
    }
}

#[query_params(error = bad_request)]
struct BannerQuery {
    /// How sending a link went: `sent`, `limited` or `failed`.
    verify: Option<String>,
}

/// Above the page header until the User verifies their email.
#[component]
pub async fn banner(cx: &Cx, email: String) -> Result<impl View> {
    let message = match query_params::<BannerQuery>(cx)?.verify.as_deref() {
        Some("sent") => format!("We sent a new link to {email}."),
        Some("limited") => rate_limit::MESSAGE.to_owned(),
        Some("failed") => format!("We couldn't email {email}. Try again later."),
        _ => format!("Verify your email: open the link we sent to {email}."),
    };
    Ok(view! {
        <div class="border-border bg-card flex items-center justify-between gap-4 border-b px-4 py-2">
            <p role="status" class="caption-style min-w-0 leading-[1.4] wrap-anywhere">(message)</p>
            <form method="post" action="/verify-email/resend" class="shrink-0">
                <button type="submit" class=(button::secondary_sm())>"Send new link"</button>
            </form>
        </div>
    })
}
