//! `/forgot-password` emails a reset link; `/reset-password` is the page it opens (#127).

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{content::Form, error::see_other, page, query_params},
    view::{View, component, view},
};

use crate::{
    app::{
        auth::{self, auth_card, field},
        new_company::INPUT,
        rate_limit,
    },
    features::{email, users},
};

#[derive(Deserialize)]
struct ForgotForm {
    email: String,
}

#[page("/forgot-password", with(Metadata::new().title("Reset your password · CRMS")))]
async fn forgot_password(cx: &Cx) -> Result<impl View> {
    Ok(view! { forgot_form(email: String::new(), sent: false, error: None) })
}

/// Answers the same whether or not the email has a User, and as fast: the lookup and the email
/// run after the answer.
#[page(POST "/forgot-password", with(Metadata::new().title("Reset your password · CRMS")))]
async fn ask_for_link(cx: &Cx, Form(input): Form<ForgotForm>) -> Result<impl View> {
    let error = rate_limit::check_password_reset(cx, &input.email)
        .err()
        .map(|_| rate_limit::MESSAGE);
    if error.is_none() {
        let email = input.email.clone();
        tokio::spawn(async move {
            if let Err(e) = send_link(&email).await {
                println!("password reset email not sent: {e}");
            }
        });
    }
    Ok(view! { forgot_form(email: input.email, sent: error.is_none(), error: error) })
}

async fn send_link(email: &str) -> Result<()> {
    let Some((to, token)) = users::new_password_reset(email).await? else {
        return Ok(());
    };
    let url = auth::emailed_link("/reset-password", &token);
    let text = format!(
        "Open this link to set a new password for CRMS:\n\n{url}\n\n\
         It works once and expires in 1 hour. If you didn't ask for it, ignore this email: \
         your password stays the same."
    );
    email::send(to, "Reset your CRMS password", text).await
}

#[component]
async fn forgot_form(
    cx: &Cx,
    email: String,
    sent: bool,
    error: Option<&'static str>,
) -> Result<impl View> {
    let (title, subtitle, submit) = if sent {
        (
            "Check your email",
            "If a User has this email, we sent a link to set a new password. It expires in 1 hour.",
            "Send new link",
        )
    } else {
        (
            "Reset your password",
            "We'll email you a link to set a new one.",
            "Send link",
        )
    };
    Ok(view! {
        auth_card(
            title: title,
            subtitle: subtitle,
            action: "/forgot-password".to_owned(),
            error: error,
            submit: submit,
            other: ("Remembered it?", "Sign in", "/sign-in".to_owned()),
            field(id: "forgot-email", label: "Email",
                <input id="forgot-email" name="email" type="email" required="required" maxlength="254" autocomplete="email" value=(email) class=(INPUT)>
            )
        )
    })
}

#[query_params(error = bad_request)]
struct LinkQuery {
    token: Option<String>,
}

#[derive(Deserialize)]
struct ResetForm {
    token: String,
    password: String,
}

#[page("/reset-password", with(Metadata::new().title("Set a new password · CRMS")))]
async fn reset_password(cx: &Cx) -> Result<impl View> {
    let Some(token) = query_params::<LinkQuery>(cx)?.token.clone() else {
        return Err(see_other("/forgot-password").into());
    };
    Ok(view! { reset_form(token: token, error: None) })
}

#[page(POST "/reset-password", with(Metadata::new().title("Set a new password · CRMS")))]
async fn set_password(cx: &Cx, Form(input): Form<ResetForm>) -> Result<impl View> {
    match users::reset_password(&input.token, &input.password).await? {
        Ok(user_id) => {
            auth::begin_session(cx, user_id).await?;
            Err(see_other("/").into())
        }
        Err(message) => Ok(view! { reset_form(token: input.token, error: Some(message)) }),
    }
}

#[component]
async fn reset_form(cx: &Cx, token: String, error: Option<&'static str>) -> Result<impl View> {
    Ok(view! {
        auth_card(
            title: "Set a new password",
            subtitle: "This signs you out everywhere else.",
            action: "/reset-password".to_owned(),
            error: error,
            submit: "Set password",
            other: ("Link expired?", "Send a new one", "/forgot-password".to_owned()),
            <input type="hidden" name="token" value=(token)>
            field(id: "reset-password", label: "New password",
                <input id="reset-password" name="password" type="password" required="required" minlength="8" maxlength="1024" autocomplete="new-password" aria-describedby="reset-password-hint" class=(INPUT)>
                <span id="reset-password-hint" class="caption-style text-subtle">"At least 8 characters."</span>
            )
        )
    })
}
