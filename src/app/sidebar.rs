//! The sidebar. At `lg` and up it sits
//! beside the page; below that it is a sheet the header's menu button slides in.

use topcoat::{
    Result,
    context::Cx,
    icon::{IconData, icon},
    runtime::Signal,
    view::{View, attributes, component, view},
};

use crate::{
    app::button,
    features::companies::{Filters, Team, companies},
    icons,
};

/// The demo counts 223 Companies beyond its built-in ones.
const BASE_COMPANY_COUNT: usize = 223;

// (icon, label, count) for each section's nav items.
type Item = (IconData, &'static str, Option<usize>);

// shortcut: these have no page yet; each becomes a link in its own ticket (#61, #62, #63, #65).
const MAIN: [Item; 4] = [
    (icons::CLIPBOARD, "Deals Board", None),
    (icons::BAR_CHART, "Forecast", None),
    (icons::LIST, "Activities", None),
    (icons::BOOK_CLOSED, "Contacts", None),
];

/// Each Team's icon, in [`Team::ALL`] order.
const TEAM_ICONS: [IconData; 3] = [icons::TARGET_05, icons::TARGET_03, icons::USERS];

const SECTIONS: [(&str, &[Item]); 2] = [
    (
        "Reporting",
        &[
            (icons::BAR_CHART_10, "Q1 Forecast", None),
            (icons::ALERT_TRIANGLE, "Slipping Deals", None),
        ],
    ),
    (
        "Pipelines",
        &[
            (icons::DOT_YELLOW, "North America", None),
            (icons::DOT_PINK, "EMEA Enterprise", None),
            (icons::DOT_PURPLE, "APAC Expansion", None),
        ],
    ),
];

// shortcut: Esc doesn't close the sheet; add it with the mobile pass (#12).
#[component]
pub async fn sidebar(cx: &Cx, open: &Signal<bool>, filters: Filters) -> Result<impl View> {
    Ok(view! {
        <button
            type="button"
            aria-label="Close navigation"
            :hidden=$(!open.get())
            @click=$(|_e| open.set(false))
            class="fixed inset-0 z-40 cursor-default bg-black/60 backdrop-blur-[6px] lg:hidden"
        ></button>
        <aside
            :data-open=$(open.get())
            class="border-sidebar-border bg-sidebar fixed inset-y-0 left-0 z-50 flex w-[254px] max-w-[85vw] flex-col border-r transition-[translate,visibility] duration-300 ease-power3-out max-lg:invisible max-lg:-translate-x-full max-lg:data-open:visible max-lg:data-open:translate-x-0 lg:relative lg:z-auto lg:w-(--sidebar-width) lg:max-w-none lg:shrink-0"
        >
            <div class="border-sidebar-border bg-sidebar-accent flex shrink-0 items-center gap-2 border-b p-3">
                icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                <div class="flex min-w-0 flex-col gap-1">
                    <span class="lead-style block truncate font-medium tracking-[-0.01em]">"Sales CRM"</span>
                    <span class="caption-style text-subtle block truncate">"Company pipeline"</span>
                </div>
            </div>

            <nav aria-label="Primary" class="min-h-0 flex-1 overflow-y-auto">
                <div class="border-sidebar-border flex flex-col gap-1 border-b p-3">
                    <ul class="flex flex-col">
                        nav_item(
                            data: icons::BUILDING,
                            label: "Companies",
                            count: Some(BASE_COMPANY_COUNT + companies().len()),
                            href: Some("/".to_owned()),
                            active: filters.team.is_none(),
                            quiet: false,
                        )
                        for (data, label, count) in MAIN {
                            nav_item(data: data, label: label, count: count, href: None, active: false, quiet: false)
                        }
                    </ul>
                </div>
                <div class="border-sidebar-border flex flex-col gap-1 border-b p-3">
                    <span class="eyebrow-style text-faint block font-medium">"Team"</span>
                    <ul class="flex flex-col">
                        for (team, data) in Team::ALL.into_iter().zip(TEAM_ICONS) {
                            nav_item(
                                data: data,
                                label: team.label(),
                                count: None,
                                href: Some(Filters { team: Some(team), ..Filters::default() }.href()),
                                active: filters.team == Some(team),
                                quiet: false,
                            )
                        }
                    </ul>
                </div>
                for (i, (title, items)) in SECTIONS.into_iter().enumerate() {
                    <div class=(if i + 1 < SECTIONS.len() { "border-sidebar-border flex flex-col gap-1 border-b p-3" } else { "flex flex-col gap-1 p-3" })>
                        <span class="eyebrow-style text-faint block font-medium">(title)</span>
                        <ul class="flex flex-col">
                            for (data, label, count) in items.iter().cloned() {
                                nav_item(data: data, label: label, count: count, href: None, active: false, quiet: false)
                            }
                        </ul>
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

            <div class="border-sidebar-border bg-sidebar-accent flex shrink-0 items-center justify-between gap-2 border-b p-4">
                <div class="flex flex-col gap-2">
                    <span class="lead-style block font-medium tracking-[-0.01em]">"14 Days"</span>
                    <span class="caption-style text-subtle block">"Left on trials"</span>
                </div>
                <button type="button" class=(button::muted_md())>
                    icon(data: icons::WALLET, attrs: attributes! { aria-hidden="true" class="size-3.5" })
                    "Add Billings"
                </button>
            </div>
        </aside>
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
