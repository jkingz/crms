//! The Company Detail sheet, laid out like crmx's `components/companies/detail`. It is always
//! in the page so the runtime's morph flips `data-open` and the slide plays both ways.

use topcoat::{
    Result,
    context::Cx,
    icon::{IconData, icon},
    runtime::{link_attrs, prefetch_mode},
    view::{Child, View, attributes, component, view},
};

use crate::{
    app::{
        button,
        companies::{sparkline, tag_chip},
    },
    features::companies::{
        Company, SCORE_CARDS, ScoreCard, company_activity, owner, owner_contact, pipeline_health,
    },
    icons,
};

/// Shared by the panel and backdrop: hidden and inert when closed, sliding or fading on
/// crmx's 350ms in / 250ms out curves.
const MOTION: &str = "invisible transition-[translate,opacity,visibility] duration-250 ease-power3-in data-open:visible data-open:duration-350 data-open:ease-power3-out";

// shortcut: closing renders no Company, so the panel empties as it slides out; keep the last
// Company in a signal if that shows.
// shortcut: focus isn't moved into the sheet on open or back to the row on close (crmx does
// both); add a small focus script with the Owner profile sheet (#8).
#[component]
pub async fn company_detail(
    cx: &Cx,
    company: Option<&'static Company>,
    /// The page URL without `company=`.
    close: String,
) -> Result<impl View> {
    let open = company.is_some();
    Ok(view! {
        <a
            (link_attrs(cx, close.clone(), prefetch_mode(cx)))
            aria-hidden="true"
            tabindex="-1"
            data-open=(open)
            class=(format!("{MOTION} fixed inset-0 z-50 bg-black/60 opacity-0 backdrop-blur-[6px] data-open:opacity-100 starting:data-open:opacity-0"))
        ></a>
        <div
            role="dialog"
            aria-modal="true"
            aria-labelledby="company-detail-title"
            data-open=(open)
            inert=(!open)
            class=(format!("{MOTION} bg-background text-foreground border-line-strong fixed inset-y-0 right-0 z-50 flex h-dvh w-full translate-x-full flex-col border-l outline-none sm:w-[560px] data-open:translate-x-0 starting:data-open:translate-x-full"))
        >
            <div class="border-line-strong flex h-14 shrink-0 items-center justify-between gap-2 border-b px-6">
                <div class="flex items-center gap-2">
                    icon(data: icons::BUILDING, attrs: attributes! { aria-hidden="true" class="text-icon size-3.5" })
                    <h2 id="company-detail-title" class="lead-style">"Companies Detail"</h2>
                </div>
                // Esc clicks this (see the layout's `onkeydown`).
                <a
                    id="company-detail-close"
                    (link_attrs(cx, close.clone(), prefetch_mode(cx)))
                    aria-label="Close details"
                    class=(format!("{} -mr-1", button::ghost_icon_sm()))
                >
                    icon(data: icons::X, attrs: attributes! { aria-hidden="true" class="text-foreground size-4" })
                </a>
            </div>
            if let Some(company) = company {
                <div class="min-h-0 flex-1 overflow-y-auto">
                    detail_body(company: company)
                </div>
            } else {
                <div class="flex-1"></div>
            }
            <div class="border-line-strong flex h-[62px] shrink-0 items-center justify-between gap-2 border-t px-6">
                <a href="#" class=(format!("{} lead-style", button::link()))>"Need help? Ask us."</a>
                <div class="flex items-center gap-2">
                    <a (link_attrs(cx, close.clone(), prefetch_mode(cx))) class=(button::subtle_sm())>"Cancel"</a>
                    // crmx's Save Update only closes the sheet too.
                    <a (link_attrs(cx, close, prefetch_mode(cx))) class=(button::primary_sm())>"Save Update"</a>
                </div>
            </div>
        </div>
    })
}

#[component]
async fn detail_body(cx: &Cx, company: &'static Company) -> Result<impl View> {
    let owner = owner(company.owner);
    let (email, phone) = owner_contact(owner.name);
    let health = pipeline_health(company);
    let activity = company_activity(company);
    let stages = [
        ("Discovery", health[0], "bg-danger"),
        ("Evaluation", health[1], "bg-warning"),
        ("Procurement", health[2], "bg-success"),
    ];
    let stats: [(IconData, &str, u32); 4] = [
        (icons::CURSOR_CLICK, "Total touches", activity.touches),
        (icons::MAIL_03, "Emails", activity.emails),
        (icons::CALENDAR_SOLID, "Meetings", activity.meetings),
        (icons::PHONE_CALL, "Calls & notes", activity.calls),
    ];
    Ok(view! {
        <div class="flex items-start gap-3 p-5 shadow-[inset_0_-1px_0_var(--line-strong)]">
            <span class="bg-muted flex size-[50px] shrink-0 items-center justify-center rounded-[12.5px] shadow-[0px_6.25px_6.25px_0px_rgba(15,15,15,0.24),0px_0px_0px_1.563px_var(--border)]">
                <img src=(company.logo) alt=(format!("{} logo", company.name)) class="size-8 object-contain">
            </span>
            <div class="flex min-w-0 flex-col gap-3">
                <h2 class="truncate">(company.name)</h2>
                <div class="flex flex-wrap items-center gap-[3px]">
                    for tag in company.tags.iter().copied() {
                        tag_chip(tag: tag, small: true)
                    }
                </div>
            </div>
        </div>

        section(
            title: "Account summary",
            window: false,
            <div class="lead-style flex flex-wrap items-center gap-x-4 gap-y-3">
                // The Owner profile sheet (#8) wires this up.
                <button
                    type="button"
                    aria-label=(format!("Open {} profile", owner.name))
                    class=(format!("{} lead-style text-foreground hover:bg-white/6 -mx-1.5 gap-1.5 px-1.5 py-1 font-medium", button::BASE))
                >
                    <img src=(owner.avatar) alt="" class="size-5 shrink-0 rounded-full bg-(--avatar-bg) outline-1 -outline-offset-1 outline-white/10">
                    (owner.name)
                </button>
                <span class="flex items-center gap-1">
                    icon(data: icons::MAIL_04, attrs: attributes! { aria-hidden="true" class="text-soft size-3" })
                    (email)
                </span>
                <span class="flex items-center gap-1">
                    icon(data: icons::PHONE, attrs: attributes! { aria-hidden="true" class="text-soft size-3" })
                    (phone)
                </span>
            </div>
        )

        section(
            title: "Pipeline health",
            window: false,
            <div class="flex flex-col gap-3">
                <div class="flex flex-col gap-1.5">
                    <span class="block text-[28px] leading-none font-semibold">(company.win_probability) "%"</span>
                    <span class="caption-style text-soft block">"Win probability across all open deals"</span>
                </div>
                <div class="flex flex-col gap-3">
                    for (label, value, tone) in stages {
                        <div class="flex flex-col gap-2">
                            <div class="caption-style flex items-center justify-between">
                                <span>(label)</span>
                                <span>(value) "%"</span>
                            </div>
                            health_bar(percent: value, tone: tone)
                        </div>
                    }
                </div>
            </div>
        )

        section(
            title: "Activity trend",
            window: true,
            <div class="flex flex-col gap-3">
                <div class="flex flex-col gap-1">
                    <div class="flex items-baseline gap-[3px]">
                        <span class="block text-[24px] leading-none">(activity.total)</span>
                        sparkline(values: company.trend, class: "h-[22px]")
                    </div>
                    <span class="caption-style text-soft block">"Spikes around QBR prep and renewal review"</span>
                </div>
                <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
                    for (glyph, label, value) in stats {
                        <div class="border-line-strong flex flex-col gap-3 rounded-lg border p-[11px]">
                            <span class="caption-style text-soft flex items-center gap-1">
                                icon(data: glyph, attrs: attributes! { aria-hidden="true" class="size-3 shrink-0" })
                                (label)
                            </span>
                            <span class="lead-style block">(value)</span>
                        </div>
                    }
                </div>
            </div>
        )

        <section class="flex flex-col gap-3 p-5">
            section_heading(title: "Score card", window: true)
            <div class="flex flex-col gap-2">
                for card in SCORE_CARDS.iter() {
                    score_card(card: card)
                }
            </div>
        </section>
    })
}

/// crmx's `DetailSection`: a padded block with a ruled bottom edge.
#[component]
async fn section(
    cx: &Cx,
    title: &'static str,
    window: bool,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <section class="flex flex-col gap-4 p-5 shadow-[inset_0_-1px_0_var(--line-strong)]">
            section_heading(title: title, window: window)
            (child)
        </section>
    })
}

// shortcut: the "Last 30 Days" window is a label, not a menu; crmx's menu changes nothing
// shown either. Make it a menu when activity data has dates.
#[component]
async fn section_heading(cx: &Cx, title: &'static str, window: bool) -> Result<impl View> {
    Ok(view! {
        if window {
            <div class="flex h-[30px] items-center justify-between gap-2">
                <h4 class="eyebrow-style font-normal">(title)</h4>
                <span class=(format!("{} h-[30px] cursor-default gap-1 px-[9px] text-[12px]", button::secondary()))>
                    "Last 30 Days"
                    icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="size-3 text-(--chevron)" })
                </span>
            </div>
        } else {
            <h4 class="eyebrow-style font-normal">(title)</h4>
        }
    })
}

/// crmx's `SegmentBar` at 63 cells in one tone, as Pipeline Health draws it.
#[component]
async fn health_bar(cx: &Cx, percent: u8, tone: &'static str) -> Result<impl View> {
    const CELLS: usize = 63;
    let filled = (f64::from(percent) / 100.0 * CELLS as f64).round() as usize;
    Ok(view! {
        <span
            role="meter"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=(percent)
            class="flex h-3 w-full items-center gap-[2px] overflow-hidden rounded-[2px] border border-white/4 bg-white/8 px-px"
        >
            for i in 0..CELLS {
                <span class=(format!("h-2 min-w-px flex-1 rounded-[1px] {}", if i < filled { tone } else { "bg-white/8" }))></span>
            }
        </span>
    })
}

#[component]
async fn score_card(cx: &Cx, card: &'static ScoreCard) -> Result<impl View> {
    Ok(view! {
        <article class="bg-card hover:bg-(--card-hover) flex flex-col gap-4 rounded-lg p-4 shadow-[0px_4px_4px_0px_rgba(42,42,42,0.32),0px_0px_0px_1px_var(--edge),inset_0px_1px_0px_0px_rgba(255,255,255,0.08),inset_0px_0px_0px_1px_rgba(255,255,255,0.08)] transition-colors duration-150 ease-power3-out">
            <div class="flex flex-col gap-2">
                <h3>(card.title)</h3>
                <p class="text-soft">(card.description)</p>
            </div>
            <div class="caption-style flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                    <span class="flex items-center gap-1">
                        <img src=(card.reviewer_avatar) alt="" class="size-3 shrink-0 rounded-full bg-(--avatar-bg) outline-1 -outline-offset-1 outline-white/10">
                        (card.reviewer)
                    </span>
                    <span class="text-soft flex items-center gap-1">
                        icon(data: icons::CLOCK, attrs: attributes! { aria-hidden="true" class="size-3" })
                        (card.updated)
                    </span>
                </div>
                <div class="flex items-center gap-1">
                    (card.verdict)
                    <span
                        role="img"
                        aria-label=(format!("{} out of 5 stars", card.stars))
                        class="text-line-strong flex items-center gap-px rounded-full border border-white/4 bg-white/6 px-[3px] py-[2px]"
                    >
                        for i in 0..5 {
                            if i < card.stars {
                                icon(data: icons::STAR_FILLED, attrs: attributes! { aria-hidden="true" class="text-success size-2.5" })
                            } else {
                                icon(data: icons::STAR_EMPTY, attrs: attributes! { aria-hidden="true" class="size-2.5" })
                            }
                        }
                    </span>
                </div>
            </div>
        </article>
    })
}
