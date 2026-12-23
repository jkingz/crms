//! The Deals Board: one column per Phase, one card per Deal.

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    metadata::Metadata,
    router::{
        content::Form,
        error::{bad_request, forbidden, not_found, see_other},
        page, path_param, query_params, route,
    },
    runtime::{link_attrs, prefetch_mode},
    view::{View, attributes, component, view},
};

use crate::{
    app::{
        auth, button, command_palette,
        companies::company_logo,
        detail, gate, header,
        new_company::{DIALOG, INPUT, field, select},
        sidebar,
        toolbar::{Choice, filter_menu},
    },
    features::{
        companies::{
            Company, Filters, Owner, Tag, company_by_id, encode, format_money, iso_date, owner_of,
            owners, today,
        },
        deals::{
            BoardFilters, Deal, NewDeal, Phase, Quarter, add_deal, filter_deals, move_deal,
            segments,
        },
    },
    icons,
};

#[query_params(error = bad_request)]
struct DealsQuery {
    owner: Option<String>,
    segment: Option<String>,
    /// The open Company Detail.
    company: Option<String>,
}

/// The page a Deal was added or moved from; [`auth::safe_next`] checks it.
#[query_params(error = bad_request)]
struct NextQuery {
    next: Option<String>,
}

#[derive(Deserialize)]
struct MoveForm {
    phase: String,
}

path_param!(id);

/// Saves the New Deal dialog.
#[route(POST "/deals")]
async fn create_deal(
    cx: &Cx,
    Form(input): Form<NewDeal>,
) -> Result<topcoat::router::error::SeeOther> {
    // The Demo User is read-only: the Demo Workspace is shared by every visitor.
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    if !add_deal(user.workspace, input)
        .await?
        .map_err(bad_request)?
    {
        return Err(not_found().into());
    }
    let next = query_params::<NextQuery>(cx)?.next.as_deref();
    Ok(see_other(auth::safe_next(next)))
}

/// Moves a Deal to another Phase, from its card on the board.
#[route(POST "/deals/{id}/phase")]
async fn change_phase(
    cx: &Cx,
    Form(input): Form<MoveForm>,
) -> Result<topcoat::router::error::SeeOther> {
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    let Ok(deal) = id(cx).parse() else {
        return Err(not_found().into());
    };
    if !move_deal(user.workspace, deal, &input.phase).await? {
        return Err(not_found().into());
    }
    let next = query_params::<NextQuery>(cx)?.next.as_deref();
    Ok(see_other(auth::safe_next(next)))
}

/// The New Deal dialog for one Company; `next` is the page to show after.
#[component]
pub(super) async fn new_deal(
    cx: &Cx,
    company: Company,
    owners: Vec<Owner>,
    next: String,
) -> Result<impl View> {
    let action = format!("/deals?next={}", encode(&next));
    let names: Vec<String> = owners.into_iter().map(|o| o.name).collect();
    let phases: Vec<String> = Phase::ALL.map(|p| p.label().to_owned()).to_vec();
    let (first, last) = Quarter::date_range();
    Ok(view! {
        <dialog
            id="new-deal"
            aria-labelledby="new-deal-title"
            aria-describedby="new-deal-description"
            closedby="any"
            onclose="this.querySelector('form').reset()"
            class=(format!("{DIALOG} max-w-[480px]"))
        >
            <form method="post" action=(action) class="flex flex-col">
                <div class="border-line-strong flex flex-col gap-2 border-b px-6 py-5">
                    <h2 id="new-deal-title" class="h2-style">"New Deal"</h2>
                    <p id="new-deal-description" class="caption-style text-soft break-words">"Add a Deal with " (company.name.as_str()) "."</p>
                </div>
                <input type="hidden" name="company" value=(company.id.as_str())>
                <div class="grid gap-4 px-6 py-5 sm:grid-cols-2">
                    <div class="sm:col-span-2">
                        field(label: "Deal name", id: "deal-name".to_owned(), <input id="deal-name" name="name" required="required" maxlength="120" autocomplete="off" autofocus="autofocus" class=(INPUT)>)
                    </div>
                    field(label: "Value ($)", id: "deal-value".to_owned(), <input id="deal-value" name="value" type="number" required="required" min="0" max="1000000000000" step="any" inputmode="numeric" class=(format!("{INPUT} tabular-nums"))>)
                    field(label: "Win probability (%)", id: "deal-win".to_owned(), <input id="deal-win" name="win" type="number" required="required" min="0" max="100" value=(company.win_probability) inputmode="numeric" class=(format!("{INPUT} tabular-nums"))>)
                    field(label: "Close date", id: "deal-date".to_owned(), <input id="deal-date" name="date" type="date" required="required" min=(first) max=(last) value=(iso_date(today() + 30)) class=(format!("{INPUT} tabular-nums"))>)
                    field(label: "Phase", id: "deal-phase".to_owned(), select(id: "deal-phase".to_owned(), name: "phase", options: phases, selected: None))
                    <div class="sm:col-span-2">
                        field(label: "Owner", id: "deal-owner-field".to_owned(), select(id: "deal-owner-field".to_owned(), name: "owner", options: names, selected: Some(company.owner.clone())))
                    </div>
                </div>
                <div class="border-line-strong flex items-center justify-end gap-2 border-t px-6 py-4">
                    <button type="button" commandfor="new-deal" command="close" class=(button::secondary_lg())>"Cancel"</button>
                    <button type="submit" data-busy="true" class=(button::primary_lg())>"Add Deal"</button>
                </div>
            </form>
        </dialog>
    })
}

#[page(with(Metadata::new().title("Deals Board · CRMS")))]
async fn deals(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    let q = query_params::<DealsQuery>(cx)?;
    let members = owners(user.workspace).await?;
    let f = BoardFilters::parse(q.owner.as_deref(), q.segment.as_deref(), &members);
    let company = match q.company.as_deref() {
        Some(id) => company_by_id(user.workspace, id).await?,
        None => None,
    };
    let rows = filter_deals(user.workspace, f.owner.as_deref(), f.segment).await?;
    let owners: Vec<Choice> = std::iter::once(None)
        .chain(members.iter().map(|o| Some(o.name.as_str())))
        .map(|owner| {
            let to = BoardFilters {
                owner: owner.map(str::to_owned),
                segment: f.segment,
            };
            (owner.unwrap_or("All Owners").to_owned(), to.href(), to == f)
        })
        .collect();
    let segment_choices: Vec<Choice> = std::iter::once(None)
        .chain(segments().map(Some))
        .map(|segment| {
            let to = BoardFilters {
                owner: f.owner.clone(),
                segment,
            };
            let label = segment.map_or("Any", |s| Tag::Segment(s).label());
            (label.to_owned(), to.href(), to == f)
        })
        .collect();
    // The other pages' links (profile, palette, Notifications) open on the Companies table.
    let table = Filters::default();
    Ok(view! {
        <main inert=(company.is_some()) class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: table.clone(), current: "Deals Board", workspace: user.workspace, demo: user.is_demo())
            <section id="deals" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: table.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: table.clone(),
                    title: "Deals Board",
                    tab: 1,
                )
                // shortcut: the menus show at every width instead of the mobile filter sheet, which
                // submits to the Companies table; give the sheet an action if more filters come.
                <div class="flex shrink-0 flex-wrap items-center gap-2 px-4 py-4">
                    filter_menu(id: "deal-owner", label: "Filter", choices: owners)
                    filter_menu(id: "deal-segment", label: "Segment", choices: segment_choices)
                    if f != BoardFilters::default() {
                        <a href="/deals" class=(crate::app::button::ghost_sm())>"Reset filters"</a>
                    }
                </div>
                <div class="border-border flex min-h-0 flex-1 gap-3 overflow-x-auto border-t p-4">
                    for phase in Phase::ALL {
                        column(
                            phase: phase,
                            items: rows.iter().filter(|d| d.phase == phase).cloned().collect(),
                            owners: &members,
                            filters: f.clone(),
                            demo: user.is_demo(),
                        )
                    }
                </div>
            </section>
        </main>
        command_palette::command_palette(filters: table.clone(), demo: user.is_demo(), workspace: user.workspace)
        detail::company_detail(company: company, filters: table.clone(), close: f.href(), workspace: user.workspace, demo: user.is_demo())
    })
}

#[component]
async fn column(
    cx: &Cx,
    phase: Phase,
    items: Vec<Deal>,
    owners: &[Owner],
    filters: BoardFilters,
    /// The Demo User can't move Deals.
    demo: bool,
) -> Result<impl View> {
    let total: u64 = items.iter().map(|d| d.value).sum();
    Ok(view! {
        <section
            aria-label=(phase.label())
            class="bg-sidebar border-border flex w-[272px] shrink-0 flex-col rounded-lg border"
        >
            <div class="flex items-center justify-between gap-2 px-3 py-3">
                <span class="flex items-center gap-2">
                    <h2 class="caption-style text-foreground font-medium">(phase.label())</h2>
                    <span class="caption-style bg-muted text-chip inline-flex h-4 min-w-6 shrink-0 items-center justify-center rounded-full border-[0.5px] border-(--badge-border) px-1 text-center shadow-[0px_0px_0px_0.5px_var(--edge)]">
                        (items.len())
                    </span>
                </span>
                <span class="caption-style text-subtle tabular-nums">"$" (format_money(total))</span>
            </div>
            <ul class="flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto px-2 pb-2">
                for deal in items {
                    <li class="relative">
                        if !demo {
                            move_menu(id: deal.id, name: deal.name.clone(), phase: phase, next: filters.href())
                        }
                        deal_card(owner: owner_of(owners, &deal.owner), href: filters.href_with_company(&deal.company.id), deal: deal, movable: !demo)
                    </li>
                }
            </ul>
        </section>
    })
}

#[component]
pub(super) async fn deal_card(
    cx: &Cx,
    deal: Deal,
    owner: Owner,
    href: String,
    /// Leaves room for the move button.
    movable: bool,
) -> Result<impl View> {
    Ok(view! {
        <a
            (link_attrs(cx, href, prefetch_mode(cx)))
            aria-label=(format!("{}, {}: open {} details", deal.name, deal.company.name, deal.company.name))
            class="border-border bg-card hover:bg-muted flex flex-col gap-3 rounded-md border p-3 transition-colors duration-150 ease-power3-out outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
            <span class=(if movable { "flex items-center gap-2 pr-8" } else { "flex items-center gap-2" })>
                <span class="flex size-5 shrink-0 items-center justify-center">
                    company_logo(company: &deal.company, alt: String::new(), class: "size-5")
                </span>
                <span class="caption-style text-soft truncate">(deal.company.name.as_str())</span>
            </span>
            <span class="text-[14px] leading-tight">(deal.name.as_str())</span>
            <span class="caption-style flex items-center justify-between gap-2">
                <span class="text-foreground tabular-nums">"$" (format_money(deal.value))</span>
                <span class="text-subtle flex min-w-0 items-center gap-1.5">
                    if let Some(avatar) = owner.avatar {
                        <img src=(avatar) alt="" class="size-4 shrink-0 rounded-full bg-(--avatar-bg)">
                    }
                    <span class="truncate">(owner.name.as_str())</span>
                </span>
            </span>
        </a>
    })
}

/// The button on a card that moves its Deal: a popover of the other Phases.
#[component]
async fn move_menu(
    cx: &Cx,
    id: i64,
    name: String,
    phase: Phase,
    next: String,
) -> Result<impl View> {
    let menu = format!("move-{id}");
    let action = format!("/deals/{id}/phase?next={}", encode(&next));
    Ok(view! {
        <button
            type="button"
            popovertarget=(menu.as_str())
            style=(format!("anchor-name:--{menu}"))
            aria-label=(format!("Move {name} to another Phase"))
            class=(format!("{} absolute top-2 right-2 pointer-coarse:size-11", button::ghost_icon_sm()))
        >
            icon(data: icons::DOTS_HORIZONTAL, attrs: attributes! { aria-hidden="true" class="size-4" })
        </button>
        <div
            id=(menu.as_str())
            popover="auto"
            style=(format!("position-anchor:--{menu}"))
            class="border-line-strong bg-popover text-popover-foreground shadow-overlay inset-auto z-50 mt-1 min-w-[168px] origin-top-right scale-95 rounded-lg border p-1 opacity-0 transition-[opacity,scale,display,overlay] transition-discrete duration-150 ease-power3-in [position-area:bottom_span-left] [position-try-fallbacks:flip-block] open:scale-100 open:opacity-100 open:duration-200 open:ease-power3-out starting:open:scale-95 starting:open:opacity-0"
        >
            <form method="post" action=(action)>
                <div class="caption-style text-subtle px-2 py-1.5">"Move to"</div>
                for to in Phase::ALL.into_iter().filter(|p| *p != phase) {
                    <button type="submit" name="phase" value=(to.label()) class="caption-style text-soft hover:text-foreground flex w-full cursor-pointer rounded-md px-2 py-2 text-left transition-colors duration-150 ease-power3-out outline-none hover:bg-ink/6 focus-visible:bg-ink/6 pointer-coarse:py-3">(to.label())</button>
                }
            </form>
        </div>
    })
}
