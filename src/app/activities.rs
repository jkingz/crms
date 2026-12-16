//! The Activities feed: every Activity, newest first.

use topcoat::{
    Result,
    context::Cx,
    metadata::Metadata,
    router::{page, query_params},
    runtime::{link_attrs, prefetch_mode},
    view::{View, view},
};

use crate::{
    app::{
        button, command_palette,
        companies::{company_logo, owner_avatar},
        detail, gate, header, sidebar,
        toolbar::{Choice, filter_menu},
    },
    features::{
        activities::{FeedFilters, Kind, filter_activities},
        companies::{ACTIVITY_WINDOWS, Filters, company_by_id, format_date, owner_of, owners},
        deals::with_company,
    },
};

#[query_params(error = bad_request)]
struct ActivitiesQuery {
    owner: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    window: Option<String>,
    /// The open Company Detail.
    company: Option<String>,
}

const CELL: &str = "border-border h-[42px] border-b px-3 text-left whitespace-nowrap";
const HEAD: &str = "caption-style text-subtle border-border h-[38px] border-b px-3 text-left font-normal whitespace-nowrap";

#[page(with(Metadata::new().title("Activities · CRMS")))]
async fn activities(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    let q = query_params::<ActivitiesQuery>(cx)?;
    let members = owners(user.workspace).await?;
    let f = FeedFilters::parse(
        q.owner.as_deref(),
        q.kind.as_deref(),
        q.window.as_deref(),
        &members,
    );
    let company = match q.company.as_deref() {
        Some(id) => company_by_id(user.workspace, id).await?,
        None => None,
    };
    let rows: Vec<_> = filter_activities(user.workspace, &f)
        .await?
        .into_iter()
        .map(|a| {
            let owner = owner_of(&members, a.owner());
            (a, owner)
        })
        .collect();
    let choice = |label: String, to: FeedFilters| -> Choice { (label, to.href(), to == f) };
    let owners: Vec<Choice> = std::iter::once(None)
        .chain(members.iter().map(|o| Some(o.name.as_str())))
        .map(|owner| {
            choice(
                owner.unwrap_or("All Owners").to_owned(),
                FeedFilters {
                    owner: owner.map(str::to_owned),
                    ..f.clone()
                },
            )
        })
        .collect();
    let kinds: Vec<Choice> = std::iter::once(None)
        .chain(Kind::ALL.into_iter().map(Some))
        .map(|kind| {
            choice(
                kind.map_or("Any", Kind::label).to_owned(),
                FeedFilters { kind, ..f.clone() },
            )
        })
        .collect();
    let windows: Vec<Choice> = ACTIVITY_WINDOWS
        .into_iter()
        .map(|window| {
            choice(
                format!("{window} Days"),
                FeedFilters {
                    window,
                    ..f.clone()
                },
            )
        })
        .collect();
    // The other pages' links (profile, palette, Notifications) open on the Companies table.
    let table = Filters::default();
    let here = f.href();
    Ok(view! {
        <main inert=(company.is_some()) class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: table.clone(), current: "Activities", workspace: user.workspace, demo: user.is_demo())
            <section id="activities" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: table.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: table.clone(),
                    title: "Activities",
                    // Activities has no tab: no index selects one.
                    tab: usize::MAX,
                )
                // shortcut: the menus show at every width instead of the mobile filter sheet, as on
                // the Deals Board.
                <div class="flex shrink-0 flex-wrap items-center gap-2 px-4 py-4">
                    filter_menu(id: "activity-owner", label: "Filter", choices: owners)
                    filter_menu(id: "activity-type", label: "Type", choices: kinds)
                    filter_menu(id: "activity-window", label: "Last Activity", choices: windows)
                    if f != FeedFilters::default() {
                        <a href="/activities" class=(button::ghost_sm())>"Reset filters"</a>
                    }
                </div>
                <div class="border-border min-h-0 flex-1 overflow-auto border-t">
                    <table class="w-full min-w-max text-[14px] leading-none">
                        <thead>
                            <tr>
                                <th scope="col" class=(HEAD)>"Date"</th>
                                <th scope="col" class=(HEAD)>"Type"</th>
                                <th scope="col" class=(HEAD)>"Activity"</th>
                                <th scope="col" class=(HEAD)>"Company"</th>
                                <th scope="col" class=(HEAD)>"Account Owner"</th>
                            </tr>
                        </thead>
                        <tbody>
                            for (activity, owner) in &rows {
                                <tr class="hover:bg-card/60 transition-colors duration-150 ease-power3-out">
                                    <td class=(format!("{CELL} text-soft tabular-nums"))>(format_date(&activity.date()))</td>
                                    <td class=(CELL)>
                                        <span class="inline-flex h-[22px] items-center rounded-full border border-(--tag-neutral-border) bg-(--tag-neutral-bg) px-1.5 text-(--tag-neutral-text)">(activity.kind.label())</span>
                                    </td>
                                    <th scope="row" class=(format!("{CELL} font-normal"))>(activity.label)</th>
                                    <td class=(CELL)>
                                        <a
                                            (link_attrs(cx, with_company(&here, &activity.company.id), prefetch_mode(cx)))
                                            aria-label=(format!("Open {} details", activity.company.name))
                                            class="hover:bg-ink/6 -mx-1.5 inline-flex items-center gap-2 rounded-full px-1.5 py-1 transition-colors duration-150 ease-power3-out outline-none focus-visible:ring-2 focus-visible:ring-ring"
                                        >
                                            <span class="flex size-5 shrink-0 items-center justify-center">
                                                company_logo(company: &activity.company, alt: String::new(), class: "size-5")
                                            </span>
                                            (activity.company.name.as_str())
                                        </a>
                                    </td>
                                    <td class=(CELL)>
                                        <span class="flex items-center gap-1.5">
                                            owner_avatar(owner: owner)
                                            (activity.owner())
                                        </span>
                                    </td>
                                </tr>
                            }
                            if rows.is_empty() {
                                <tr>
                                    <td colspan="5" class="caption-style text-muted-foreground h-[120px] text-center">"No activities match the current filters."</td>
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
            </section>
        </main>
        command_palette::command_palette(filters: table.clone(), demo: user.is_demo(), workspace: user.workspace)
        detail::company_detail(company: company, filters: table.clone(), close: here.clone(), workspace: user.workspace, demo: user.is_demo())
    })
}
