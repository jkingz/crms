//! The sidebar. At `lg` and up it sits beside the page, and the header's button hides it (the
//! `nav` cookie); below that it is a sheet the header's menu button slides in (assets/shell.ts).

use topcoat::{
    Result,
    context::Cx,
    cookie::{Cookies, cookies},
    icon::{IconData, icon},
    session,
    view::{View, attributes, component, view},
};

use crate::{
    app::button,
    features::{
        companies::{Filters, Team, company_count},
        contacts::contact_count,
        db::WorkspaceId,
        deals::open_deal_count,
        members::workspaces,
    },
    icons,
};

/// The Demo Workspace counts 223 Companies beyond its own.
const BASE_COMPANY_COUNT: usize = 223;

/// (icon, label, page) for each main nav item; the label doubles as the page's title.
const MAIN: [(IconData, &str, &str); 5] = [
    (icons::CLIPBOARD, "Deals Board", "/deals"),
    (icons::BAR_CHART, "Forecast", "/forecast"),
    (icons::LIST, "Activities", "/activities"),
    (icons::BOOK_CLOSED, "Contacts", "/contacts"),
    (icons::USERS, "Members", "/members"),
];

/// Each Team's icon, in [`Team::ALL`] order.
const TEAM_ICONS: [IconData; 3] = [icons::TARGET_05, icons::TARGET_03, icons::USERS];

/// Whether the User hid the sidebar from `lg` up.
pub fn closed(cx: &Cx) -> bool {
    cookies(cx)
        .get("nav")
        .is_some_and(|c| c.value() == "closed")
}

/// The class for `<html>` that hides the sidebar from `lg` up, so the first paint is right.
pub fn html_class(cx: &Cx) -> &'static str {
    if closed(cx) { "nav-closed" } else { "" }
}

#[component]
pub async fn sidebar(
    cx: &Cx,
    filters: Filters,
    /// The current page's title, to mark its item.
    current: &'static str,
    /// The Current User's Workspace, whose Companies are counted.
    workspace: WorkspaceId,
    demo: bool,
) -> Result<impl View> {
    let on_companies = current == "Companies";
    let workspaces = match session::token_hash(cx).await? {
        Some(hash) => workspaces(&hash[..]).await?,
        None => Vec::new(),
    };
    let company_count = company_count(workspace).await? + if demo { BASE_COMPANY_COUNT } else { 0 };
    Ok(view! {
        <aside
            id="sidebar"
            class="peer lg:in-[.nav-closed]:hidden border-sidebar-border bg-sidebar fixed inset-y-0 left-0 z-50 flex w-[254px] max-w-[85vw] flex-col border-r transition-[translate,visibility] duration-300 ease-power3-out max-lg:invisible max-lg:-translate-x-full max-lg:data-open:visible max-lg:data-open:translate-x-0 lg:relative lg:z-auto lg:w-(--sidebar-width) lg:max-w-none lg:shrink-0"
        >
            <div class="border-sidebar-border bg-sidebar-accent flex shrink-0 items-center gap-2 border-b p-3">
                icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                <div class="flex min-w-0 flex-col gap-1">
                    <span class="lead-style block truncate font-medium tracking-[-0.01em]">"Sales CRM"</span>
                    <span class="caption-style text-subtle block truncate">"Company pipeline"</span>
                </div>
                // From lg up: hides the sidebar; the header's open button brings it back (assets/shell.ts).
                <button
                    type="button"
                    data-nav-hide="true"
                    aria-label="Hide sidebar"
                    aria-controls="sidebar"
                    aria-expanded="true"
                    onclick="crmsNavToggle()"
                    class=(format!("{} ml-auto max-lg:hidden", button::ghost_icon_sm()))
                >
                    icon(data: icons::PANEL_LEFT_CLOSE, attrs: attributes! { aria-hidden="true" class="text-icon size-3.5" })
                </button>
            </div>

            <nav aria-label="Primary" class="min-h-0 flex-1 overflow-y-auto">
                <div class="border-sidebar-border flex flex-col gap-1 border-b p-3">
                    <ul class="flex flex-col">
                        nav_item(
                            data: icons::BUILDING,
                            label: "Companies",
                            count: Some(company_count),
                            href: Some("/".to_owned()),
                            active: on_companies && filters.team.is_none(),
                            quiet: false,
                        )
                        for (data, label, href) in MAIN {
                            nav_item(data: data, label: label, count: match label { "Deals Board" => Some(open_deal_count(workspace).await?), "Contacts" => Some(contact_count(workspace).await?), _ => None }, href: Some(href.to_owned()), active: current == label, quiet: false)
                        }
                        if super::intake::is_intake(workspace) {
                            nav_item(data: icons::PHONE_CALL, label: "Intake", count: None, href: Some("/intake".to_owned()), active: current == "Intake", quiet: false)
                        }
                    </ul>
                </div>
                <div class="flex flex-col gap-1 p-3">
                    <span class="eyebrow-style text-faint block font-medium">"Team"</span>
                    <ul class="flex flex-col">
                        for (team, data) in Team::ALL.into_iter().zip(TEAM_ICONS) {
                            nav_item(
                                data: data,
                                label: team.label(),
                                count: None,
                                href: Some(Filters { team: Some(team), ..Filters::default() }.href()),
                                active: on_companies && filters.team == Some(team),
                                quiet: false,
                            )
                        }
                    </ul>
                </div>
                // Only for a User in more than one Workspace (#130).
                if workspaces.len() > 1 {
                    <div class="border-sidebar-border flex flex-col gap-1 border-t p-3">
                        <span class="eyebrow-style text-faint block font-medium">"Workspace"</span>
                        <form method="post" action="/workspace">
                            <ul class="flex flex-col">
                                for (id, name, active) in workspaces {
                                    <li class=(if active { "mb-0.75" } else { "" })>
                                        <button type="submit" name="workspace" value=(id.to_string()) aria-current=(active.then_some("true")) class=(button::nav(active, false))>
                                            icon(data: icons::BUILDING, attrs: attributes! { aria-hidden="true" class=(if active { "text-icon size-3.5 shrink-0" } else { "text-subtle group-hover:text-icon size-3.5 shrink-0 transition-colors duration-150 ease-power3-out" }) })
                                            <span class="min-w-0 flex-1 truncate text-left">(name)</span>
                                        </button>
                                    </li>
                                }
                            </ul>
                        </form>
                    </div>
                }
            </nav>

            <div class="border-sidebar-border flex shrink-0 flex-col gap-1 border-t border-b p-3">
                <ul class="flex flex-col">
                    <li>
                        <form method="post" action="/sign-out">
                            <button type="submit" class=(button::nav(false, true))>
                                icon(data: icons::LOG_OUT, attrs: attributes! { aria-hidden="true" class="text-subtle group-hover:text-icon size-3.5 shrink-0 transition-colors duration-150 ease-power3-out" })
                                <span class="min-w-0 flex-1 truncate text-left">"Sign out"</span>
                            </button>
                        </form>
                    </li>
                </ul>
            </div>
        </aside>
        <button
            type="button"
            aria-label="Close navigation"
            data-nav-backdrop="true"
            tabindex="-1"
            onclick="crmsNavClose()"
            class="fixed inset-0 z-40 hidden cursor-default bg-black/60 backdrop-blur-[6px] max-lg:peer-data-open:block"
        ></button>
    })
}

#[component]
async fn nav_item(
    cx: &Cx,
    data: IconData,
    label: &'static str,
    count: Option<usize>,
    /// `None` while the item has no page yet.
    href: Option<String>,
    active: bool,
    quiet: bool,
) -> Result<impl View> {
    let icon_class = if active {
        "text-icon size-3.5 shrink-0 transition-colors duration-150 ease-power3-out"
    } else {
        "text-subtle group-hover:text-icon size-3.5 shrink-0 transition-colors duration-150 ease-power3-out"
    };
    Ok(view! {
        <li class=(if active { "mb-0.75" } else { "" })>
            if let Some(href) = href {
                <a href=(href) aria-current=(active.then_some("page")) class=(button::nav(active, quiet))>
                    nav_body(data: data, icon_class: icon_class, label: label, count: count)
                </a>
            } else {
                <button type="button" class=(button::nav(active, quiet))>
                    nav_body(data: data, icon_class: icon_class, label: label, count: count)
                </button>
            }
        </li>
    })
}

#[component]
async fn nav_body(
    cx: &Cx,
    data: IconData,
    icon_class: &'static str,
    label: &'static str,
    count: Option<usize>,
) -> Result<impl View> {
    Ok(view! {
        icon(data: data, attrs: attributes! { aria-hidden="true" class=(icon_class) })
        <span class="min-w-0 flex-1 truncate text-left">(label)</span>
        if let Some(count) = count {
            <span class="caption-style bg-muted text-chip inline-flex h-4 min-w-6 shrink-0 items-center justify-center rounded-full border-[0.5px] border-(--badge-border) px-1 text-center shadow-[0px_0px_0px_0.5px_var(--edge)]">
                (count)
            </span>
        }
    })
}
