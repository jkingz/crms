//! The public landing page: what CRMS does today, with the read-only demo as the main action.
//! Signed-out visitors are sent here (#41). The preview is the real Companies table on the demo
//! data. Motion comes from `assets/landing.ts` (ADR 0004); without it every section still reads.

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
    features::{
        companies::{
            Filters, companies, encode, filter_companies, format_money, owners, profile_totals,
        },
        db::{WorkspaceId, demo_workspace},
        deals::{Phase, deals},
    },
    icons,
};

/// One entry per page of the app, in sidebar order, after the Deals Board card. Every claim here
/// must match the app today.
const FEATURES: [(IconData, &str, &str); 5] = [
    (
        icons::BUILDING,
        "Companies",
        "One row per Company with Pipeline Value, Win Probability, Last Interaction and Trend. Sort, filter by Owner, Stage and Activity Window, and share the view as a link.",
    ),
    (
        icons::BAR_CHART,
        "Forecast",
        "Pick a quarter and see, per Owner, the Deals closing in it: Open, Weighted by Win Probability, and Won.",
    ),
    (
        icons::LIST,
        "Activities",
        "Every Call, Email, Meeting and Note, newest first, filtered by Owner, kind and date. A Company's newest Activity is its Last Interaction.",
    ),
    (
        icons::BOOK_CLOSED,
        "Contacts",
        "The people at your Companies, with job title, email and phone, filtered by the Company's Owner and Segment.",
    ),
    (
        icons::SEARCH,
        "Command palette and Notifications",
        "Press Cmd or Ctrl and K to find a Company by name, Owner, Segment or Stage. The bell collects mentions, Stage changes and invites.",
    ),
];

/// True of the app today, each with the figure that proves it: (figure, term, detail).
const FACTS: [(&str, &str, &str); 4] = [
    (
        "30 days",
        "Argon2id passwords",
        "Passwords are stored only as Argon2id hashes, and sessions end 30 days after sign-in.",
    ),
    (
        "/companies.csv",
        "CSV export",
        "Export the Companies table as CSV, filtered the way you see it or just the rows you select.",
    ),
    (
        "/api/v1",
        "JSON API",
        "Trade your email and password for a token, then read Companies, Owners and Notifications as JSON.",
    ),
    (
        "10 per 15 min",
        "Limited sign-in attempts",
        "Too many sign-in, sign-up or demo attempts from one address, or sign-ins to one email, are refused for a while.",
    ),
];

const FAQ: [(&str, &str); 4] = [
    (
        "Who can see my data?",
        "Every signed-in User sees and can edit every Company, and anyone can sign up. CRMS is built for one team working one pipeline, so there are no per-User permissions yet. Don't add real customer data until sign-up is limited.",
    ),
    (
        "What is the demo?",
        "One click signs you in to the built-in sample Companies, Deals and Contacts as a read-only Demo User. Look around as much as you like; nothing you do there is saved.",
    ),
    (
        "Can I get my data out?",
        "Yes. Export any view of the Companies table as CSV, or read it through the JSON API.",
    ),
    (
        "Where does it run?",
        "The app runs on Render, and what Users add (accounts, Companies, logos) is stored in Neon Postgres.",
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
    // The preview shows the Demo Workspace.
    let demo = demo_workspace().await?;
    let owners = owners(demo).await?;
    let all = filter_companies(companies(demo).await?, &Filters::default(), &owners);
    let (open_deals, pipeline, _) = profile_totals(&all);
    let ledger = format!(
        "{} Companies · ${} across {open_deals} open Deals",
        all.len(),
        format_money(pipeline)
    );
    let rows: Vec<_> = all.into_iter().take(8).collect();
    Ok(view! {
        <div class="flex min-h-dvh flex-col">
            <header class="border-border flex shrink-0 items-center justify-between gap-2 border-b px-4 py-4 sm:px-6">
                <a href="/welcome" class="flex items-center gap-2 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                    <span class="lead-style font-medium">"CRMS"</span>
                </a>
                <nav aria-label="Account" class="flex items-center gap-1">
                    theme_toggle()
                    <a href=(sign_in.as_str()) class=(button::ghost_sm())>"Sign in"</a>
                    <a href="/sign-up" class=(button::secondary_sm())>"Sign up"</a>
                </nav>
            </header>

            <main class="flex-1">
                <section class="mx-auto flex max-w-(--max-width-global) flex-col gap-6 px-(--padding-global) pt-16 pb-10 sm:pt-20">
                    <p class="text-subtle text-[14px] leading-none">"Sales CRM for small B2B teams"</p>
                    <div class="grid gap-6 lg:grid-cols-[minmax(0,7fr)_minmax(0,5fr)] lg:items-end lg:gap-16">
                        <h1 data-hero-title="" class="font-display max-w-[16ch] text-[40px] leading-[1.04] tracking-[-0.03em] text-balance sm:text-[64px]">
                            "Every Company you sell to, in one quiet table"
                        </h1>
                        <div data-hero-rest="" class="flex flex-col items-start gap-6">
                            <p class="text-soft max-w-[44ch] text-[16px] leading-[1.5] text-pretty">
                                "Track Pipeline Value, Win Probability and the last time you talked, for every account you own. Move Deals through their Phases, see the quarter's Forecast and open any Company in one click."
                            </p>
                            <div class="flex flex-wrap items-center gap-2">
                                // A POST, so link prefetchers and crawlers don't open demo sessions.
                                <form method="post" action="/demo">
                                    <button type="submit" data-busy="true" class=(button::primary_lg())>"Try the demo"</button>
                                </form>
                                <a href="/sign-up" class=(button::secondary_lg())>"Create your account"</a>
                            </div>
                        </div>
                    </div>
                </section>

                <section aria-label="Product preview" class="mx-auto flex max-w-(--max-width-global) flex-col gap-3 px-(--padding-global)">
                    // The ledger line: the demo's real totals, and what the demo is.
                    <div class="caption-style text-subtle flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
                        <span class="text-foreground tabular-nums">(ledger)</span>
                        <span>"Sample data, read-only: nothing you do in the demo is saved"</span>
                    </div>
                    // The live table on the demo data; a picture of the product, so not interactive.
                    // The Action column is dropped (nothing to act on), and below sm only Company,
                    // Open Deals and Pipeline Value stay, so nothing is squeezed or clipped.
                    <div
                        data-preview=""
                        inert=(true)
                        aria-hidden="true"
                        class="border-line-strong bg-background shadow-overlay flex h-[360px] flex-col overflow-hidden rounded-xl border select-none sm:h-auto [&_[role=table]]:grid-cols-[repeat(8,max-content)] [&_[role=row]>*:nth-child(9)]:hidden max-sm:[&_[role=table]]:grid-cols-[repeat(3,max-content)] max-sm:[&_[role=row]>*:nth-child(2)]:hidden max-sm:[&_[role=row]>*:nth-child(3)]:hidden max-sm:[&_[role=row]>*:nth-child(n+6)]:hidden"
                    >
                        companies_table(rows: rows, filters: Filters::default(), open: None, owners: owners, first: false)
                    </div>
                </section>

                <section aria-labelledby="features" class="mx-auto grid max-w-(--max-width-global) gap-10 px-(--padding-global) py-16 sm:py-24 lg:grid-cols-2 lg:gap-16">
                    // Held in view beside the list it introduces, so the column never ends in white space.
                    <div class="flex flex-col gap-10 lg:sticky lg:top-24 lg:self-start">
                        <h2 id="features" class="font-display max-w-[16ch] text-[28px] leading-[1.1] tracking-[-0.02em] text-balance sm:text-[40px]">
                            "The whole pipeline, one page each"
                        </h2>
                        <div data-reveal="">
                            deals_board_card(workspace: demo)
                        </div>
                    </div>
                    <ul data-reveal="" class="flex flex-col">
                        for (glyph, title, body) in FEATURES {
                            feature(glyph: glyph, title: title, body: body)
                        }
                    </ul>
                </section>

                <section aria-labelledby="facts" class="border-border border-y">
                    <div class="mx-auto flex max-w-(--max-width-global) flex-col gap-10 px-(--padding-global) py-16 sm:py-24">
                        <h2 id="facts" class="font-display text-[28px] leading-[1.1] tracking-[-0.02em] sm:text-[40px]">"Small, and honest about it"</h2>
                        <dl data-reveal="" class="grid gap-x-8 gap-y-10 sm:grid-cols-2 lg:grid-cols-4">
                            for (figure, term, detail) in FACTS {
                                <div class="border-border flex flex-col gap-3 border-t pt-4">
                                    <dt class="flex flex-col gap-3">
                                        <span class="font-display text-[24px] leading-none tracking-[-0.02em] tabular-nums">(figure)</span>
                                        <span class="h2-style">(term)</span>
                                    </dt>
                                    <dd class="text-soft leading-[1.5]">(detail)</dd>
                                </div>
                            }
                        </dl>
                    </div>
                </section>

                <section aria-labelledby="faq" class="mx-auto flex max-w-(--max-width-global) flex-col gap-10 px-(--padding-global) py-16 sm:py-24">
                    <h2 id="faq" class="font-display text-[28px] leading-[1.1] tracking-[-0.02em] sm:text-[40px]">"Questions"</h2>
                    <div data-reveal="" class="border-border flex max-w-[72ch] flex-col border-t">
                        for (question, answer) in FAQ {
                            <details class="group border-border border-b">
                                <summary class="hover:text-foreground flex cursor-pointer list-none items-center justify-between gap-4 rounded-lg py-4 outline-none focus-visible:ring-2 focus-visible:ring-ring [&::-webkit-details-marker]:hidden">
                                    <span class="h2-style">(question)</span>
                                    icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="text-icon size-3.5 shrink-0 transition-transform duration-150 ease-power3-out group-open:rotate-180" })
                                </summary>
                                <p class="text-soft max-w-[64ch] pb-4 leading-[1.5] text-pretty">(answer)</p>
                            </details>
                        }
                    </div>
                </section>

                <section class="mx-auto flex max-w-(--max-width-global) flex-col items-start gap-6 px-(--padding-global) pb-16 sm:pb-24">
                    <h2 class="font-display max-w-[20ch] text-[28px] leading-[1.1] tracking-[-0.02em] text-balance sm:text-[40px]">"See it with sample data first"</h2>
                    <form method="post" action="/demo">
                        <button type="submit" data-busy="true" class=(button::primary_lg())>"Try the demo"</button>
                    </form>
                </section>
            </main>

            <footer class="border-border caption-style text-subtle flex shrink-0 flex-wrap items-center justify-between gap-2 border-t px-4 py-4 sm:px-6">
                <span>"CRMS"</span>
                <nav aria-label="Footer" class="flex flex-wrap items-center gap-4">
                    <a href="/privacy" class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Privacy"</a>
                    <a href="/terms" class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Terms"</a>
                    <a href=(legal::CONTACT_HREF) class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Contact"</a>
                    <a href=(sign_in.as_str()) class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Sign in"</a>
                    <a href="/sign-up" class="hover:text-foreground transition-colors duration-150 ease-power3-out">"Sign up"</a>
                </nav>
            </footer>
        </div>
        // Landing page only (ADR 0004): GSAP and its plugins, then Lenis, then the page's motion.
        <script src=(asset!("../../assets/vendor/gsap.min.js"))></script>
        <script src=(asset!("../../assets/vendor/ScrollTrigger.min.js"))></script>
        <script src=(asset!("../../assets/vendor/SplitText.min.js"))></script>
        <script src=(asset!("../../assets/vendor/MotionPathPlugin.min.js"))></script>
        <script src=(asset!("../../assets/vendor/lenis.min.js"))></script>
        <script src=(asset!("../../assets/landing.js"))></script>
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
        <li class="border-border flex flex-col gap-3 border-t py-6 first:pt-4 last:pb-0">
            <h3 class="h2-style flex items-center gap-2.5">
                icon(data: glyph, attrs: attributes! { aria-hidden="true" class="text-subtle size-4 shrink-0" })
                (title)
            </h3>
            <p class="text-soft max-w-[56ch] leading-[1.5] text-pretty">(body)</p>
        </li>
    })
}

/// The Deals Board card: a Deal travelling its Phases to Won (`assets/landing.ts`), over the
/// demo's Deal count in each of those Phases.
#[component]
async fn deals_board_card(cx: &Cx, workspace: WorkspaceId) -> Result<impl View> {
    let all = deals(workspace).await?;
    let phases: Vec<_> = Phase::ALL
        .into_iter()
        .filter(|p| *p != Phase::Lost)
        .map(|p| (p.label(), all.iter().filter(|d| d.phase == p).count()))
        .collect();
    Ok(view! {
        <div class="bg-card border-border flex flex-col gap-6 rounded-xl border p-6">
            <div class="flex flex-col gap-3">
                <h3 class="h2-style flex items-center gap-2.5">
                    icon(data: icons::CLIPBOARD, attrs: attributes! { aria-hidden="true" class="text-subtle size-4 shrink-0" })
                    "Deals Board"
                </h3>
                <p class="text-soft max-w-[48ch] leading-[1.5] text-pretty">"One column per Phase, from Discovery to Won and Lost, with a card for each Deal and its value."</p>
            </div>
            <div aria-hidden="true" class="flex flex-col gap-3">
                <svg viewBox="0 0 300 40" class="h-12 w-full overflow-visible">
                    <path data-deal-path="" d="M10 20 C 60 4, 90 36, 150 20 S 240 4, 290 20" fill="none" class="stroke-line-strong" stroke-width="2" stroke-linecap="round"></path>
                    <circle data-deal-dot="" cx="10" cy="20" r="6" class="fill-primary"></circle>
                </svg>
                <div class="border-border grid grid-cols-4 border-t pt-3">
                    for (label, count) in phases {
                        <div class="flex flex-col gap-2 [&:nth-child(2)]:items-center [&:nth-child(3)]:items-center [&:last-child]:items-end">
                            <span class="font-display text-[24px] leading-none tracking-[-0.02em] tabular-nums">(count)</span>
                            <span class="caption-style text-subtle">(label)</span>
                        </div>
                    }
                </div>
            </div>
        </div>
    })
}
