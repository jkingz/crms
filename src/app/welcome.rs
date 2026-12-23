//! The public landing page: what CRMS does today, with the read-only demo as the main action.
//! Signed-out visitors are sent here (#41). Everything it pictures is the real app on the demo
//! data. The visit plays out as a Deal: a meter in the header climbs from Discovery to Won as the
//! page scrolls. Motion comes from `assets/landing.ts` (ADR 0004); without it every section still
//! reads, and nothing is hidden.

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
    app::{
        button,
        companies::{companies_table, owner_avatar, segment_bar},
        deals::deal_card,
        detail::detail_body,
        legal,
        theme::theme_toggle,
    },
    features::{
        companies::{
            Company, Filters, Owner, OwnerDetails, companies, encode, filter_companies,
            format_money, owner_details, owner_of, owners, profile_accounts, profile_totals,
        },
        db::demo_workspace,
        deals::{Deal, Phase, Quarter, deals_with, forecast_of},
    },
    icons,
};

/// Section headings, and the wrap every section shares.
const H2: &str = "font-display font-medium text-[36px] leading-[1.02] tracking-[-0.03em] text-balance sm:text-[56px] lg:text-[72px]";
const WRAP: &str = "mx-auto w-full max-w-(--max-width-global) px-(--padding-global)";
const LEAD: &str = "text-soft max-w-[46ch] text-[16px] leading-[1.5] text-pretty sm:text-[18px]";

/// What surrounds the Company sheet. Every claim here must match the app today.
const AROUND: [(IconData, &str, &str); 4] = [
    (
        icons::BUILDING,
        "Companies",
        "Sort and filter by Owner, Team, Segment, Stage or last Activity, then share the view as a link.",
    ),
    (
        icons::BOOK_CLOSED,
        "Contacts",
        "The people at each Company, with job title, email and phone.",
    ),
    (
        icons::LIST,
        "Activities",
        "Calls, Emails, Meetings and Notes in one feed. The newest sets a Company's Last Interaction.",
    ),
    (
        icons::SEARCH,
        "Command palette",
        "Cmd or Ctrl and K finds any Company by name, Owner, Segment or Stage.",
    ),
];

/// The sample Call: who speaks, then the words, with the phrase CRMS keeps and its field.
type Line = (
    &'static str,
    &'static [(&'static str, Option<&'static str>)],
);
const CALL: [Line; 4] = [
    (
        "Voice agent",
        &[("Thanks for calling. Who am I speaking with?", None)],
    ),
    (
        "Caller",
        &[
            ("This is ", None),
            ("Mia Santos", Some("contact")),
            (" at ", None),
            ("Acme Rockets", Some("company")),
            (". We need ", None),
            ("pricing", Some("about")),
            (" for 40 seats.", None),
        ],
    ),
    ("Voice agent", &[("Where should we send it?", None)]),
    (
        "Caller",
        &[
            ("mia@acme.example", Some("email")),
            (". Can you get us ", None),
            ("a quote by Friday", Some("next")),
            ("?", None),
        ],
    ),
];

/// What the sample Call becomes: (field, label, value).
const RECORD: [(&str, &str, &str); 5] = [
    ("company", "Company", "Acme Rockets"),
    ("contact", "Contact", "Mia Santos"),
    ("email", "Email", "mia@acme.example"),
    ("about", "Call about", "Pricing"),
    ("next", "Next step", "A quote by Friday"),
];

/// True of the app today, each with the figure that proves it: (figure, term, detail).
const FACTS: [(&str, &str, &str); 4] = [
    (
        "Argon2id",
        "Password hashing",
        "Passwords are stored only as hashes, and a session ends 30 days after sign-in.",
    ),
    (
        "10 / 15 min",
        "Sign-in limit",
        "After too many attempts from one address, or on one email, sign-in is refused for a while.",
    ),
    (
        "CSV",
        "Export",
        "Take the Companies table with you, filtered the way you see it or just the rows you tick.",
    ),
    (
        "/api/v1",
        "JSON API",
        "Trade your email and password for a token, then read Companies and Owners as JSON.",
    ),
];

const FAQ: [(&str, &str); 6] = [
    (
        "Who can see my data?",
        "Only the Members of your Workspace. Signing up creates one of your own, and its Companies, Deals, Contacts and Activities never show in another. While CRMS is in preview, don't add real customer data yet.",
    ),
    (
        "What does it cost?",
        "Nothing while it is in preview. There is no card to enter.",
    ),
    (
        "What is the demo?",
        "One click signs you in to sample Companies, Deals and Contacts as a read-only Demo User. Look around as much as you like; nothing you do there is saved.",
    ),
    (
        "How does the phone call part work?",
        "Your voice agent sends each finished call to CRMS, which saves it before anything else happens. An LLM then reads the transcript. A call it can't place on one of your Companies is kept with the reason, and you can replay it. It is in early access, set up one Workspace at a time.",
    ),
    (
        "Can I get my data out?",
        "Yes. Export any view of the Companies table as CSV, or read it through the JSON API.",
    ),
    (
        "Where does it run?",
        "The app runs on Vercel, and what you add is stored in Neon Postgres, both in the United States.",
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
    // Everything pictured is the Demo Workspace, read once here and shared by the sections: nothing
    // shows until the last query answers, and in production each is a network round trip.
    let demo = demo_workspace().await?;
    let (owners, all) = tokio::try_join!(owners(demo), companies(demo))?;
    let all = filter_companies(all, &Filters::default(), &owners);
    let company = all.iter().find(|c| c.id == "lvmh").or(all.first()).cloned();
    let (deals, details) = tokio::try_join!(deals_with(demo, &all), async {
        match &company {
            Some(c) => owner_details(demo, &c.owner).await,
            None => Ok(None),
        }
    })?;
    let (open_deals, pipeline, _) = profile_totals(&all);
    let ledger = format!(
        "{} Companies · ${} across {open_deals} open Deals",
        all.len(),
        format_money(pipeline)
    );
    let rows: Vec<_> = all.iter().take(8).cloned().collect();
    Ok(view! {
        <div class="flex min-h-dvh flex-col">
            <header data-header="" class="bg-background border-border sticky top-0 z-40 flex h-16 shrink-0 items-center justify-between gap-2 border-b px-4 sm:px-6">
                <a href="/welcome" class="flex items-center gap-2 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring">
                    icon(data: icons::LOGO, attrs: attributes! { aria-hidden="true" class="size-8 shrink-0 overflow-visible" })
                    <span class="lead-style font-medium">"CRMS"</span>
                </a>
                // The visit as a Deal; shown by assets/landing.ts, which moves it.
                <div data-visit="" hidden=(true) aria-hidden="true" class="caption-style text-soft absolute left-1/2 hidden -translate-x-1/2 items-center gap-3 md:[&:not([hidden])]:flex">
                    <span data-visit-phase="" class="w-20 text-right">"Discovery"</span>
                    segment_bar(percent: 0, width: "w-40")
                    <span data-visit-percent="" class="text-foreground w-20 tabular-nums">"0%"</span>
                </div>
                <nav aria-label="Account" class="flex items-center gap-1">
                    theme_toggle()
                    <a href=(sign_in.as_str()) class=(button::ghost_sm())>"Sign in"</a>
                    <a href="/sign-up" class=(button::secondary_sm())>"Sign up"</a>
                </nav>
            </header>

            <main class="flex-1 overflow-x-clip">
                <section data-hero="" class="relative isolate flex flex-col gap-10 pt-44 lg:gap-12 lg:pt-16">
                    hero_wall(deals: &deals, owners: &owners)
                    <div class=(format!("{WRAP} flex flex-col gap-8 lg:gap-10"))>
                        <h1 data-hero-title="" class="font-display text-[clamp(2.75rem,8.6vw,7.25rem)] leading-[0.95] tracking-[-0.045em]">
                            "The whole pipeline " <br class="max-sm:hidden"> "in one quiet table"
                        </h1>
                        <div data-hero-rest="" class="flex flex-col items-start gap-6 lg:flex-row lg:items-center lg:justify-between lg:gap-16">
                            <p class=(LEAD)>
                                "CRMS is a sales CRM for small B2B teams. See what each account is worth, how likely it is to close and when you last talked."
                            </p>
                            <div class="flex flex-wrap items-center gap-3">
                                // A POST, so link prefetchers and crawlers don't open demo sessions.
                                demo_button()
                                <a href="/sign-up" class=(button::secondary_lg())>"Create your account"</a>
                            </div>
                        </div>
                    </div>
                    <div role="group" aria-label="Product preview" class=(format!("{WRAP} flex flex-col gap-3"))>
                        // The ledger line: the demo's real totals, and what the demo is.
                        <div class="caption-style text-subtle flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
                            <span class="text-foreground tabular-nums">(ledger)</span>
                            <span class="flex items-center gap-4">
                                "Sample data, read-only"
                                // Motion that never ends needs a way to stop it (WCAG 2.2.2).
                                <label class="flex cursor-pointer items-center gap-1.5 motion-reduce:hidden pointer-coarse:min-h-11">
                                    <input type="checkbox" data-pause="" autocomplete="off" class="accent-primary size-3.5 cursor-pointer outline-none focus-visible:ring-2 focus-visible:ring-ring">
                                    "Pause background"
                                </label>
                            </span>
                        </div>
                        // The live table on the demo data; a picture of the product, so not interactive.
                        // The Action column is dropped (nothing to act on), and below sm only Company,
                        // Open Deals and Pipeline Value stay, so nothing is squeezed or clipped.
                        <div
                            data-preview=""
                            inert=(true)
                            aria-hidden="true"
                            class="border-line-strong bg-background shadow-overlay flex h-[360px] origin-top flex-col overflow-hidden rounded-xl border select-none sm:h-auto [&_[role=table]]:grid-cols-[repeat(8,max-content)] [&_[role=row]>*:nth-child(9)]:hidden sm:max-lg:[&_[role=table]]:grid-cols-[repeat(6,max-content)] sm:max-lg:[&_[role=row]>*:nth-child(n+7)]:hidden max-sm:[&_[role=table]]:grid-cols-[repeat(3,max-content)] max-sm:[&_[role=row]>*:nth-child(2)]:hidden max-sm:[&_[role=row]>*:nth-child(3)]:hidden max-sm:[&_[role=row]>*:nth-child(n+6)]:hidden"
                        >
                            companies_table(rows: rows, filters: Filters::default(), open: None, owners: owners.clone(), first: false)
                        </div>
                    </div>
                </section>

                call_scene()
                board(all: &deals, owners: &owners)
                account(company: company, details: details, owners: &owners)
                team(companies: &all, owners: &owners)

                <section aria-labelledby="facts" class="border-border border-t">
                    <div class=(format!("{WRAP} flex flex-col gap-12 py-20 sm:py-32 lg:gap-20"))>
                        <h2 id="facts" class=(format!("{H2} max-w-[16ch]"))>"Answers for whoever signs it off"</h2>
                        <dl class="grid gap-x-8 gap-y-10 sm:grid-cols-2">
                            for (figure, term, detail) in FACTS {
                                <div class="border-line-strong flex flex-col gap-4 border-t pt-5">
                                    <dt class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-3">
                                        <span class="font-display text-[36px] leading-none tracking-[-0.03em] tabular-nums sm:text-[56px]">(figure)</span>
                                        <span class="h2-style">(term)</span>
                                    </dt>
                                    <dd class="text-soft max-w-[44ch] text-[16px] leading-[1.5] text-pretty">(detail)</dd>
                                </div>
                            }
                        </dl>
                    </div>
                </section>

                <section aria-labelledby="faq" class="border-border border-t">
                    <div class=(format!("{WRAP} grid gap-10 py-20 sm:py-32 lg:grid-cols-[5fr_7fr] lg:gap-16"))>
                        <h2 id="faq" class=(H2)>"Questions"</h2>
                        <div class="border-line-strong flex flex-col border-t">
                            for (question, answer) in FAQ {
                                <details class="group border-line-strong border-b">
                                    <summary class="flex cursor-pointer list-none items-center justify-between gap-4 rounded-lg py-5 outline-none focus-visible:ring-2 focus-visible:ring-ring [&::-webkit-details-marker]:hidden">
                                        <span class="text-[18px] leading-tight font-medium">(question)</span>
                                        icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="text-icon size-4 shrink-0 transition-transform duration-150 ease-power3-out group-open:rotate-180" })
                                    </summary>
                                    <p class="text-soft max-w-[60ch] pb-6 text-[16px] leading-[1.5] text-pretty">(answer)</p>
                                </details>
                            }
                        </div>
                    </div>
                </section>

                // The Deal closes: the header's meter, as wide as the page.
                <section data-close="" aria-labelledby="close" class="border-border flex min-h-[calc(100svh-4rem)] flex-col justify-between gap-10 border-t pt-20 sm:pt-32">
                    <div class=(format!("{WRAP} flex flex-col items-start gap-8 lg:flex-row lg:items-end lg:justify-between"))>
                        <h2 id="close" class="font-display font-medium text-[clamp(2.75rem,8.6vw,7.25rem)] leading-[0.95] tracking-[-0.045em]">"Call this " <br> "one Won"</h2>
                        <div class="flex flex-wrap items-center gap-3">
                            <a href="/sign-up" class=(button::primary_lg())>"Create your account"</a>
                            <form method="post" action="/demo">
                                <button type="submit" data-busy="true" class=(button::secondary_lg())>"Try the demo"</button>
                            </form>
                        </div>
                    </div>
                    <div data-meter="" aria-hidden="true" class="flex h-[42svh] items-end gap-1 px-1 sm:gap-1.5 sm:px-1.5">
                        for i in 0..36_u32 {
                            <span
                                class=(format!("flex-1 origin-bottom rounded-[2px] {} {}", if i < 12 { "bg-danger" } else if i < 24 { "bg-warning" } else { "bg-success" }, if i % 2 == 0 { "max-sm:hidden" } else { "" }))
                                style=(format!("height:{}%", 10 + 90 * i * i / (35 * 35)))
                            ></span>
                        }
                    </div>
                </section>
            </main>

            <footer class="border-border caption-style text-subtle flex shrink-0 flex-wrap items-center justify-between gap-2 border-t px-4 py-4 sm:px-6">
                <span>"CRMS"</span>
                <nav aria-label="Footer" class="flex flex-wrap items-center gap-x-4 [&_a]:py-2">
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
        <script src=(asset!("../../assets/vendor/lenis.min.js"))></script>
        <script src=(asset!("../../assets/landing.js"))></script>
    })
}

#[component]
async fn demo_button(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <form method="post" action="/demo">
            <button type="submit" data-busy="true" class=(button::primary_lg())>"Try the demo"</button>
        </form>
    })
}

/// A sample phone call and the record it becomes. From `lg` up, `assets/landing.ts` holds the
/// section still while each kept phrase travels from the transcript into its field.
#[component]
async fn call_scene(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <section data-call="" aria-labelledby="calls" class="bg-primary text-primary-foreground relative mt-20 flex flex-col justify-center overflow-hidden sm:mt-32 lg:min-h-[calc(100svh-4rem)]">
            <div class=(format!("{WRAP} grid gap-12 py-20 lg:grid-cols-[7fr_5fr] lg:items-center lg:gap-16 lg:py-12"))>
                <div class="flex flex-col gap-10 lg:gap-12">
                    <h2 id="calls" class=(H2)>"A phone call files itself"</h2>
                    <div class="flex flex-col gap-5">
                        for (speaker, words) in CALL {
                            <div class="grid gap-2 sm:grid-cols-[6.5rem_1fr] sm:items-baseline">
                                <span class="caption-style text-primary-foreground/80">(speaker)</span>
                                <p data-line="" class="text-[20px] leading-[1.4] sm:text-[26px]">
                                    for (text, field) in words {
                                        if let Some(field) = field {
                                            <span data-take=(*field) class="bg-primary-foreground/20 rounded-md px-1 py-0.5 whitespace-nowrap">(*text)</span>
                                        } else {
                                            (*text)
                                        }
                                    }
                                </p>
                            </div>
                        }
                    </div>
                </div>
                <div class="flex flex-col gap-6">
                    <div class="bg-background text-foreground shadow-overlay flex flex-col rounded-xl">
                        <div class="border-border flex items-center justify-between gap-3 border-b px-5 py-4">
                            <span class="flex items-center gap-2.5 font-medium">
                                icon(data: icons::PHONE_CALL, attrs: attributes! { aria-hidden="true" class="text-subtle size-4 shrink-0" })
                                "Inbound Call"
                            </span>
                            <span data-status="" class="caption-style inline-flex h-[22px] items-center rounded-full border border-(--tag-green-border) bg-(--tag-green-bg) px-2 text-(--tag-green-text)">"Processed"</span>
                        </div>
                        <dl class="flex flex-col px-5">
                            for (field, label, value) in RECORD {
                                <div class="border-border grid grid-cols-[6.5rem_1fr] items-center border-b py-4 last:border-b-0">
                                    <dt class="caption-style text-subtle">(label)</dt>
                                    <dd class="leading-none"><span data-field=(field)>(value)</span></dd>
                                </div>
                            }
                        </dl>
                    </div>
                    <p class="text-[16px] leading-[1.5] text-pretty">
                        "An LLM reads the transcript, logs the Call on the right Company and adds the caller as a Contact. Your Slack or Discord gets the next step."
                    </p>
                    <p class="text-primary-foreground/80 leading-[1.5]">
                        "In early access, with your own voice agent. "
                        <a href=(legal::CONTACT_HREF) class="text-primary-foreground rounded-sm underline underline-offset-4 outline-none hover:no-underline focus-visible:ring-2 focus-visible:ring-primary-foreground">"Ask for access"</a>
                    </p>
                </div>
            </div>
        </section>
    })
}

/// Behind the headline: the demo's open Deals, one per Company, drifting past in columns. Each
/// column holds its cards twice, so `.drift` (styles.css) loops without a seam.
#[component]
async fn hero_wall(cx: &Cx, deals: &[Deal], owners: &[Owner]) -> Result<impl View> {
    let open: Vec<&Deal> = deals.iter().filter(|d| d.phase.is_open()).collect();
    // Each Company's first Deal has the same name, so every next Company shows a later one.
    let mut shown: Vec<&Deal> = Vec::new();
    for d in &open {
        if shown.iter().all(|s| s.company.id != d.company.id) {
            let mut own = open.iter().filter(|o| o.company.id == d.company.id);
            shown.push(own.nth(shown.len() % 4).unwrap_or(d));
        }
    }
    let columns: Vec<Vec<Deal>> = (0..3)
        .map(|n| {
            let column = shown.iter().skip(n).step_by(3);
            column.clone().chain(column).copied().cloned().collect()
        })
        .collect();
    Ok(view! {
        <div data-wall="" inert=(true) aria-hidden="true" class="hero-wall absolute inset-x-0 top-0 -z-10 flex h-44 justify-end overflow-hidden select-none lg:h-[440px]">
            <div class="flex origin-top-right rotate-6 gap-4">
                for column in columns {
                    <div class="drift w-[220px] shrink-0 lg:w-[250px]">
                        for deal in column {
                            <div class="pb-4">
                                deal_card(owner: owner_of(owners, &deal.owner), href: "/welcome".to_owned(), deal: deal, movable: false)
                            </div>
                        }
                    </div>
                }
            </div>
        </div>
    })
}

/// The Deals Board over the quarter's Forecast. `assets/landing.ts` moves the marked Deals to Won
/// and the figures follow, by the app's own sums (`features::deals::forecast_of`).
#[component]
async fn board(cx: &Cx, all: &[Deal], owners: &[Owner]) -> Result<impl View> {
    // Next quarter: most of the demo's Procurement Deals close then, and none is Won yet.
    let quarter = Quarter::current().offset(1);
    let (_, total) = forecast_of(all, owners, quarter);
    // Deals that will move: open, closing this quarter, one per Company.
    let mut movers: Vec<&Deal> = Vec::new();
    for d in all
        .iter()
        .filter(|d| d.phase == Phase::Procurement && quarter.contains(d.close_day))
    {
        if movers.len() < 3 && movers.iter().all(|m| m.company.id != d.company.id) {
            movers.push(d);
        }
    }
    let columns: Vec<_> = Phase::ALL
        .into_iter()
        .filter(|p| *p != Phase::Lost)
        .map(|phase| {
            let items: Vec<&Deal> = all.iter().filter(|d| d.phase == phase).collect();
            let sum: u64 = items.iter().map(|d| d.value).sum();
            let mut shown = if phase == Phase::Procurement {
                movers.clone()
            } else {
                Vec::new()
            };
            // Won starts with one card, so the three that move fill it.
            let room = if phase == Phase::Won { 1 } else { 4 };
            for d in &items {
                if shown.len() < room && shown.iter().all(|s| s.company.id != d.company.id) {
                    shown.push(d);
                }
            }
            let cards: Vec<(Deal, bool)> = shown
                .into_iter()
                .map(|d| (d.clone(), movers.iter().any(|m| m.id == d.id)))
                .collect();
            (phase, items.len(), sum, cards)
        })
        .collect();
    let figures = [
        ("open", "Open", total.open),
        ("weighted", "Weighted by Win Probability", total.weighted),
        ("won", "Won", total.won),
    ];
    Ok(view! {
        <section aria-labelledby="deals" class=(format!("{WRAP} flex flex-col gap-10 py-20 sm:py-32 lg:gap-14"))>
            <div class="flex flex-col gap-6 lg:flex-row lg:items-end lg:justify-between lg:gap-16">
                <h2 id="deals" class=(format!("{H2} max-w-[17ch] lg:shrink-0"))>"Win a Deal and the Forecast knows"</h2>
                <p class=(LEAD)>"The Deals Board has a column per Phase. The Forecast adds up the same Deals by quarter and Owner, so there is no second spreadsheet to update."</p>
            </div>
            <div data-board="" inert=(true) aria-hidden="true" class="flex flex-col gap-8 select-none">
                <div class="grid gap-x-3 gap-y-6 sm:grid-cols-3">
                    for (key, label, value) in figures {
                        <div class="border-line-strong flex flex-col gap-3 border-t pt-4">
                            <span class="caption-style text-soft">(label) ", " (quarter.label())</span>
                            <span data-forecast=(key) class="font-display text-[36px] leading-none tracking-[-0.03em] tabular-nums lg:text-[48px]">"$" (format_money(value))</span>
                        </div>
                    }
                </div>
                <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
                    for (phase, count, sum, cards) in columns {
                        <div
                            data-column=(phase.label())
                            class=(format!("bg-sidebar border-border h-[496px] flex-col rounded-lg border {}", if matches!(phase, Phase::Procurement | Phase::Won) { "flex" } else { "hidden lg:flex" }))
                        >
                            <div class="caption-style flex items-center justify-between gap-2 px-3 py-3">
                                <span class="text-foreground font-medium">(phase.label()) " " <span data-count="" class="text-subtle tabular-nums">(count)</span></span>
                                <span data-sum="" class="text-subtle tabular-nums max-sm:hidden">"$" (format_money(sum))</span>
                            </div>
                            <ul class="flex flex-col gap-2 px-2 pb-2">
                                for (deal, moves) in cards {
                                    <li
                                        data-mover=(if moves { "1" } else { "0" })
                                        data-value=(deal.value)
                                        data-win=(deal.win_probability())
                                    >
                                        deal_card(owner: owner_of(owners, &deal.owner), href: "/welcome".to_owned(), deal: deal, movable: false)
                                    </li>
                                }
                            </ul>
                        </div>
                    }
                </div>
            </div>
        </section>
    })
}

/// The real Company Detail beside what surrounds it.
#[component]
async fn account(
    cx: &Cx,
    company: Option<Company>,
    details: Option<OwnerDetails>,
    owners: &[Owner],
) -> Result<impl View> {
    Ok(view! {
        <section aria-labelledby="account" class="border-border border-t">
            <div class=(format!("{WRAP} grid gap-12 py-20 sm:py-32 lg:grid-cols-2 lg:gap-20"))>
                <div class="flex flex-col justify-between gap-12">
                    <h2 id="account" class=(format!("{H2} max-w-[12ch]"))>"Open a Company, see the account"</h2>
                    <ul class="flex flex-col">
                        for (glyph, title, body) in AROUND {
                            <li class="border-border grid gap-3 border-t py-5 last:pb-0 sm:grid-cols-[11rem_1fr] sm:items-start">
                                <h3 class="h2-style flex items-center gap-2.5">
                                    icon(data: glyph, attrs: attributes! { aria-hidden="true" class="text-subtle size-4 shrink-0" })
                                    (title)
                                </h3>
                                <p class="text-soft -mt-[3px] leading-[1.5] text-pretty">(body)</p>
                            </li>
                        }
                    </ul>
                </div>
                if let Some(company) = &company {
                    <div inert=(true) aria-hidden="true" class="border-line-strong bg-background shadow-overlay h-[560px] overflow-hidden rounded-xl border select-none lg:h-[720px]">
                        detail_body(company: company, owner: owner_of(owners, &company.owner), details: details, profile: "/welcome".to_owned())
                    </div>
                }
            </div>
        </section>
    })
}

/// One Workspace per team, shown as its Owners by the Pipeline Value each carries.
#[component]
async fn team(cx: &Cx, companies: &[Company], owners: &[Owner]) -> Result<impl View> {
    let mut book: Vec<(Owner, u64)> = owners
        .iter()
        .map(|o| {
            let mine = profile_accounts(companies.to_vec(), Some(&o.name));
            (o.clone(), profile_totals(&mine).1)
        })
        .collect();
    book.sort_by_key(|(_, value)| std::cmp::Reverse(*value));
    book.truncate(7);
    let most = book.first().map_or(1, |b| b.1.max(1));
    Ok(view! {
        <section aria-labelledby="team" class="bg-card border-border border-t">
            <div class=(format!("{WRAP} grid gap-12 py-20 sm:py-32 lg:grid-cols-[7fr_5fr] lg:gap-20"))>
                <div data-book="" aria-hidden="true" class="flex flex-col justify-between gap-5 max-lg:order-2">
                    for (owner, value) in book {
                        <div class="flex flex-col gap-3">
                            <div class="flex items-center justify-between gap-4 leading-none">
                                <span class="flex items-center gap-2.5">owner_avatar(owner: &owner) (owner.name.as_str())</span>
                                <span class="text-soft tabular-nums">"$" (format_money(value))</span>
                            </div>
                            <span class="bg-ink/8 block h-3 overflow-hidden rounded-[2px]">
                                <span data-bar="" class="bg-trend block h-full origin-left rounded-[2px]" style=(format!("width:{}%", value * 100 / most))></span>
                            </span>
                        </div>
                    }
                </div>
                <div class="flex flex-col gap-8">
                    <h2 id="team" class=(H2)>"Each team gets its own Workspace"</h2>
                    <p class=(LEAD)>"Sign up and you are its Admin. Invite teammates by email, and see who carries which accounts. When someone leaves, their Companies and Deals pass to you."</p>
                    <p class=(LEAD)>"Work with two teams? Switch between them from the sidebar."</p>
                </div>
            </div>
        </section>
    })
}
