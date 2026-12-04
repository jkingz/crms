//! `/sign-up`: name, email and password create a User and sign them in (#43).

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    router::{content::Form, error::see_other, page},
    session,
    view::{Child, View, attributes, component, view},
};

use crate::{
    app::{button, gate, new_company::INPUT, theme::theme_toggle},
    features::users,
    icons,
};

#[derive(Deserialize)]
struct SignUpForm {
    name: String,
    email: String,
    password: String,
}

#[page]
async fn sign_up(cx: &Cx) -> Result<impl View> {
    if gate::current_user(cx).await?.is_some() {
        return Err(see_other("/").into());
    }
    Ok(view! { sign_up_form(name: String::new(), email: String::new(), error: None) })
}

#[page(POST)]
async fn create_user(cx: &Cx, Form(input): Form<SignUpForm>) -> Result<impl View> {
    match users::sign_up(&input.name, &input.email, &input.password).await? {
        Ok(user_id) => {
            let started = session::start(cx).await?;
            users::start_session(user_id, &started.token_hash[..], started.expires_at).await?;
            Err(see_other("/").into())
        }
        // The password is never sent back.
        Err(message) => {
            Ok(view! { sign_up_form(name: input.name, email: input.email, error: Some(message)) })
        }
    }
}

#[component]
async fn sign_up_form(
    cx: &Cx,
    name: String,
    email: String,
    error: Option<&'static str>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex min-h-dvh flex-col">
            <header class="flex shrink-0 items-center justify-between gap-2 px-4 py-[14px] sm:px-6">
                <a href=(gate::WELCOME) class="flex items-center gap-2 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring/60">
                    icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                    <span class="lead-style font-medium">"CRMS"</span>
                </a>
                theme_toggle()
            </header>
            <main class="flex flex-1 items-start justify-center px-4 pt-[12dvh] pb-12">
                <form
                    method="post"
                    action="/sign-up"
                    class="border-line-strong bg-popover shadow-overlay flex w-full max-w-[400px] flex-col gap-5 rounded-xl border p-6"
                >
                    <div class="flex flex-col gap-2">
                        <h1 class="h2-style">"Sign up for CRMS"</h1>
                        <p class="caption-style text-soft leading-[1.4]">"Track every Company in your pipeline. Free while CRMS is in preview."</p>
                    </div>
                    if let Some(message) = error {
                        <p role="alert" class="caption-style border-danger/40 text-danger rounded-lg border px-3 py-2.5">(message)</p>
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
                    <button type="submit" class=(format!("{} h-9 w-full text-[14px]", button::primary_sm()))>"Sign up"</button>
                    <p class="caption-style text-soft text-center">
                        "Already signed up? "
                        <a href="/sign-in" class="text-foreground underline-offset-2 hover:underline">"Sign in"</a>
                    </p>
                </form>
            </main>
        </div>
    })
}

#[component]
async fn field(
    cx: &Cx,
    id: &'static str,
    label: &'static str,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex flex-col gap-2">
            <label for=(id) class="caption-style text-soft select-none">(label)</label>
            (child)
        </div>
    })
}
