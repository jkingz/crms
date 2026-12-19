//! `/sign-up`: name, email and password create a User and sign them in (#43).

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
        rate_limit, verify_email,
    },
    features::users,
};

#[query_params(error = bad_request)]
struct SignUpQuery {
    /// Where to go after signing up, such as an invite; checked by [`auth::safe_next`].
    next: Option<String>,
}

#[derive(Deserialize)]
struct SignUpForm {
    name: String,
    email: String,
    password: String,
    next: Option<String>,
}

#[page(with(Metadata::new().title("Sign up · CRMS")))]
async fn sign_up(cx: &Cx) -> Result<impl View> {
    // The Demo User may sign up or sign in as themselves; that replaces the demo session.
    if gate::current_user(cx).await?.is_some_and(|u| !u.is_demo()) {
        return Err(see_other("/").into());
    }
    let next = query_params::<SignUpQuery>(cx)?.next.clone();
    Ok(view! { sign_up_form(name: String::new(), email: String::new(), next: next, error: None) })
}

#[page(POST, with(Metadata::new().title("Sign up · CRMS")))]
async fn create_user(cx: &Cx, Form(input): Form<SignUpForm>) -> Result<impl View> {
    let error = if rate_limit::check(rate_limit::Action::SignUp, &rate_limit::client(cx)).is_err() {
        rate_limit::MESSAGE
    } else {
        match users::sign_up(&input.name, &input.email, &input.password).await? {
            Ok(user_id) => {
                auth::begin_session(cx, user_id).await?;
                let sent = verify_email::send_link(user_id).await;
                let next = auth::safe_next(input.next.as_deref());
                return Err(see_other(verify_email::after_sending(sent, next)).into());
            }
            // The password is never sent back.
            Err(message) => message,
        }
    };
    Ok(
        view! { sign_up_form(name: input.name, email: input.email, next: input.next, error: Some(error)) },
    )
}

#[component]
async fn sign_up_form(
    cx: &Cx,
    name: String,
    email: String,
    next: Option<String>,
    error: Option<&'static str>,
) -> Result<impl View> {
    Ok(view! {
        auth_card(
            title: "Sign up for CRMS",
            subtitle: "Track every Company in your pipeline. Free while CRMS is in preview.",
            action: "/sign-up".to_owned(),
            error: error,
            submit: "Sign up",
            other: ("Already signed up?", "Sign in", "/sign-in".to_owned()),
            if let Some(next) = next {
                <input type="hidden" name="next" value=(next)>
            }
            field(id: "sign-up-name", label: "Name",
                <input id="sign-up-name" name="name" required="required" maxlength="80" autocomplete="name" value=(name) class=(INPUT)>
            )
            field(id: "sign-up-email", label: "Email",
                <input id="sign-up-email" name="email" type="email" required="required" maxlength="254" autocomplete="email" value=(email) class=(INPUT)>
            )
            field(id: "sign-up-password", label: "Password",
                <input id="sign-up-password" name="password" type="password" required="required" minlength="8" maxlength="1024" autocomplete="new-password" aria-describedby="sign-up-password-hint" class=(INPUT)>
                <span id="sign-up-password-hint" class="caption-style text-subtle">"At least 8 characters."</span>
            )
            <p class="caption-style text-soft leading-[1.4]">
                "By signing up you agree to the "
                <a href="/terms" class="text-foreground underline-offset-2 hover:underline">"Terms"</a>
                " and the "
                <a href="/privacy" class="text-foreground underline-offset-2 hover:underline">"Privacy policy"</a>
                "."
            </p>
        )
    })
}
