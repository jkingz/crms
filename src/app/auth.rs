//! What the sign-up and sign-in pages share: the card they sit in, a labelled field, starting a
//! session, and where to go next.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    session,
    view::{Child, View, attributes, component, view},
};

use crate::{
    app::{button, gate, theme::theme_toggle},
    features::{companies::encode, public_url, users},
    icons,
};

/// Starts a session for the User and records it.
pub async fn begin_session(cx: &Cx, user_id: i64) -> Result<()> {
    let started = session::start(cx).await?;
    users::start_session(user_id, &started.token_hash[..], started.expires_at).await?;
    Ok(())
}

/// The absolute link to `path` an email carries a one-time token in. Built on the configured
/// address, not the request's Host, which a visitor controls.
pub fn emailed_link(path: &str, token: &str) -> String {
    format!(
        "{}{path}?token={}",
        public_url().trim_end_matches('/'),
        encode(token)
    )
}

/// `next` if it is a path on this site, else the Companies page: never an open redirect.
pub fn safe_next(next: Option<&str>) -> &str {
    match next {
        Some(path)
            if path.starts_with('/')
                && !path.starts_with("//")
                && !path.contains(['\\', '\r', '\n']) =>
        {
            path
        }
        _ => "/",
    }
}

/// A centred form card under the logo, for signing up and signing in.
#[component]
pub async fn auth_card(
    cx: &Cx,
    title: &'static str,
    subtitle: &'static str,
    action: String,
    error: Option<&'static str>,
    submit: &'static str,
    /// The line under the button, linking to the other form: (text, link label, href).
    other: (&'static str, &'static str, String),
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex min-h-dvh flex-col">
            <header class="flex shrink-0 items-center justify-between gap-2 px-4 py-[14px] sm:px-6">
                <a href=(gate::WELCOME) class="flex items-center gap-2 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                    <span class="lead-style font-medium">"CRMS"</span>
                </a>
                theme_toggle()
            </header>
            <main class="flex flex-1 items-start justify-center px-4 pt-[12dvh] pb-12">
                <form
                    method="post"
                    action=(action)
                    class="border-line-strong bg-popover shadow-overlay flex w-full max-w-[400px] flex-col gap-5 rounded-xl border p-6"
                >
                    <div class="flex flex-col gap-2">
                        <h1 class="h2-style">(title)</h1>
                        <p class="caption-style text-soft leading-[1.4]">(subtitle)</p>
                    </div>
                    if let Some(message) = error {
                        <p role="alert" class="caption-style border-danger/40 text-danger rounded-lg border px-3 py-2.5">(message)</p>
                    }
                    (child)
                    <button type="submit" data-busy="true" class=(format!("{} w-full", button::primary_lg()))>(submit)</button>
                    <p class="caption-style text-soft text-center">
                        (other.0) " "
                        <a href=(other.2) class="text-foreground underline-offset-2 hover:underline">(other.1)</a>
                    </p>
                </form>
            </main>
        </div>
    })
}

/// A label over its control.
#[component]
pub async fn field(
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

#[cfg(test)]
mod tests {
    use super::safe_next;

    #[test]
    fn next_stays_on_this_site() {
        assert_eq!(safe_next(Some("/?company=apple")), "/?company=apple");
        assert_eq!(safe_next(Some("/companies.csv")), "/companies.csv");
        for bad in [
            "https://evil.example",
            "//evil.example",
            "/\\evil.example",
            "evil",
            "",
            "/a\r\nSet-Cookie: x",
        ] {
            assert_eq!(safe_next(Some(bad)), "/", "{bad:?}");
        }
        assert_eq!(safe_next(None), "/");
    }
}
