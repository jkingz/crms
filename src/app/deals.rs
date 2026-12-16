//! The Deals Board: one column per Phase, one card per Deal.

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{page, query_params},
    runtime::{link_attrs, prefetch_mode},
    view::{View, component, view},
};

use crate::{
    app::{
        command_palette,
        companies::company_logo,
        detail, gate, header, sidebar,
        toolbar::{Choice, filter_menu},
    },
    features::{
        companies::{Filters, Owner, Tag, company_by_id, format_money, owner_of, owners},
        deals::{BoardFilters, Deal, Phase, filter_deals, segments},
    },
};

#[query_params(error = bad_request)]
struct DealsQuery {
    owner: Option<String>,
    segment: Option<String>,
    /// The open Company Detail.
    company: Option<String>,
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
                    <li>
                        deal_card(owner: owner_of(owners, deal.owner()), href: filters.href_with_company(&deal.company.id), deal: deal)
                    </li>
                }
            </ul>
        </section>
    })
}

#[component]
async fn deal_card(cx: &Cx, deal: Deal, owner: Owner, href: String) -> Result<impl View> {
    Ok(view! {
        <a
            (link_attrs(cx, href, prefetch_mode(cx)))
            aria-label=(format!("{}, {}: open {} details", deal.name, deal.company.name, deal.company.name))
            class="border-border bg-card hover:bg-muted flex flex-col gap-3 rounded-md border p-3 transition-colors duration-150 ease-power3-out outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
            <span class="flex items-center gap-2">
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
