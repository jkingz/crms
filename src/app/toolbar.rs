//! The toolbar above the table: sort and filter menus, Export and New Company. Each
//! menu option is a link to the page with that one value changed (ADR 0001).

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    view::{View, attributes, component, view},
};

use crate::{
    app::{button, new_company::SELECT, sheet::FOOTER},
    features::companies::{ACTIVITY_WINDOWS, Filters, Owner, SortKey, Tag, Team},
    icons,
};

/// One menu option: (label, href, selected).
pub type Choice = (String, String, bool);

#[component]
pub async fn toolbar(
    cx: &Cx,
    filters: Filters,
    /// Companies in view, for the mobile sheet's submit button.
    count: usize,
    /// The read-only Demo User sees a sign-up link where New Company would be.
    demo: bool,
    /// The Workspace's Owners, for the Owner filter.
    owners: Vec<Owner>,
) -> Result<impl View> {
    let f = filters;
    let sorts: Vec<Choice> = SortKey::ALL
        .into_iter()
        .map(|sort| choice(sort.label(), Filters { sort, ..f.clone() }, &f))
        .collect();
    let owner_choices: Vec<Choice> = std::iter::once(None)
        .chain(owners.iter().map(|o| Some(o.name.clone())))
        .map(|owner| {
            let label = owner.clone().unwrap_or_else(|| "All Owners".to_owned());
            choice(&label, Filters { owner, ..f.clone() }, &f)
        })
        .collect();
    let segments: Vec<Choice> = std::iter::once(None)
        .chain(Tag::ALL.into_iter().filter(|t| t.is_segment()).map(Some))
        .map(|segment| {
            choice(
                segment.map_or("Any", Tag::label),
                Filters {
                    segment,
                    ..f.clone()
                },
                &f,
            )
        })
        .collect();
    let stages: Vec<Choice> = std::iter::once(None)
        .chain(Tag::ALL.into_iter().filter(|t| !t.is_segment()).map(Some))
        .map(|stage| {
            choice(
                stage.map_or("Any", Tag::label),
                Filters { stage, ..f.clone() },
                &f,
            )
        })
        .collect();
    let windows: Vec<Choice> = ACTIVITY_WINDOWS
        .into_iter()
        .map(|window| {
            choice(
                &format!("{window} Days"),
                Filters {
                    window,
                    ..f.clone()
                },
                &f,
            )
        })
        .collect();
    Ok(view! {
        <div class="flex shrink-0 flex-wrap items-center justify-between gap-2 px-4 py-4">
            mobile_filters(filters: f.clone(), count: count, owners: owners)
            <div class="hidden min-w-0 flex-wrap gap-2 sm:flex">
                filter_menu(id: "sort", label: "Sort by", choices: sorts)
                filter_menu(id: "owner", label: "Filter", choices: owner_choices)
                filter_menu(id: "segment", label: "Segment", choices: segments)
                filter_menu(id: "stage", label: "Stage", choices: stages)
                filter_menu(id: "window", label: "Last Activity", choices: windows)
                if !f.is_default() {
                    <a href="/" class=(button::ghost_sm())>"Reset filters"</a>
                }
            </div>
            <div class="flex shrink-0 items-center gap-1">
                // Ticked rows add enabled `id` inputs to this form (`form="export"`), so it exports only them.
                <form id="export" method="get" action="/companies.csv" class="contents">
                    for (name, value) in f.pairs() {
                        <input type="hidden" name=(name) value=(value) />
                    }
                    <button type="submit" class=(button::secondary_sm())>
                        icon(data: icons::SHARE, attrs: attributes! { aria-hidden="true" class="size-3" })
                        "Export CSV"
                    </button>
                </form>
                if demo {
                    <a href="/sign-up" class=(button::primary_sm())>
                        icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="size-3" })
                        "Sign up to add Companies"
                    </a>
                } else {
                    <button type="button" commandfor="new-company" command="show-modal" class=(button::primary_sm())>
                        icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="size-3" })
                        "Add Company"
                    </button>
                }
            </div>
        </div>
    })
}

fn choice(label: &str, to: Filters, current: &Filters) -> Choice {
    (label.to_owned(), to.href(), to == *current)
}

/// A filter menu: a split button opening a native popover of links.
#[component]
pub async fn filter_menu(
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
            <span aria-hidden="true" class="h-full w-px bg-ink/8"></span>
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
                        class="caption-style text-soft hover:text-foreground aria-[current=true]:text-foreground relative flex cursor-pointer items-center gap-2 rounded-md py-2 pr-2 pl-6 transition-colors duration-150 ease-power3-out outline-none select-none hover:bg-ink/6 focus-visible:bg-ink/6"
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

/// Mobile filters: below `sm`, one button opens a bottom sheet of selects. The form
/// GETs the page with the chosen values (ADR 0001); defaults have an empty value and are dropped.
// shortcut: "Show N companies" counts the current view, not the unsubmitted choices ; count on
// the client if users ask.
#[component]
async fn mobile_filters(
    cx: &Cx,
    filters: Filters,
    count: usize,
    owners: Vec<Owner>,
) -> Result<impl View> {
    let f = filters;
    let active = f.active_count();
    let default = Filters::default();
    let sorts: Vec<Opt> = SortKey::ALL
        .into_iter()
        .map(|s| {
            opt(
                s.label().to_owned(),
                if s == default.sort { "" } else { s.slug() }.to_owned(),
                s == f.sort,
            )
        })
        .collect();
    let owners: Vec<Opt> =
        std::iter::once(opt("All Owners".into(), String::new(), f.owner.is_none()))
            .chain(owners.iter().map(|o| {
                opt(
                    o.name.clone(),
                    o.name.clone(),
                    f.owner.as_ref() == Some(&o.name),
                )
            }))
            .collect();
    let teams: Vec<Opt> = std::iter::once(opt("All Teams".into(), String::new(), f.team.is_none()))
        .chain(
            Team::ALL
                .into_iter()
                .map(|t| opt(t.label().into(), t.slug().into(), f.team == Some(t))),
        )
        .collect();
    let segments: Vec<Opt> = std::iter::once(opt("Any".into(), String::new(), f.segment.is_none()))
        .chain(
            Tag::ALL
                .into_iter()
                .filter(|t| t.is_segment())
                .map(|t| opt(t.label().into(), t.label().into(), f.segment == Some(t))),
        )
        .collect();
    let stages: Vec<Opt> = std::iter::once(opt("Any".into(), String::new(), f.stage.is_none()))
        .chain(
            Tag::ALL
                .into_iter()
                .filter(|t| !t.is_segment())
                .map(|t| opt(t.label().into(), t.label().into(), f.stage == Some(t))),
        )
        .collect();
    let windows: Vec<Opt> = ACTIVITY_WINDOWS
        .into_iter()
        .map(|w| {
            opt(
                format!("{w} Days"),
                if w == default.window {
                    String::new()
                } else {
                    w.to_string()
                },
                w == f.window,
            )
        })
        .collect();
    let label = if active > 0 {
        format!("Filters, {active} active")
    } else {
        "Filters".to_owned()
    };
    let noun = if count == 1 { "company" } else { "companies" };
    Ok(view! {
        <button
            type="button"
            commandfor="mobile-filters"
            command="show-modal"
            aria-label=(label)
            data-active=(active > 0)
            class=(format!("{} data-active:bg-muted sm:hidden", button::secondary_sm()))
        >
            icon(data: icons::FILTER, attrs: attributes! { aria-hidden="true" class="size-3" })
            "Show filters"
            if active > 0 {
                <span class="caption-style bg-muted text-chip inline-flex h-4 min-w-6 shrink-0 items-center justify-center rounded-full border-[0.5px] border-(--count-border) px-1 text-center shadow-[0px_0px_0px_0.5px_var(--count-edge)]">(active)</span>
            }
        </button>
        <dialog
            id="mobile-filters"
            aria-labelledby="mobile-filters-title"
            closedby="any"
            class="border-line-strong bg-background text-foreground shadow-overlay inset-x-0 top-auto bottom-0 m-0 max-h-[85dvh] w-full max-w-none translate-y-full rounded-t-xl border-t p-0 outline-none transition-[translate,display,overlay] transition-discrete duration-250 ease-power3-in backdrop:bg-black/60 backdrop:opacity-0 backdrop:backdrop-blur-[6px] backdrop:transition-[opacity,display,overlay] backdrop:transition-discrete backdrop:duration-250 open:translate-y-0 open:duration-350 open:ease-power3-out open:backdrop:opacity-100 open:backdrop:duration-350 starting:open:translate-y-full starting:open:backdrop:opacity-0"
        >
            <form
                method="get"
                action="/"
                onformdata="for (const [k, v] of [...event.formData]) if (!v) event.formData.delete(k)"
                class="flex flex-col"
            >
                <div class="border-line-strong flex h-14 shrink-0 items-center justify-between gap-2 border-b px-4">
                    <h2 id="mobile-filters-title" class="lead-style">"Filters"</h2>
                    <button type="button" commandfor="mobile-filters" command="close" aria-label="Close filters" class=(format!("{} -mr-1", button::ghost_icon_sm()))>
                        icon(data: icons::X, attrs: attributes! { aria-hidden="true" class="text-foreground size-4" })
                    </button>
                </div>
                <div class="flex max-h-[calc(85dvh-118px)] flex-col gap-4 overflow-y-auto p-4">
                    filter_select(id: "mobile-sort", name: "sort", label: "Sort by", options: sorts)
                    filter_select(id: "mobile-owner", name: "owner", label: "Account owner", options: owners)
                    filter_select(id: "mobile-team", name: "team", label: "Team", options: teams)
                    filter_select(id: "mobile-segment", name: "segment", label: "Segment", options: segments)
                    filter_select(id: "mobile-stage", name: "stage", label: "Stage", options: stages)
                    filter_select(id: "mobile-activity", name: "window", label: "Last activity", options: windows)
                </div>
                <div class=(format!("{FOOTER} px-4"))>
                    if f.is_default() {
                        <button type="button" disabled="disabled" class=(format!("{} -ml-1.5 cursor-default opacity-50", button::ghost_sm()))>"Reset filters"</button>
                    } else {
                        <a href="/" class=(format!("{} -ml-1.5", button::ghost_sm()))>"Reset filters"</a>
                    }
                    <button type="submit" data-busy="true" class=(button::primary_lg())>"Show " (count) " " (noun)</button>
                </div>
            </form>
        </dialog>
    })
}

/// One `<option>`: (label, value, selected).
type Opt = (String, String, bool);

fn opt(label: String, value: String, selected: bool) -> Opt {
    (label, value, selected)
}

/// A labelled native `<select>`, styled like the form selects.
#[component]
async fn filter_select(
    cx: &Cx,
    id: &'static str,
    name: &'static str,
    label: &'static str,
    options: Vec<Opt>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex flex-col gap-2">
            <label for=(id) class="caption-style text-soft select-none">(label)</label>
            <div class="relative">
                <select id=(id) name=(name) class=(SELECT)>
                    for (text, value, selected) in options {
                        <option value=(value) selected=(selected)>(text)</option>
                    }
                </select>
                icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="pointer-events-none absolute top-1/2 right-3 size-3 -translate-y-1/2 text-(--chevron)" })
            </div>
        </div>
    })
}
