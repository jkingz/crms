//! The public landing page: what CRMS is, with Sign up and Sign in. Signed-out visitors are
//! sent here (#41). The preview is the real Companies table on the demo data.

use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    icon::{IconData, icon},
    metadata::{Image, Metadata, OpenGraph, Robots, Twitter, TwitterCard, Url},
    router::{page, query_params},
    view::{View, attributes, component, view},
};

use crate::{
    app::{button, companies::companies_table, legal, theme::theme_toggle},
    features::companies::{Filters, encode, filter_companies},
    icons,
};

const FEATURES: [(IconData, &str, &str); 3] = [
    (
        icons::FILTER,
        "One pipeline view",
        "Sort by Pipeline Value, Win Probability or Last Interaction. Filter by Owner, Stage and Activity Window. Every view is a link you can share.",
    ),
    (
        icons::BAR_CHART,
        "Health at a glance",
        "Open any Company for its Pipeline Health, Activity Trend and Score Cards without leaving the list.",
    ),
    (
        icons::SEARCH,
        "Jump anywhere",
        "Press Cmd or Ctrl and K to find a Company by name, Owner, Segment or Stage.",
    ),
];

#[query_params(error = bad_request)]
struct WelcomeQuery {
    /// The page a signed-out visitor asked for; passed on to sign-in.
    next: Option<String>,
}

/// The one page search engines may index, with the link preview other sites show for it.
#[page(with(Metadata::new()
    .title("CRMS: a quiet sales CRM for small B2B teams")
    .description("Track Companies, Deals, Forecast and Activities in one fast table. Free while in preview; try the read-only demo with sample data.")
    .canonical(Url::Current)
    .robots(Robots::new().index(true).follow(true))
    .open_graph(OpenGraph::new().site_name("CRMS").image(
        Image::new(asset!("../../assets/og.png"))
            .size(1200, 630)
            .alt("The CRMS Companies table: Pipeline Value, Win Probability and Activity Trend per Company"),
    ))
    .twitter(Twitter::new().card(TwitterCard::SummaryLargeImage))))]
async fn welcome(cx: &Cx) -> Result<impl View> {
    let sign_in = match &query_params::<WelcomeQuery>(cx)?.next {
        Some(next) => format!("/sign-in?next={}", encode(next)),
        None => "/sign-in".to_owned(),
    };
    let rows: Vec<_> = filter_companies(&Filters::default())
        .into_iter()
        .take(8)
        .collect();
    Ok(view! {
        <div class="flex min-h-dvh flex-col">
            <header class="border-border flex shrink-0 items-center justify-between gap-2 border-b px-4 py-[14px] sm:px-6">
                <a href="/welcome" class="flex items-center gap-2 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                    <span class="lead-style font-medium">"CRMS"</span>
                </a>
                <nav aria-label="Account" class="flex items-center gap-1">
                    theme_toggle()
                    <a href=(sign_in.as_str()) class=(button::ghost_sm())>"Sign in"</a>
                    <a href="/sign-up" class=(button::primary_sm())>"Sign up"</a>
                </nav>
            </header>

            <main class="flex-1">
                <section class="mx-auto flex max-w-(--max-width-global) flex-col items-start gap-6 px-(--padding-global) pt-16 pb-12 sm:pt-24 sm:pb-16">
                    <p class="eyebrow-style text-subtle">"Sales CRM for account executives"</p>
                    <h1 class="font-display max-w-[18ch] text-[36px] leading-[1.05] tracking-[-0.02em] text-balance sm:text-[56px]">
                        "Every Company you sell to, in one quiet table."
                    </h1>
                    <p class="text-soft max-w-[54ch] text-[16px] leading-[1.5] text-pretty">
                        "Track Pipeline Value, Win Probability and the last time you talked, for every account you own. Filter to what needs you this week and open any Company in one click."
                    </p>
                    <div class="flex flex-wrap items-center gap-2">
                        // A POST, so link prefetchers and crawlers don't open demo sessions.
                        <form method="post" action="/demo">
                            <button type="submit" data-busy="true" class=(button::primary_lg())>"Try the demo"</button>
                        </form>
                        <a href="/sign-up" class=(button::secondary_lg())>"Create your account"</a>
                    </div>
                </section>

                <section aria-label="Product preview" class="mx-auto max-w-(--max-width-global) px-(--padding-global)">
                    // The live table on the demo data; a picture of the product, so not interactive.
                    <div
                        inert=(true)
                        aria-hidden="true"
                        class="border-line-strong bg-background shadow-overlay flex h-[360px] flex-col overflow-hidden rounded-xl border select-none sm:h-auto"
                    >
                        companies_table(rows: rows, filters: Filters::default(), open: None)
                    </div>
                </section>

                <section class="mx-auto grid max-w-(--max-width-global) gap-8 px-(--padding-global) py-16 sm:grid-cols-3 sm:py-24">
                    for (glyph, title, body) in FEATURES {
                        feature(glyph: glyph, title: title, body: body)
                    }
                </section>
            </main>

            <footer class="border-border caption-style text-subtle flex shrink-0 items-center justify-between gap-2 border-t px-4 py-4 sm:px-6">
                <span>"CRMS"</span>
                <nav aria-label="Footer" class="flex flex-wrap items-center gap-4">
                    <a href="/privacy" class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Privacy"</a>
                    <a href="/terms" class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Terms"</a>
                    <a href=(legal::CONTACT_HREF) class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Contact"</a>
                    <a href=(sign_in.as_str()) class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Sign in"</a>
                </nav>
            </footer>
        </div>
    })
}

#[component]
async fn feature(
    cx: &Cx,
    glyph: IconData,
    title: &'static str,
    body: &'static str,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex flex-col gap-3">
            <span class="bg-secondary text-icon flex size-8 items-center justify-center rounded-lg shadow-[0px_0px_0px_1px_var(--border)]">
                icon(data: glyph, attrs: attributes! { aria-hidden="true" class="size-3.5" })
            </span>
            <h2 class="h3-style font-medium">(title)</h2>
            <p class="text-soft leading-[1.5]">(body)</p>
        </div>
    })
}
