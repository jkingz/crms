//! Contacts: everyone at the Companies, with the Company's Owner and Segment as filters.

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
        companies::company_logo,
        detail, gate, header, sidebar,
        toolbar::{Choice, filter_menu},
    },
    features::{
        companies::{Filters, Tag, company_by_id, owners},
        contacts::filter_contacts,
        deals::{BoardFilters, segments, with_company},
    },
};

#[query_params(error = bad_request)]
struct ContactsQuery {
    owner: Option<String>,
    segment: Option<String>,
    /// The open Company Detail.
    company: Option<String>,
}

const PATH: &str = "/contacts";
const CELL: &str = "border-border h-[42px] border-b px-3 text-left whitespace-nowrap";
const HEAD: &str = "caption-style text-subtle border-border h-[38px] border-b px-3 text-left font-normal whitespace-nowrap";

#[page(with(Metadata::new().title("Contacts · CRMS")))]
async fn contacts(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    let q = query_params::<ContactsQuery>(cx)?;
    let members = owners(user.workspace).await?;
    let f = BoardFilters::parse(q.owner.as_deref(), q.segment.as_deref(), &members);
    let company = match q.company.as_deref() {
        Some(id) => company_by_id(user.workspace, id).await?,
        None => None,
    };
    let rows = filter_contacts(user.workspace, f.owner.as_deref(), f.segment).await?;
    let owners: Vec<Choice> = std::iter::once(None)
        .chain(members.iter().map(|o| Some(o.name.as_str())))
        .map(|owner| {
            let to = BoardFilters {
                owner: owner.map(str::to_owned),
                segment: f.segment,
            };
            (
                owner.unwrap_or("All Owners").to_owned(),
                to.href_at(PATH),
                to == f,
            )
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
            (label.to_owned(), to.href_at(PATH), to == f)
        })
        .collect();
    // The other pages' links (profile, palette, Notifications) open on the Companies table.
    let table = Filters::default();
    let here = f.href_at(PATH);
    Ok(view! {
        <main inert=(company.is_some()) class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: table.clone(), current: "Contacts", workspace: user.workspace, demo: user.is_demo())
            <section id="contacts" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: table.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: table.clone(),
                    title: "Contacts",
                    // Contacts has no tab: no index selects one.
                    tab: usize::MAX,
                )
                // shortcut: the menus show at every width instead of the mobile filter sheet, as on
                // the Deals Board.
                <div class="flex shrink-0 flex-wrap items-center gap-2 px-4 py-4">
                    filter_menu(id: "contact-owner", label: "Filter", choices: owners)
                    filter_menu(id: "contact-segment", label: "Segment", choices: segment_choices)
                    if f != BoardFilters::default() {
                        <a href=(PATH) class=(button::ghost_sm())>"Reset filters"</a>
                    }
                </div>
                <div class="border-border min-h-0 flex-1 overflow-auto border-t">
                    <table class="w-full min-w-max text-[14px] leading-none">
                        <thead>
                            <tr>
                                <th scope="col" class=(HEAD)>"Name"</th>
                                <th scope="col" class=(HEAD)>"Title"</th>
                                <th scope="col" class=(HEAD)>"Company"</th>
                                <th scope="col" class=(HEAD)>"Email"</th>
                                <th scope="col" class=(HEAD)>"Phone"</th>
                            </tr>
                        </thead>
                        <tbody>
                            for contact in &rows {
                                <tr class="hover:bg-card/60 transition-colors duration-150 ease-power3-out">
                                    <th scope="row" class=(format!("{CELL} font-normal"))>(contact.name.as_str())</th>
                                    <td class=(format!("{CELL} text-soft"))>(contact.title.as_str())</td>
                                    <td class=(CELL)>
                                        <a
                                            (link_attrs(cx, with_company(&here, &contact.company.id), prefetch_mode(cx)))
                                            aria-label=(format!("Open {} details", contact.company.name))
                                            class="hover:bg-ink/6 -mx-1.5 inline-flex items-center gap-2 rounded-full px-1.5 py-1 transition-colors duration-150 ease-power3-out outline-none focus-visible:ring-2 focus-visible:ring-ring"
                                        >
                                            <span class="flex size-5 shrink-0 items-center justify-center">
                                                company_logo(company: &contact.company, alt: String::new(), class: "size-5")
                                            </span>
                                            (contact.company.name.as_str())
                                        </a>
                                    </td>
                                    <td class=(CELL)>
                                        <a href=(format!("mailto:{}", contact.email)) class="text-soft hover:text-foreground transition-colors duration-150 ease-power3-out">(contact.email.as_str())</a>
                                    </td>
                                    <td class=(format!("{CELL} text-soft tabular-nums"))>(contact.phone.as_str())</td>
                                </tr>
                            }
                            if rows.is_empty() {
                                <tr>
                                    <td colspan="5" class="caption-style text-muted-foreground h-[120px] text-center">"No contacts match the current filters."</td>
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
