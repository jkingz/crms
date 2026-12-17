//! Contacts: everyone at the Companies, with the Company's Owner and Segment as filters.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    metadata::Metadata,
    router::{
        content::Form,
        error::{SeeOther, bad_request, forbidden, not_found, see_other},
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
        new_company::{INPUT, SELECT, field},
        sheet::{FOOTER, sheet},
        sidebar,
        toolbar::{Choice, filter_menu},
    },
    features::{
        companies::{Company, Filters, Tag, companies, company_by_id, encode, owners},
        contacts::{Contact, ContactInput, filter_contacts, save_contact},
        deals::{BoardFilters, segments, with_company},
    },
    icons,
};

#[query_params(error = bad_request)]
struct ContactsQuery {
    owner: Option<String>,
    segment: Option<String>,
    /// The open Company Detail.
    company: Option<String>,
    /// The Contact being edited, or `new`.
    contact: Option<String>,
}

/// The page a Contact was saved from; [`auth::safe_next`] checks it.
#[query_params(error = bad_request)]
struct NextQuery {
    next: Option<String>,
}

path_param!(id);

#[route(POST "/contacts")]
async fn add_contact(cx: &Cx, Form(input): Form<ContactInput>) -> Result<SeeOther> {
    save(cx, None, input).await
}

#[route(POST "/contacts/{id}")]
async fn edit_contact(cx: &Cx, Form(input): Form<ContactInput>) -> Result<SeeOther> {
    // Signed-out visitors go to the landing page whatever the id.
    gate::signed_in(cx).await?;
    let Ok(contact) = id(cx).parse() else {
        return Err(not_found().into());
    };
    save(cx, Some(contact), input).await
}

async fn save(cx: &Cx, id: Option<i64>, input: ContactInput) -> Result<SeeOther> {
    // The Demo User is read-only: the Demo Workspace is shared by every visitor.
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    if !save_contact(user.workspace, id, input)
        .await?
        .map_err(bad_request)?
    {
        return Err(not_found().into());
    }
    let next = query_params::<NextQuery>(cx)?.next.as_deref();
    Ok(see_other(auth::safe_next(next)))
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
    let demo = user.is_demo();
    let choices = if demo {
        Vec::new()
    } else {
        companies(user.workspace).await?
    };
    // A Contact needs a Company, so there is nothing to add without one.
    let can_add = !choices.is_empty();
    let edited = rows
        .iter()
        .find(|c| q.contact.as_deref() == Some(c.id.to_string().as_str()))
        .cloned();
    let form_open =
        can_add && company.is_none() && (edited.is_some() || q.contact.as_deref() == Some("new"));
    let empty = if f != BoardFilters::default() {
        "No contacts match the current filters."
    } else if can_add {
        "No contacts yet."
    } else {
        "No contacts yet. Add a Company first."
    };
    Ok(view! {
        <main inert=(company.is_some() || form_open) class="flex h-dvh max-w-full overflow-hidden">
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
                    if can_add {
                        <a (link_attrs(cx, with_contact(&here, "new"), prefetch_mode(cx))) class=(format!("{} ml-auto", button::primary_sm()))>"Add Contact"</a>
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
                                if !demo {
                                    // `relative` keeps the hidden label inside the scrolling table.
                                    <th scope="col" class=(format!("{HEAD} relative"))><span class="sr-only">"Edit"</span></th>
                                }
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
                                        <a href=(format!("mailto:{}", encode(&contact.email).replace("%40", "@"))) class="text-soft hover:text-foreground transition-colors duration-150 ease-power3-out">(contact.email.as_str())</a>
                                    </td>
                                    <td class=(format!("{CELL} text-soft tabular-nums"))>(contact.phone.as_str())</td>
                                    if !demo {
                                        <td class=(format!("{CELL} text-right"))>
                                            <a
                                                (link_attrs(cx, with_contact(&here, &contact.id.to_string()), prefetch_mode(cx)))
                                                aria-label=(format!("Edit {}", contact.name))
                                                class=(button::ghost_sm())
                                            >"Edit"</a>
                                        </td>
                                    }
                                </tr>
                            }
                            if rows.is_empty() {
                                <tr>
                                    <td colspan=(if demo { "5" } else { "6" }) class="caption-style text-muted-foreground h-[120px] text-center">(empty)</td>
                                </tr>
                            }
                        </tbody>
                    </table>
                </div>
            </section>
        </main>
        command_palette::command_palette(filters: table.clone(), demo: user.is_demo(), workspace: user.workspace)
        detail::company_detail(company: company, filters: table.clone(), close: here.clone(), workspace: user.workspace, demo: user.is_demo())
        sheet(
            id: "contact",
            open: form_open,
            title: if edited.is_some() { "Edit Contact" } else { "New Contact" },
            glyph: icons::BOOK_CLOSED,
            close: here.clone(),
            close_label: "Close contact",
            width: "sm:w-[480px]",
            if form_open {
                contact_form(contact: edited, companies: choices, next: here.clone())
            }
        )
    })
}

/// `href` with the Contact form open, on `id` or `new`.
fn with_contact(href: &str, id: &str) -> String {
    let sep = if href.contains('?') { '&' } else { '?' };
    format!("{href}{sep}contact={id}")
}

/// The sheet's form: a new Contact, or `contact` being edited; `next` is the page under it.
#[component]
async fn contact_form(
    cx: &Cx,
    contact: Option<Contact>,
    companies: Vec<Company>,
    next: String,
) -> Result<impl View> {
    let action = match &contact {
        Some(c) => format!("{PATH}/{}?next={}", c.id, encode(&next)),
        None => format!("{PATH}?next={}", encode(&next)),
    };
    let submit = if contact.is_some() {
        "Save changes"
    } else {
        "Add Contact"
    };
    let (company, name, title, email, phone) = contact
        .map(|c| (c.company.id, c.name, c.title, c.email, c.phone))
        .unwrap_or_default();
    Ok(view! {
        <form method="post" action=(action) class="flex min-h-0 flex-1 flex-col">
            <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto px-6 py-5">
                field(label: "Name", id: "contact-name".to_owned(), <input id="contact-name" name="name" required="required" pattern=".*\\S.*" maxlength="120" value=(name) autocomplete="off" class=(INPUT)>)
                field(label: "Title", id: "contact-title-field".to_owned(), <input id="contact-title-field" name="title" maxlength="120" value=(title) autocomplete="off" class=(INPUT)>)
                // Not new_company::select: two Companies can share a name, so the value is the id.
                field(
                    label: "Company",
                    id: "contact-company".to_owned(),
                    <div class="relative">
                        <select id="contact-company" name="company" class=(SELECT)>
                            for c in companies {
                                <option value=(c.id.as_str()) selected=(c.id == company)>(c.name.as_str())</option>
                            }
                        </select>
                        icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="pointer-events-none absolute top-1/2 right-3 size-3 -translate-y-1/2 text-(--chevron)" })
                    </div>
                )
                field(label: "Email", id: "contact-email".to_owned(), <input id="contact-email" name="email" type="email" pattern="[^@]+@[^@.]+(\\.[^@.]+)+" maxlength="254" value=(email) autocomplete="off" class=(INPUT)>)
                field(label: "Phone", id: "contact-phone".to_owned(), <input id="contact-phone" name="phone" type="tel" maxlength="40" value=(phone) autocomplete="off" class=(format!("{INPUT} tabular-nums"))>)
            </div>
            <div class=(FOOTER)>
                <a (link_attrs(cx, next, prefetch_mode(cx))) class=(format!("{} ml-auto", button::secondary_lg()))>"Cancel"</a>
                <button type="submit" data-busy="true" class=(button::primary_lg())>(submit)</button>
            </div>
        </form>
    })
}
