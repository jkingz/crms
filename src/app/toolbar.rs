//! The toolbar above the table, laid out like crmx's `components/companies/toolbar`. Each
//! menu option is a link to the page with that one value changed (ADR 0001).

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    view::{View, attributes, component, view},
};

use crate::{
    app::button,
    features::companies::{ACTIVITY_WINDOWS, Filters, OWNERS, SortKey, Tag},
    icons,
};

/// One menu option: (label, href, selected).
type Choice = (String, String, bool);

// shortcut: menus show at every width; the mobile filter sheet replaces them below `sm` (#12).
#[component]
pub async fn toolbar(cx: &Cx, filters: Filters) -> Result<impl View> {
    let f = filters;
    let sorts: Vec<Choice> = SortKey::ALL
        .into_iter()
        .map(|sort| choice(sort.label(), Filters { sort, ..f }, f))
        .collect();
    let owners: Vec<Choice> = std::iter::once(None)
        .chain(OWNERS.iter().map(|o| Some(o.name)))
        .map(|owner| choice(owner.unwrap_or("All Owners"), Filters { owner, ..f }, f))
        .collect();
    let stages: Vec<Choice> = std::iter::once(None)
        .chain(Tag::ALL.into_iter().map(Some))
        .map(|stage| choice(stage.map_or("Any", Tag::label), Filters { stage, ..f }, f))
        .collect();
    let windows: Vec<Choice> = ACTIVITY_WINDOWS
        .into_iter()
        .map(|window| choice(&format!("{window} Days"), Filters { window, ..f }, f))
        .collect();
    Ok(view! {
        <div class="flex shrink-0 flex-wrap items-center justify-between gap-2 px-4 py-4">
            <div class="flex min-w-0 flex-wrap gap-2">
                filter_menu(id: "sort", label: "Sort by", choices: sorts)
                filter_menu(id: "owner", label: "Filter", choices: owners)
                filter_menu(id: "stage", label: "Stage", choices: stages)
                filter_menu(id: "window", label: "Last Activity", choices: windows)
                if !f.is_default() {
                    <a href="/" class=(button::ghost_sm())>"Reset"</a>
                }
            </div>
            <div class="flex shrink-0 items-center gap-1">
                <a href=(format!("/companies.csv{}", f.href().trim_start_matches('/'))) download="companies.csv" class=(button::secondary_sm())>
                    icon(data: icons::SHARE, attrs: attributes! { aria-hidden="true" class="size-3" })
                    "Export"
                </a>
                // The new-company dialog (#9) wires this up.
                <button type="button" class=(button::primary_sm())>
                    icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="size-3" })
                    "New Company"
                </button>
            </div>
        </div>
    })
}

fn choice(label: &str, to: Filters, current: Filters) -> Choice {
    (label.to_owned(), to.href(), to == current)
}

/// crmx's `FilterMenu`: a split button opening a native popover of links.
#[component]
async fn filter_menu(
    cx: &Cx,
    id: &'static str,
    label: &'static str,
    choices: Vec<Choice>,
) -> Result<impl View> {
    let current = choices
        .iter()
        .find(|c| c.2)
        .map_or(String::new(), |c| c.0.clone());
    let menu = format!("menu-{id}");
    Ok(view! {
        <button
            type="button"
            popovertarget=(menu.as_str())
            style=(format!("anchor-name:--{menu}"))
            class=(format!("{} h-[30px] overflow-hidden text-[12px] [&:has(+:popover-open)]:bg-muted [&:has(+:popover-open)_svg]:rotate-180", button::secondary()))
        >
            <span class="text-subtle px-[9px] font-normal">(label)</span>
            <span aria-hidden="true" class="h-full w-px bg-white/8"></span>
            <span class="flex items-center gap-1.5 px-[9px]">
                (current)
                icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="size-3 text-(--chevron) transition-transform duration-200 ease-power3-out" })
            </span>
        </button>
        <div
            id=(menu.as_str())
            popover="auto"
            style=(format!("position-anchor:--{menu}"))
            class="border-line-strong bg-popover text-popover-foreground shadow-overlay inset-auto z-50 mt-1.5 max-h-[min(400px,70dvh)] min-w-[168px] origin-top-left scale-95 overflow-y-auto rounded-lg border p-0 opacity-0 transition-[opacity,scale,display,overlay] transition-discrete duration-150 ease-power3-in [position-area:bottom_span-right] open:scale-100 open:opacity-100 open:duration-200 open:ease-power3-out starting:open:scale-95 starting:open:opacity-0"
        >
            <div class="p-1">
                <div class="caption-style text-subtle px-2 py-1.5">(label)</div>
                for (text, href, selected) in choices {
                    <a
                        href=(href)
                        aria-current=(selected.then_some("true"))
                        class="caption-style text-soft hover:text-foreground aria-[current=true]:text-foreground relative flex cursor-pointer items-center gap-2 rounded-md py-2 pr-2 pl-6 transition-colors duration-150 ease-power3-out outline-none select-none hover:bg-white/6 focus-visible:bg-white/6"
                    >
                        if selected {
                            <span class="absolute left-2 flex size-2 items-center justify-center">
                                <span class="bg-status block size-1.5 rounded-full"></span>
                            </span>
                        }
                        (text)
                    </a>
                }
            </div>
        </div>
    })
}
