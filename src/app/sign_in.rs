//! `/sign-in`: email and password open a session, then the page the visitor asked for (#44).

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
        gate,
        new_company::INPUT,
        rate_limit,
    },
    features::{companies::encode, users},
};

#[query_params(error = bad_request)]
struct SignInQuery {
    /// Where to go after signing in; checked by [`auth::safe_next`].
    next: Option<String>,
}

#[derive(Deserialize)]
struct SignInForm {
    email: String,
    password: String,
    next: Option<String>,
}

#[page(with(Metadata::new().title("Sign in · CRMS")))]
async fn sign_in(cx: &Cx) -> Result<impl View> {
    let next = query_params::<SignInQuery>(cx)?.next.clone();
    // The Demo User may sign up or sign in as themselves; that replaces the demo session.
    if gate::current_user(cx).await?.is_some_and(|u| !u.is_demo()) {
        return Err(see_other(auth::safe_next(next.as_deref())).into());
    }
    Ok(view! { sign_in_form(email: String::new(), next: next, error: None) })
}

#[page(POST, with(Metadata::new().title("Sign in · CRMS")))]
async fn open_session(cx: &Cx, Form(input): Form<SignInForm>) -> Result<impl View> {
    // Counted before the password hash runs, so a flood of guesses costs no CPU.
    let error = if rate_limit::check_sign_in(cx, &input.email).is_err() {
        rate_limit::MESSAGE
    } else {
        match users::sign_in(&input.email, &input.password).await? {
            Some(user_id) => {
                auth::begin_session(cx, user_id).await?;
                return Err(see_other(auth::safe_next(input.next.as_deref())).into());
            }
            // One message for a wrong email or a wrong password, so neither is confirmed.
            None => "That email and password don't match a User.",
        }
    };
    Ok(view! { sign_in_form(email: input.email, next: input.next, error: Some(error)) })
}

#[component]
async fn sign_in_form(
    cx: &Cx,
    email: String,
    next: Option<String>,
    error: Option<&'static str>,
) -> Result<impl View> {
    // Signing up instead goes on to the same page, such as an invite.
    let sign_up = next.as_deref().map_or_else(
        || "/sign-up".to_owned(),
        |n| format!("/sign-up?next={}", encode(n)),
    );
    Ok(view! {
        auth_card(
            title: "Sign in to CRMS",
            subtitle: "Welcome back. Your pipeline is where you left it.",
            action: "/sign-in".to_owned(),
            error: error,
            submit: "Sign in",
            other: ("New to CRMS?", "Sign up", sign_up),
            if let Some(next) = next {
                <input type="hidden" name="next" value=(next)>
            }
            field(id: "sign-in-email", label: "Email",
                <input id="sign-in-email" name="email" type="email" required="required" maxlength="254" autocomplete="email" value=(email) class=(INPUT)>
            )
            field(id: "sign-in-password", label: "Password",
                <input id="sign-in-password" name="password" type="password" required="required" maxlength="1024" autocomplete="current-password" class=(INPUT)>
                <a href="/forgot-password" class="caption-style text-soft hover:text-foreground self-start underline-offset-2 hover:underline">"Forgot password?"</a>
            )
        )
    })
}
