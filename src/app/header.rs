//! The page header, laid out like crmx's `components/companies/header`.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    runtime::{Signal, link_attrs, prefetch_mode},
    view::{View, attributes, component, view},
};

use crate::{app::button, features::companies::CURRENT_USER, icons};

// shortcut: the tabs are static with Companies selected; crmx's other tabs show no content either.
const TABS: [&str; 3] = ["Companies", "Deals", "Forecast"];

#[component]
pub async fn companies_header(
    cx: &Cx,
    nav_open: &Signal<bool>,
    /// The Current User's profile.
    profile: String,
) -> Result<impl View> {
    Ok(view! {
        <header class="shrink-0">
            <div class="flex items-center justify-between gap-2 px-4 py-[14px]">
                <div class="flex min-w-0 items-center gap-2">
                    <button
                        type="button"
                        aria-label="Open navigation"
                        @click=$(|_e| nav_open.set(true))
                        class=(format!("{} lg:hidden", button::secondary_icon()))
                    >
                        icon(data: icons::MENU, attrs: attributes! { aria-hidden="true" class="size-3.5" })
                    </button>
                    <h1 class="truncate">"Companies"</h1>
                    <span class="caption-style bg-muted inline-flex shrink-0 items-center gap-0.5 rounded-full border border-(--tag-neutral-border) py-[3px] pr-[5px] pl-[3px]">
                        icon(data: icons::ACTIVE_DOT, attrs: attributes! { aria-hidden="true" class="size-3" })
                        "Active"
                    </span>
                </div>

                <div class="flex shrink-0 items-center gap-2">
                    // The notifications popover (#11) wires up the bell.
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
                    <button type="button" aria-label="Notifications" class=(button::secondary_icon())>
                        icon(data: icons::BELL, attrs: attributes! { aria-hidden="true" class="size-3.5" })
                    </button>
                    <a
                        (link_attrs(cx, profile, prefetch_mode(cx)))
                        aria-label=(format!("Open profile for {}", CURRENT_USER.name))
                        class=(format!("{} caption-style h-[30px] gap-1.5 py-[5px] pr-[7px] pl-[5px] font-normal", button::secondary()))
                    >
                        <img
                            src=(CURRENT_USER.avatar)
                            alt=""
                            class="size-5 shrink-0 rounded-full bg-(--avatar-bg) outline-1 -outline-offset-1 outline-white/10"
                        >
                        <span class="hidden sm:inline">(CURRENT_USER.name)</span>
                    </a>
                </div>
            </div>

            <div role="tablist" class="border-border flex items-center gap-4 border-b px-4">
                for (i, label) in TABS.into_iter().enumerate() {
                    <button
                        type="button"
                        role="tab"
                        aria-selected=(if i == 0 { "true" } else { "false" })
                        class="group caption-style text-subtle hover:text-soft focus-visible:text-foreground aria-selected:border-foreground aria-selected:text-foreground -mb-px grid cursor-pointer border-b border-transparent py-4 text-center transition-[color,border-color] duration-150 ease-power3-out outline-none select-none"
                    >
                        <span aria-hidden="true" class="invisible col-start-1 row-start-1 font-medium">(label)</span>
                        <span class="col-start-1 row-start-1 group-aria-selected:font-medium">(label)</span>
                    </button>
                }
            </div>
        </header>
    })
}
