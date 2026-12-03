mod button;
mod companies;
mod header;
mod healthz;
mod sidebar;
mod toolbar;

use crate::features::companies::{Filters, filter_companies};
use topcoat::{
    Result,
    asset::{AssetBundle, RouterBuilderAssetExt, asset},
    context::Cx,
    font::{Font, font},
    router::{Router, RouterBuilderDiscoverExt, Slot, layout, module_router, page, query_params},
    runtime::{RuntimeLayer, signal},
    tailwind,
    view::{View, view},
};

/// crmx's body font, a variable Geist (latin subset), served from `fonts/`.
const GEIST: Font = font! {
    "Geist",
    @font-face {
        src: url(asset!("../fonts/Geist-latin.woff2")) format("woff2");
        font-weight: 100 900;
        font-display: swap;
    }
};

/// crmx's display face (Medium only).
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
        // Lets the browser runtime rerun pages; register it after other layers.
        .layer(RuntimeLayer::new())
        .build()
}

#[layout]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en">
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
            <body class="relative z-0 font-sans antialiased">(slot)</body>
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
}

#[page]
async fn home(cx: &Cx) -> Result<impl View> {
    let q = query_params::<HomeQuery>(cx)?;
    let filters = Filters::parse(
        q.sort.as_deref(),
        q.owner.as_deref(),
        q.stage.as_deref(),
        q.window.as_deref(),
    );
    // Whether the sidebar sheet is open below `lg`.
    let nav_open = signal(cx, || false);
    Ok(view! {
        <main class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(open: &nav_open)
            <section id="companies" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(nav_open: &nav_open)
                toolbar::toolbar(filters: filters)
                companies::companies_table(rows: filter_companies(&filters))
            </section>
        </main>
    })
}
