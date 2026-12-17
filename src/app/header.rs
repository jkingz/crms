//! The page header: title, tabs, search, Notifications and the Current User.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    runtime::{link_attrs, prefetch_mode},
    view::{View, attributes, component, view},
};

use crate::{
    app::{button, notifications::notifications, theme::theme_toggle, verify_email},
    features::{companies::Filters, users::User},
    icons,
};

/// (label, page) for each tab.
const TABS: [(&str, Option<&str>); 3] = [
    ("Companies", Some("/")),
    ("Deals", Some("/deals")),
    ("Forecast", Some("/forecast")),
];

#[component]
pub async fn companies_header(
    cx: &Cx,
    /// The Current User's profile.
    profile: String,
    user: User,
    filters: Filters,
    /// The page's heading.
    title: &'static str,
    /// The selected tab, an index into `TABS`.
    tab: usize,
) -> Result<impl View> {
    Ok(view! {
        <header class="shrink-0">
            if !user.verified && !user.is_demo() {
                verify_email::banner(email: user.email.clone())
            }
            <div class="flex items-center justify-between gap-2 px-4 py-[14px]">
                <div class="flex min-w-0 items-center gap-2">
                    // Below lg the sidebar slides in over the page (assets/shell.ts).
                    <button
                        type="button"
                        aria-label="Open navigation"
                        aria-controls="sidebar"
                        aria-expanded="false"
                        onclick="crmsNavOpen(this)"
                        class=(format!("{} lg:hidden", button::secondary_icon()))
                    >
                        icon(data: icons::MENU, attrs: attributes! { aria-hidden="true" class="size-3.5" })
                    </button>
                    // From lg up, only while the sidebar is hidden: brings it back.
                    <button
                        type="button"
                        data-nav-show="true"
                        aria-label="Show sidebar"
                        aria-controls="sidebar"
                        aria-expanded="false"
                        onclick="crmsNavToggle()"
                        class=(format!("{} max-lg:hidden [:root:not(.nav-closed)_&]:hidden", button::secondary_icon()))
                    >
                        icon(data: icons::PANEL_LEFT_OPEN, attrs: attributes! { aria-hidden="true" class="size-3.5" })
                    </button>
                    <h1 class="truncate">(title)</h1>
                    <span class="caption-style bg-muted inline-flex shrink-0 items-center gap-0.5 rounded-full border border-(--tag-neutral-border) py-[3px] pr-[5px] pl-[3px]">
                        icon(data: icons::ACTIVE_DOT, attrs: attributes! { aria-hidden="true" class="size-3" })
                        "Active"
                    </span>
                </div>

                <div class="flex shrink-0 items-center gap-2">
                    theme_toggle()
                    <button
                        type="button"
                        aria-label="Search"
                        commandfor="command-palette"
                        command="show-modal"
                        aria-keyshortcuts="Meta+K Control+K"
                        class=(button::secondary_icon())
                    >
                        icon(data: icons::SEARCH, attrs: attributes! { aria-hidden="true" class="size-3.5" })
                    </button>
                    notifications(user: &user, filters: filters)
                    <a
                        (link_attrs(cx, profile, prefetch_mode(cx)))
                        aria-label=(format!("Open profile for {}", user.name))
                        class=(format!("{} caption-style h-[30px] gap-1.5 py-[5px] pr-[7px] pl-[5px] font-normal", button::secondary()))
                    >
                        <span
                            aria-hidden="true"
                            class="text-soft flex size-5 shrink-0 items-center justify-center rounded-full bg-(--avatar-bg) text-[11px] font-medium outline-1 -outline-offset-1 outline-ink/10"
                        >(user.initial())</span>
                        <span class="hidden sm:inline">(user.name.as_str())</span>
                    </a>
                </div>
            </div>

            <div role="tablist" class="border-border flex items-center gap-4 border-b px-4">
                for (i, (label, href)) in TABS.into_iter().enumerate() {
                    if let Some(href) = href {
                        <a
                            (link_attrs(cx, href.to_owned(), prefetch_mode(cx)))
                            role="tab"
                            aria-selected=(if i == tab { "true" } else { "false" })
                            class=(TAB)
                        >
                            tab_label(label: label)
                        </a>
                    } else {
                        <button type="button" role="tab" aria-selected="false" class=(TAB)>
                            tab_label(label: label)
                        </button>
                    }
                }
            </div>
        </header>
    })
}

const TAB: &str = "group caption-style text-subtle hover:text-soft focus-visible:text-foreground aria-selected:border-foreground aria-selected:text-foreground -mb-px grid cursor-pointer border-b border-transparent py-4 text-center transition-[color,border-color] duration-150 ease-power3-out outline-none select-none";

/// The label twice: the hidden bold copy keeps the width steady when selected.
#[component]
async fn tab_label(cx: &Cx, label: &'static str) -> Result<impl View> {
    Ok(view! {
        <span aria-hidden="true" class="invisible col-start-1 row-start-1 font-medium">(label)</span>
        <span class="col-start-1 row-start-1 group-aria-selected:font-medium">(label)</span>
    })
}
