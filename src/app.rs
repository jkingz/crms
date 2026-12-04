mod button;
mod command_palette;
mod companies;
mod detail;
mod header;
mod healthz;
mod new_company;
mod notifications;
mod profile;
mod sheet;
mod sidebar;
mod theme;
mod toolbar;
mod welcome;

use crate::features::companies::{
    CURRENT_USER, Filters, Logo, NewCompany, add_company, companies_csv, company_by_id,
    filter_companies, profile_by_name,
};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    cookie::CookieLayer,
    font::{Font, font},
    router::{
        BodyLimit, Router, RouterBuilderDiscoverExt, Slot,
        content::multipart::Multipart,
        error::{SeeOther, bad_request, not_found, see_other},
        layout, module_router, page, path_param, query_params,
        response::IntoResponse,
        route,
    },
    runtime::{RuntimeLayer, signal},
    tailwind,
    view::{View, view},
};

/// The body font, a variable Geist (latin subset), served from `fonts/`.
const GEIST: Font = font! {
    "Geist",
    @font-face {
        src: url(asset!("../fonts/Geist-latin.woff2")) format("woff2");
        font-weight: 100 900;
        font-display: swap;
    }
};

/// The display face (Medium only).
const INTER_DISPLAY: Font = font! {
    "InterDisplay",
    @font-face {
        src: url(asset!("../fonts/InterDisplay-Medium.woff2")) format("woff2");
        font-weight: 500;
        font-display: swap;
    }
};

/// Builds the application's router.
pub fn router() -> Router {
    // The pages and layouts of this module and its submodules, with paths derived
    // from the module tree.
    module_router!()
        .discover()
        .assets(AssetBundle::load().unwrap())
        .layer(CookieLayer::new())
        // Lets the browser runtime rerun pages; register it after other layers.
        .layer(RuntimeLayer::new())
        .build()
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en" class=(theme::html_class(cx))>
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"crms"</title>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::font::link(font: GEIST)
                topcoat::font::link(font: INTER_DISPLAY)
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            // Esc closes an open sheet through its close link, so it navigates like a click.
            <body
                class="relative z-0 font-sans antialiased"
                onkeydown="if (event.key === 'Escape') document.querySelector('[role=dialog]:not([inert]) [data-close]')?.click()"
            >
                (slot)
            </body>
        </html>
    })
}

/// The table's sort and filters (ADR 0001). Raw strings: [`Filters::parse`] validates them.
#[query_params(error = bad_request)]
struct HomeQuery {
    sort: Option<String>,
    owner: Option<String>,
    stage: Option<String>,
    window: Option<String>,
    /// Only the page reads these: the open Company Detail or Owner profile.
    company: Option<String>,
    profile: Option<String>,
}

fn filters(cx: &Cx) -> Result<Filters> {
    let q = query_params::<HomeQuery>(cx)?;
    Ok(Filters::parse(
        q.sort.as_deref(),
        q.owner.as_deref(),
        q.stage.as_deref(),
        q.window.as_deref(),
    ))
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let filters = filters(cx)?;
    // An unknown id opens nothing, like an unknown filter value.
    let q = query_params::<HomeQuery>(cx)?;
    let company = q.company.as_deref().and_then(company_by_id);
    // One sheet at a time: the app's links never carry both, and a hand-made URL shows the Company.
    let profile = q
        .profile
        .as_deref()
        .and_then(profile_by_name)
        .filter(|_| company.is_none());
    // Whether the sidebar sheet is open below `lg`.
    let nav_open = signal(cx, || false);
    let rows = filter_companies(&filters);
    let count = rows.len();
    Ok(view! {
        <main inert=(company.is_some() || profile.is_some()) class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(open: &nav_open)
            <section id="companies" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    nav_open: &nav_open,
                    profile: filters.href_with_profile(CURRENT_USER.name),
                    filters: filters,
                )
                toolbar::toolbar(filters: filters, count: count)
                new_company::new_company(filters: filters)
                companies::companies_table(
                    rows: rows,
                    filters: filters,
                    open: company.map(|c| c.id),
                )
            </section>
        </main>
        // Outside `main`, so an open sheet making `main` inert leaves the palette usable.
        command_palette::command_palette(filters: filters)
        detail::company_detail(company: company, filters: filters)
        profile::owner_profile(person: profile, filters: filters)
    })
}

/// Adds a Company from the New Company form, then shows the table with the same filters.
/// The form already checks the name and logo; this refuses what slips past it with a 400.
#[route(POST "/companies", with(BodyLimit::max(3 * 1024 * 1024)))]
async fn create_company(cx: &Cx, mut form: Multipart) -> Result<SeeOther> {
    let mut input = NewCompany::default();
    while let Some(field) = form.next_field().await? {
        let name = field.name().unwrap_or_default().to_owned();
        if name == "logo" {
            let content_type = field.content_type().unwrap_or_default().to_owned();
            let bytes = field.bytes().await?;
            // No file chosen still sends an empty part.
            if !bytes.is_empty() {
                input.logo = Some((content_type, bytes.to_vec()));
            }
            continue;
        }
        let value = field.text().await?;
        match name.as_str() {
            "name" => input.name = value,
            "segment" => input.segment = value,
            "stage" => input.stage = value,
            "owner" => input.owner = value,
            "pipeline" => input.pipeline_value = value,
            "deals" => input.open_deals = value,
            "win" => input.win_probability = value,
            "date" => input.interaction_date = value,
            "type" => input.interaction_type = value,
            _ => {}
        }
    }
    add_company(input).await?.map_err(bad_request)?;
    Ok(see_other(filters(cx)?.href()))
}

path_param!(id);

/// An uploaded logo. Sandboxed so an SVG opened on its own can't run script on this origin.
#[route(GET "/logos/{id}")]
async fn logo(cx: &Cx) -> Result<impl IntoResponse> {
    let Some(Logo::Uploaded {
        content_type,
        bytes,
    }) = company_by_id(id(cx)).map(|c| &c.logo)
    else {
        return Err(not_found().into());
    };
    Ok((
        [
            ("content-type", *content_type),
            ("x-content-type-options", "nosniff"),
            (
                "content-security-policy",
                "default-src 'none'; style-src 'unsafe-inline'; sandbox",
            ),
        ],
        bytes.to_vec(),
    ))
}

/// The rows the table shows for the same query string, as a CSV download.
#[route(GET "/companies.csv")]
async fn export_csv(cx: &Cx) -> Result<impl IntoResponse> {
    let csv = companies_csv(&filter_companies(&filters(cx)?));
    Ok((
        [
            ("content-type", "text/csv; charset=utf-8"),
            (
                "content-disposition",
                "attachment; filename=\"companies.csv\"",
            ),
        ],
        csv,
    ))
}
