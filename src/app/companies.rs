//! The companies table, laid out like crmx's `components/companies/table`.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    view::{View, attributes, component, view},
};

use crate::{
    features::companies::{
        COMPANIES, Company, Tag, Tone, format_date, format_money, owner, split_tags,
    },
    icons,
};

// (label, alignment) for each column; the last is the row's action button.
const COLUMNS: [(&str, &str); 9] = [
    ("Companies", "justify-start"),
    ("Segment & Stage", "justify-start"),
    ("Account Owner", "justify-start"),
    ("Open Deals", "justify-end tabular-nums"),
    ("Pipeline Value", "justify-end tabular-nums"),
    ("Win Probability", "justify-end tabular-nums"),
    ("Activity Trend", "justify-center"),
    ("Last Interaction", "justify-start"),
    ("Action", "justify-center"),
];

/// crmx's activity-trend colouring: which of the 14 bars are bright.
const TREND_BRIGHT: [bool; 14] = [
    false, true, true, false, true, true, false, true, false, true, false, true, true, false,
];

#[component]
pub async fn companies_table(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="border-border flex min-h-0 flex-1 flex-col border-t">
            <div class="min-h-0 flex-1 overflow-auto">
                <div
                    role="table"
                    class="grid w-full min-w-max grid-cols-[repeat(9,max-content)] justify-between text-[14px] leading-none"
                >
                    <div role="row" class="border-border col-span-full grid grid-cols-subgrid border-b">
                        for (label, align) in COLUMNS {
                            <div
                                role="columnheader"
                                class=(format!("caption-style text-subtle flex h-[38px] items-center px-3 font-normal whitespace-nowrap {align}"))
                            >
                                (label)
                            </div>
                        }
                    </div>
                    for company in COMPANIES.iter() {
                        company_row(company: company)
                    }
                </div>
            </div>
        </div>
    })
}

#[component]
async fn company_row(cx: &Cx, company: &'static Company) -> Result<impl View> {
    let owner = owner(company.owner);
    let (shown, hidden) = split_tags(company.tags);
    let cell = |i: usize| {
        format!(
            "flex h-[42px] items-center px-3 whitespace-nowrap {}",
            COLUMNS[i].1
        )
    };
    Ok(view! {
        <div
            role="row"
            class="border-border hover:bg-card/60 col-span-full grid cursor-pointer grid-cols-subgrid border-b transition-colors duration-150 ease-power3-out"
        >
            <div role="cell" class=(cell(0))>(company.name)</div>
            <div role="cell" class=(cell(1))>
                <span class="flex items-center gap-[3px]">
                    for tag in shown.iter().copied() {
                        tag_chip(tag: tag)
                    }
                    if hidden > 0 {
                        <span class="inline-flex h-[22px] shrink-0 items-center justify-center rounded-full border border-(--tag-neutral-border) bg-(--tag-neutral-bg) px-1.5 text-[14px] leading-none whitespace-nowrap text-(--tag-neutral-text)">
                            "+" (hidden)
                        </span>
                    }
                </span>
            </div>
            <div role="cell" class=(cell(2))>
                <button
                    type="button"
                    aria-label=(format!("Open {} profile", owner.name))
                    class="text-foreground hover:bg-white/6 -mx-1.5 inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-full px-1.5 py-1 leading-none font-normal whitespace-nowrap transition-[background-color,color] duration-150 ease-power3-out outline-none select-none"
                >
                    <img
                        src=(owner.avatar)
                        alt=""
                        class="size-5 shrink-0 rounded-full bg-[#f2f2f2] outline-1 -outline-offset-1 outline-white/10"
                    >
                    (owner.name)
                </button>
            </div>
            <div role="cell" class=(cell(3))>(company.open_deals)</div>
            <div role="cell" class=(cell(4))>
                <span class="flex items-center gap-1">
                    <span class="text-muted-foreground">"$"</span>
                    (format_money(company.pipeline_value))
                </span>
            </div>
            <div role="cell" class=(cell(5))>
                <span class="flex items-center gap-2">
                    segment_bar(percent: company.win_probability)
                    <span class="w-[4ch] text-right">(company.win_probability) "%"</span>
                </span>
            </div>
            <div role="cell" class=(cell(6))>
                <span aria-hidden="true" class="flex h-[14px] items-end gap-px">
                    for (i, value) in company.trend.iter().enumerate() {
                        <span
                            class=(if TREND_BRIGHT[i] { "bg-trend w-1 shrink-0 rounded-[1px]" } else { "bg-trend-muted w-1 shrink-0 rounded-[1px]" })
                            style=(format!("height:{}px", (*value).clamp(1, 14)))
                        ></span>
                    }
                </span>
            </div>
            <div role="cell" class=(cell(7))>
                <span class="flex items-center gap-1">
                    icon(data: icons::CALENDAR, attrs: attributes! { class="text-foreground size-3.5 shrink-0" })
                    <span class="tabular-nums">(format_date(company.last_interaction.date))</span>
                    <span aria-hidden="true" class="mx-[3px] h-2 w-px bg-white/15"></span>
                    (company.last_interaction.label)
                </span>
            </div>
            <div role="cell" class=(cell(8))>
                <button
                    type="button"
                    aria-label=(format!("Open {} details", company.name))
                    class="text-foreground hover:bg-white/6 inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full p-0 transition-[background-color,color] duration-150 ease-power3-out outline-none select-none"
                >
                    icon(data: icons::DOTS_HORIZONTAL, attrs: attributes! { class="size-3" })
                </button>
            </div>
        </div>
    })
}

#[component]
async fn tag_chip(cx: &Cx, tag: Tag) -> Result<impl View> {
    // Whole class strings, so Tailwind's scan of this file finds every tone.
    let tone = match tag.tone() {
        Tone::Blue => "border-(--tag-blue-border) bg-(--tag-blue-bg) text-(--tag-blue-text)",
        Tone::Purple => {
            "border-(--tag-purple-border) bg-(--tag-purple-bg) text-(--tag-purple-text)"
        }
        Tone::Green => "border-(--tag-green-border) bg-(--tag-green-bg) text-(--tag-green-text)",
        Tone::Moss => "border-(--tag-moss-border) bg-(--tag-moss-bg) text-(--tag-moss-text)",
        Tone::Red => "border-(--tag-red-border) bg-(--tag-red-bg) text-(--tag-red-text)",
        Tone::Orange => {
            "border-(--tag-orange-border) bg-(--tag-orange-bg) text-(--tag-orange-text)"
        }
        Tone::Amber => "border-(--tag-amber-border) bg-(--tag-amber-bg) text-(--tag-amber-text)",
        Tone::Teal => "border-(--tag-teal-border) bg-(--tag-teal-bg) text-(--tag-teal-text)",
        Tone::Yellow => {
            "border-(--tag-yellow-border) bg-(--tag-yellow-bg) text-(--tag-yellow-text)"
        }
    };
    Ok(view! {
        <span class=(format!("inline-flex h-[22px] shrink-0 items-center justify-center rounded-full border px-2 text-[14px] leading-none whitespace-nowrap {tone}"))>
            (tag.label())
        </span>
    })
}

/// crmx's `SegmentBar`: 17 cells, the filled ones coloured red, amber, then green by thirds.
#[component]
async fn segment_bar(cx: &Cx, percent: u8) -> Result<impl View> {
    const CELLS: usize = 17;
    let filled = (f64::from(percent) / 100.0 * CELLS as f64).round() as usize;
    let (red, amber) = (filled / 3, filled.div_ceil(3));
    Ok(view! {
        <span
            role="meter"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=(percent)
            class="flex h-[14px] w-[74px] items-center gap-[2px] overflow-hidden rounded-[2px] bg-white/8 px-[2px]"
        >
            for i in 0..CELLS {
                <span class=(
                    if i >= filled { "bg-track h-[10px] min-w-px flex-1 rounded-[1px]" }
                    else if i < red { "bg-danger h-[10px] min-w-px flex-1 rounded-[1px]" }
                    else if i < red + amber { "bg-warning h-[10px] min-w-px flex-1 rounded-[1px]" }
                    else { "bg-success h-[10px] min-w-px flex-1 rounded-[1px]" }
                )></span>
            }
        </span>
    })
}
