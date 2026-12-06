//! The companies table.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    runtime::{Signal, link_attrs, prefetch_mode, signal},
    view::{View, attributes, component, view},
};

use crate::{
    app::button,
    features::{
        activities::last_interaction,
        companies::{
            Company, Filters, Logo, Owner, Tag, Tone, format_date, format_money, owner_of,
            split_tags,
        },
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

/// Activity Trend colouring: which of the 14 bars are bright.
const TREND_BRIGHT: [bool; 14] = [
    false, true, true, false, true, true, false, true, false, true, false, true, true, false,
];

/// Pipeline Value, average Win Probability and Open Deals of `rows`, for the table footer.
fn totals(rows: &[Company]) -> [(String, &'static str); 3] {
    let pipeline: u64 = rows.iter().map(|c| c.pipeline_value).sum();
    let deals: u64 = rows.iter().map(|c| u64::from(c.open_deals)).sum();
    let win = rows
        .iter()
        .map(|c| u64::from(c.win_probability))
        .sum::<u64>()
        / (rows.len().max(1) as u64);
    [
        (format!("$ {}", format_money(pipeline)), "Pipeline Value"),
        (format!("{win}%"), "avg Win Probability"),
        (deals.to_string(), "Open Deals"),
    ]
}

const ACTION: &str = "text-foreground hover:bg-ink/6 inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-full p-0 transition-[background-color,color] duration-150 ease-power3-out outline-none select-none after:absolute after:inset-0 focus-visible:ring-2 focus-visible:ring-ring";

const CHECKBOX: &str = "group peer inline-flex size-4 shrink-0 cursor-pointer items-center justify-center rounded-[4px] text-(--checkbox) outline-none select-none transition-[color] duration-150 ease-power3-out hover:text-line-strong focus-visible:ring-2 focus-visible:ring-ring";

#[component]
pub async fn companies_table(
    cx: &Cx,
    rows: Vec<Company>,
    filters: Filters,
    /// The Company whose detail sheet is open.
    open: Option<String>,
    /// The Workspace's Owners, for the Owner column.
    owners: Vec<Owner>,
    /// The Workspace has no Companies yet: offer to add the first.
    first: bool,
) -> Result<impl View> {
    // Selected rows as a bitmask: row i is bit i. Only read in the browser.
    // shortcut: holds at most 64 rows; switch to a list of ids when the table pages (M8).
    let selected = signal(cx, || 0u64);
    let all = 1u64
        .checked_shl(rows.len() as u32)
        .map_or(u64::MAX, |b| b - 1);
    Ok(view! {
        <div class="border-border flex min-h-0 flex-1 flex-col border-t">
            <div class="min-h-0 flex-1 overflow-auto">
                <div
                    role="table"
                    class="grid w-full min-w-max grid-cols-[repeat(9,max-content)] justify-between text-[14px] leading-none"
                >
                    <div role="row" class="border-border col-span-full grid grid-cols-subgrid border-b">
                        for (i, (label, align)) in COLUMNS.into_iter().enumerate() {
                            <div
                                role="columnheader"
                                class=(format!("caption-style text-subtle flex h-[38px] items-center px-3 font-normal whitespace-nowrap {align}"))
                            >
                                if i == 0 {
                                    <span class="flex items-center gap-5">
                                        <button
                                            type="button"
                                            role="checkbox"
                                            aria-label="Select all companies"
                                            :aria-checked=$(if selected.get() == 0u64 { "false" } else if selected.get() == all { "true" } else { "mixed" })
                                            @click=$(|_e| selected.set(if selected.get() == all { 0u64 } else { all }))
                                            class=(CHECKBOX)
                                        >
                                            checkbox_icons()
                                        </button>
                                        (label)
                                    </span>
                                } else {
                                    (label)
                                }
                            </div>
                        }
                    </div>
                    for (i, company) in rows.iter().enumerate() {
                        company_row(
                            company: company,
                            owner: owner_of(&owners, &company.owner),
                            selected: &selected,
                            bit: 1u64 << i,
                            href: filters.href_with_company(&company.id),
                            profile: filters.href_with_profile(&company.owner),
                            active: open.as_ref() == Some(&company.id),
                        )
                    }
                    if first {
                        <div role="row" class="col-span-full grid grid-cols-subgrid">
                            // Held to the screen's width below lg (no sidebar), so the wide columns don't scroll it away.
                            <div role="cell" class="sticky left-0 col-span-full flex w-screen max-w-full flex-col lg:w-auto items-center justify-center gap-3 px-3 py-16 text-center">
                                <span class="lead-style">"No companies yet"</span>
                                <span class="caption-style text-soft">"Add the first Company you sell to, and it shows up here."</span>
                                <button type="button" commandfor="new-company" command="show-modal" class=(button::primary_sm())>
                                    icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="size-3" })
                                    "Add Company"
                                </button>
                            </div>
                        </div>
                    } else if rows.is_empty() {
                        <div role="row" class="col-span-full grid grid-cols-subgrid">
                            <div role="cell" class="caption-style text-muted-foreground col-span-full flex h-[120px] items-center justify-center">
                                "No companies match the current filters."
                            </div>
                        </div>
                    }
                </div>
            </div>
            <div class="caption-style border-border bg-background grid shrink-0 grid-cols-2 gap-px border-b p-px sm:grid-cols-4">
                <div class="outline-border flex items-center gap-2 p-3 outline-1">
                    <span class="text-foreground">(rows.len())</span>
                    <span class="text-muted-foreground">"Companies in view"</span>
                </div>
                // Totals of the rows in view, under the same filters.
                for (value, label) in totals(&rows) {
                    <div class="outline-border flex items-center gap-2 p-3 outline-1">
                        <span class="text-foreground">(value)</span>
                        <span class="text-muted-foreground">(label)</span>
                    </div>
                }
            </div>
        </div>
    })
}

#[component]
async fn company_row(
    cx: &Cx,
    company: &Company,
    owner: Owner,
    selected: &Signal<u64>,
    bit: u64,
    href: String,
    /// The Owner's profile.
    profile: String,
    active: bool,
) -> Result<impl View> {
    let last = last_interaction(company);
    let open = link_attrs(cx, href, prefetch_mode(cx));
    let (shown, hidden) = split_tags(&company.tags);
    let cell = |i: usize| {
        format!(
            "flex h-[42px] items-center px-3 whitespace-nowrap {}",
            COLUMNS[i].1
        )
    };
    Ok(view! {
        <div
            role="row"
            :data-active=$(if active { true } else { selected.get() / bit % 2u64 == 1u64 })
            class="border-border hover:bg-card/60 relative data-active:border-card data-active:bg-card col-span-full grid cursor-pointer grid-cols-subgrid border-b transition-colors duration-150 ease-power3-out"
        >
            <div role="cell" class=(cell(0))>
                <span class="flex items-center gap-5">
                    <button
                        type="button"
                        role="checkbox"
                        aria-label=(format!("Select {}", company.name))
                        :aria-checked=$(if selected.get() / bit % 2u64 == 1u64 { "true" } else { "false" })
                        @click=$(|_e| if selected.get() / bit % 2u64 == 1u64 { selected.set(selected.get() - bit) } else { selected.set(selected.get() + bit) })
                        class=(format!("{CHECKBOX} relative z-10"))
                    >
                        checkbox_icons()
                    </button>
                    <input type="hidden" form="export" name="id" value=(company.id.as_str()) :disabled=$(selected.get() / bit % 2u64 == 0u64) />
                    (company.name.as_str())
                </span>
            </div>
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
                <a
                    (link_attrs(cx, profile, prefetch_mode(cx)))
                    aria-label=(format!("Open {} profile", owner.name))
                    class="text-foreground hover:bg-ink/6 relative z-10 -mx-1.5 inline-flex cursor-pointer items-center justify-center gap-1.5 rounded-full px-1.5 py-1 leading-none font-normal whitespace-nowrap transition-[background-color,color] duration-150 ease-power3-out outline-none select-none"
                >
                    owner_avatar(owner: &owner)
                    (owner.name.as_str())
                </a>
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
                    segment_bar(percent: company.win_probability, width: "w-[74px]")
                    <span class="w-[4ch] text-right">(company.win_probability) "%"</span>
                </span>
            </div>
            <div role="cell" class=(cell(6))>
                sparkline(values: company.trend, class: "h-[14px]")
            </div>
            <div role="cell" class=(cell(7))>
                <span class="flex items-center gap-1">
                    icon(data: icons::CALENDAR, attrs: attributes! { class="text-foreground size-3.5 shrink-0" })
                    <span class="tabular-nums">(format_date(&last.0))</span>
                    <span aria-hidden="true" class="mx-[3px] h-2 w-px bg-ink/15"></span>
                    (last.1)
                </span>
            </div>
            <div role="cell" class=(cell(8))>
                // Stretched over the row, so clicking anywhere but the checkbox or Owner opens it.
                <a
                    (open)
                    aria-label=(format!("Open {} details", company.name))
                    class=(format!("{ACTION} {}", if active { "bg-ink/6" } else { "" }))
                >
                    icon(data: icons::DOTS_HORIZONTAL, attrs: attributes! { class="size-3" })
                </a>
            </div>
        </div>
    })
}

/// Checkbox faces, switched by the parent button's `aria-checked`.
#[component]
async fn checkbox_icons(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        icon(data: icons::SQUARE, attrs: attributes! { aria-hidden="true" class="size-4 group-aria-checked:hidden group-aria-[checked=mixed]:hidden" })
        icon(data: icons::CHECK_SQUARE, attrs: attributes! { aria-hidden="true" class="hidden size-4 group-aria-checked:block" })
        icon(data: icons::MINUS_SQUARE, attrs: attributes! { aria-hidden="true" class="hidden size-4 group-aria-[checked=mixed]:block" })
    })
}

/// A Tag label; `small` is the compact size.
#[component]
pub async fn tag_chip(cx: &Cx, tag: Tag, #[default] small: bool) -> Result<impl View> {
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
        <span class=(format!("inline-flex h-[22px] shrink-0 items-center justify-center rounded-full border {} text-[14px] leading-none whitespace-nowrap {tone}", if small { "px-1.5" } else { "px-2" }))>
            (tag.label())
        </span>
    })
}

/// The segment bar: 17 cells, the filled ones coloured red, amber, then green by thirds.
#[component]
pub(super) async fn segment_bar(cx: &Cx, percent: u8, width: &'static str) -> Result<impl View> {
    const CELLS: usize = 17;
    let filled = (f64::from(percent) / 100.0 * CELLS as f64).round() as usize;
    let (red, amber) = (filled / 3, filled.div_ceil(3));
    Ok(view! {
        <span
            role="meter"
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=(percent)
            class=(format!("{width} flex h-[14px] items-center gap-[2px] overflow-hidden rounded-[2px] bg-ink/8 px-[2px]"))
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

/// An Owner's avatar, or their initial when they have none.
#[component]
pub async fn owner_avatar(cx: &Cx, owner: &Owner) -> Result<impl View> {
    Ok(view! {
        if let Some(avatar) = owner.avatar {
            <img src=(avatar) alt="" class="size-5 shrink-0 rounded-full bg-(--avatar-bg) outline-1 -outline-offset-1 outline-ink/10">
        } else {
            <span aria-hidden="true" class="text-soft flex size-5 shrink-0 items-center justify-center rounded-full bg-(--avatar-bg) text-[11px] font-medium outline-1 -outline-offset-1 outline-ink/10">(owner.initial())</span>
        }
    })
}

/// A Company's logo: its file, its upload, or its initial.
#[component]
pub async fn company_logo(
    cx: &Cx,
    company: &Company,
    alt: String,
    /// The image's size classes.
    class: &'static str,
) -> Result<impl View> {
    Ok(view! {
        if let Logo::Asset(file) = company.logo {
            <img src=(file) alt=(alt) class=(format!("{class} object-contain"))>
        } else if let Logo::Mono(file) = company.logo {
            <img src=(file) alt=(alt) class=(format!("{class} logo-mono object-contain"))>
        } else if company.logo == Logo::Uploaded {
            <img src=(format!("/logos/{}", company.id)) alt=(alt) class=(format!("{class} object-contain"))>
        } else {
            <span class="caption-style text-soft">(company.name.chars().next().unwrap_or_default().to_uppercase().to_string())</span>
        }
    })
}

/// A sparkline: one bar per value, 1 to 14px tall. `class` sets the box height.
#[component]
pub async fn sparkline(cx: &Cx, values: [u8; 14], class: &'static str) -> Result<impl View> {
    Ok(view! {
        <span aria-hidden="true" class=(format!("flex items-end gap-px {class}"))>
            for (i, value) in values.iter().enumerate() {
                <span
                    class=(if TREND_BRIGHT[i] { "bg-trend w-1 shrink-0 rounded-[1px]" } else { "bg-trend-muted w-1 shrink-0 rounded-[1px]" })
                    style=(format!("height:{}px", (*value).clamp(1, 14)))
                ></span>
            }
        </span>
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::companies::builtin_company;

    #[test]
    fn footer_totals_add_up_the_rows_in_view() {
        let rows = ["apple", "snowflake"].map(|id| builtin_company(id).unwrap().clone());
        let [pipeline, win, deals] = totals(&rows);
        assert_eq!(pipeline.0, format!("$ {}", format_money(530_111 + 520_000)));
        assert_eq!(win.0, "53%"); // (82 + 24) / 2, rounded down
        assert_eq!(deals.0, "12");
        assert_eq!(totals(&[])[1].0, "0%");
    }
}
