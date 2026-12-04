//! Light and dark mode. Every colour token is `light-dark()`, so the system setting decides
//! until the user picks; the pick lives in the `theme` cookie and the server puts it on `<html>`,
//! so the first paint already has it.

use topcoat::{
    Result,
    context::Cx,
    cookie::{Cookies, cookies},
    icon::icon,
    view::{View, attributes, component, view},
};

use crate::{app::button, icons};

/// The class for `<html>`: the picked theme, or none to follow the system.
pub fn html_class(cx: &Cx) -> &'static str {
    match cookies(cx).get("theme").as_ref().map(|c| c.value()) {
        Some("light") => "light",
        Some("dark") => "dark",
        _ => "",
    }
}

/// Flips the theme shown now and remembers it for a year, without a round trip.
const FLIP: &str = "const d = document.documentElement; const dark = d.classList.contains('dark') || (!d.classList.contains('light') && matchMedia('(prefers-color-scheme: dark)').matches); const next = dark ? 'light' : 'dark'; d.classList.remove('light', 'dark'); d.classList.add(next); document.cookie = 'theme=' + next + '; path=/; max-age=31536000; samesite=lax'";

#[component]
pub async fn theme_toggle(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <button
            type="button"
            aria-label="Switch between light and dark mode"
            title="Switch between light and dark mode"
            onclick=(FLIP)
            class=(button::secondary_icon())
        >
            icon(data: icons::CONTRAST, attrs: attributes! { aria-hidden="true" class="size-3.5" })
        </button>
    })
}
