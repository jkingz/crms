//! The New Company dialog. A native
//! modal `<dialog>` opened by the toolbar button; the form posts to `/companies`.

use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    icon::icon,
    view::{Child, View, attributes, component, view},
};

use crate::{
    app::button,
    features::companies::{Filters, INTERACTION_TYPES, LOGO_TYPES, Owner, TODAY, Tag},
    icons,
};

pub const INPUT: &str = "flex h-9 w-full min-w-0 rounded-lg border border-line-strong bg-secondary px-3 text-[14px] leading-none text-foreground outline-none transition-[border-color] duration-150 ease-power3-out placeholder:text-subtle focus-visible:border-ring";

/// The select-trigger look on a native `<select>`.
// shortcut: the open list is the browser's own, not a styled popover with Owner avatars; switch
// to `appearance: base-select` once Safari and Firefox support it.
pub const SELECT: &str = "flex h-9 w-full min-w-0 cursor-pointer appearance-none items-center rounded-lg border border-line-strong bg-secondary pr-8 pl-3 text-[14px] leading-none text-foreground outline-none transition-[border-color] duration-150 ease-power3-out focus-visible:border-ring";

/// A slider on a native range input; the script sets `--win` as it moves.
const RANGE: &str = "h-5 w-full cursor-pointer appearance-none bg-transparent outline-none [&::-webkit-slider-runnable-track]:h-1.5 [&::-webkit-slider-runnable-track]:rounded-full [&::-webkit-slider-runnable-track]:bg-[linear-gradient(to_right,var(--soft)_var(--win),var(--track)_var(--win))] [&::-webkit-slider-thumb]:-mt-[5px] [&::-webkit-slider-thumb]:size-4 [&::-webkit-slider-thumb]:cursor-grab [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-foreground [&::-webkit-slider-thumb]:shadow-[0px_2px_6px_0px_rgba(0,0,0,0.5),0px_0px_0px_1px_var(--raised-edge)] focus-visible:[&::-webkit-slider-thumb]:shadow-[0px_2px_6px_0px_rgba(0,0,0,0.5),0px_0px_0px_4px_rgba(255,255,255,0.12)] [&::-moz-range-track]:h-1.5 [&::-moz-range-track]:rounded-full [&::-moz-range-track]:bg-[linear-gradient(to_right,var(--soft)_var(--win),var(--track)_var(--win))] [&::-moz-range-thumb]:size-4 [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-0 [&::-moz-range-thumb]:bg-foreground";

const WIN_CELLS: usize = 40;
const WIN_DEFAULT: usize = 50;

#[component]
pub async fn new_company(
    cx: &Cx,
    filters: Filters,
    /// The Workspace's Owners, the Account owner choices.
    owners: Vec<Owner>,
    /// The Workspace holds `MAX_COMPANIES` already.
    full: bool,
) -> Result<impl View> {
    let query = filters.href();
    let action = format!("/companies{}", query.trim_start_matches('/'));
    let segments: Vec<String> = Tag::ALL
        .into_iter()
        .filter(|t| matches!(t, Tag::Segment(_)))
        .map(|t| t.label().to_owned())
        .collect();
    let stages: Vec<String> = Tag::ALL
        .into_iter()
        .filter(|t| matches!(t, Tag::Stage(_)))
        .map(|t| t.label().to_owned())
        .collect();
    let filled = WIN_DEFAULT * WIN_CELLS / 100;
    let (red, amber) = (filled / 3, filled.div_ceil(3));
    let cell = move |i: usize| {
        if i >= filled {
            "off"
        } else if i < red {
            "red"
        } else if i < red + amber {
            "amber"
        } else {
            "green"
        }
    };
    Ok(view! {
        <script src=(asset!("../../assets/new-company.js"))></script>
        <dialog
            id="new-company"
            aria-labelledby="new-company-title"
            aria-describedby="new-company-description"
            closedby="any"
            onclose="crmsNewCompanyReset(this)"
            class="border-line-strong bg-popover text-popover-foreground shadow-overlay m-auto max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] max-w-[560px] scale-95 overflow-y-auto rounded-xl border p-0 opacity-0 outline-none transition-[opacity,scale,display,overlay] transition-discrete duration-200 ease-power3-in backdrop:bg-black/60 backdrop:opacity-0 backdrop:backdrop-blur-[6px] backdrop:transition-[opacity,display,overlay] backdrop:transition-discrete backdrop:duration-200 open:scale-100 open:opacity-100 open:duration-250 open:ease-power3-out open:backdrop:opacity-100 starting:open:scale-95 starting:open:opacity-0 starting:open:backdrop:opacity-0"
        >
            <form
                method="post"
                action=(action)
                enctype="multipart/form-data"
                novalidate="novalidate"
                onsubmit="crmsNewCompanySubmit(event, this)"
                class="relative flex flex-col"
            >
                <div class="border-line-strong flex flex-col gap-2 border-b px-6 py-5">
                    <h2 id="new-company-title" class="h2-style">"New Company"</h2>
                    <p id="new-company-description" class="caption-style text-soft">"Add a company to the pipeline. It appears in the list right away."</p>
                </div>
                <button
                    type="button"
                    commandfor="new-company"
                    command="close"
                    aria-label="Close"
                    class=(format!("{} absolute top-4 right-4", button::ghost_icon_sm()))
                >
                    icon(data: icons::X, attrs: attributes! { aria-hidden="true" class="size-4" })
                </button>

                section(
                    title: "Company",
                    <div
                        data-logo="true"
                        ondragover="event.preventDefault(); this.dataset.dragging = ''"
                        ondragleave="delete this.dataset.dragging"
                        ondrop="crmsLogoDrop(event, this)"
                        class="group/logo data-dragging:border-line-strong flex items-center gap-4 rounded-xl border border-dashed border-transparent transition-[border-color,background-color] duration-150 ease-power3-out data-dragging:bg-ink/3"
                    >
                        <span class="bg-muted flex size-14 shrink-0 items-center justify-center overflow-hidden rounded-[14px] shadow-[0px_6px_6px_0px_rgba(15,15,15,0.24),0px_0px_0px_1.5px_var(--border)]">
                            <img alt="Company logo preview" class="hidden size-9 object-contain group-data-has-logo/logo:block">
                            <span data-initial="true" class="h2-style text-soft peer empty:hidden group-data-has-logo/logo:hidden"></span>
                            icon(data: icons::BUILDING, attrs: attributes! { aria-hidden="true" class="text-subtle size-5 peer-[:not(:empty)]:hidden group-data-has-logo/logo:hidden" })
                        </span>
                        <div class="flex min-w-0 flex-col gap-2">
                            <div class="flex flex-wrap items-center gap-2">
                                <label for="company-logo" aria-describedby="company-logo-hint" class=(format!("{} has-[+input:focus-visible]:ring-2", button::secondary_sm()))>
                                    <span class="group-data-has-logo/logo:hidden">"Upload logo"</span>
                                    <span class="hidden group-data-has-logo/logo:inline">"Replace logo"</span>
                                </label>
                                <span class="hidden group-data-has-logo/logo:contents">
                                    <button type="button" onclick="crmsLogoRemove(this)" class=(button::ghost_sm())>"Remove logo"</button>
                                </span>
                            </div>
                            <span id="company-logo-hint" data-hint="true" role="none" class="caption-style text-subtle data-error:text-danger block">
                                "PNG, JPG, WebP or SVG up to 2 MB. You can also drop a file here."
                            </span>
                        </div>
                        <input
                            id="company-logo"
                            name="logo"
                            type="file"
                            accept=(LOGO_TYPES.join(","))
                            onchange="crmsLogo(this)"
                            class="sr-only"
                        >
                    </div>

                    <div class="flex flex-col gap-2">
                        <label for="company-name" class="caption-style text-soft select-none">
                            "Company name"
                            <span aria-hidden="true" class="text-subtle">" *"</span>
                        </label>
                        <input
                            id="company-name"
                            name="name"
                            maxlength="80"
                            placeholder="Acme Inc."
                            autocomplete="off"
                            autofocus="autofocus"
                            aria-describedby="company-name-error"
                            oninput="crmsInitial(this); this.removeAttribute('aria-invalid')"
                            class=(format!("{INPUT} peer aria-invalid:border-danger"))
                        >
                        <span id="company-name-error" role="alert" class="caption-style text-danger hidden peer-aria-invalid:block">"Enter a company name."</span>
                    </div>

                    <div class="grid gap-4 sm:grid-cols-2">
                        field(label: "Segment", id: "company-segment", select(id: "company-segment", name: "segment", options: segments))
                        field(label: "Stage", id: "company-stage", select(id: "company-stage", name: "stage", options: stages))
                    </div>
                )

                section(
                    title: "Ownership & deal",
                    field(
                        label: "Account owner",
                        id: "company-owner",
                        select(id: "company-owner", name: "owner", options: owners.into_iter().map(|o| o.name).collect())
                    )
                    <div class="grid gap-4 sm:grid-cols-2">
                        field(
                            label: "Pipeline value",
                            id: "company-pipeline",
                            <div class="relative">
                                <span aria-hidden="true" class="text-subtle pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-[14px] leading-none">"$"</span>
                                <input id="company-pipeline" name="pipeline" type="number" min="0" step="1000" inputmode="numeric" placeholder="250000" class=(format!("{INPUT} pl-6 tabular-nums"))>
                            </div>
                        )
                        field(
                            label: "Open deals",
                            id: "company-deals",
                            <input id="company-deals" name="deals" type="number" min="0" inputmode="numeric" value="1" class=(format!("{INPUT} tabular-nums"))>
                        )
                    </div>
                    <div class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-2">
                            <label for="company-win" class="caption-style text-soft select-none">"Win probability"</label>
                            <output for="company-win" data-win="true" class="caption-style text-foreground tabular-nums">(WIN_DEFAULT) "%"</output>
                        </div>
                        <div class="flex flex-col gap-3">
                            <input
                                id="company-win"
                                name="win"
                                type="range"
                                min="0"
                                max="100"
                                step="1"
                                value=(WIN_DEFAULT)
                                style=(format!("--win:{WIN_DEFAULT}%"))
                                oninput="crmsWin(this)"
                                class=(RANGE)
                            >
                            <span aria-hidden="true" class="flex h-3 w-full items-center gap-[2px] overflow-hidden rounded-[2px] border border-ink/4 bg-ink/8 px-px">
                                for i in 0..WIN_CELLS {
                                    <span data-cell=(cell(i)) class="h-2 min-w-px flex-1 rounded-[1px] data-[cell=off]:bg-ink/8 data-[cell=red]:bg-danger data-[cell=amber]:bg-warning data-[cell=green]:bg-success"></span>
                                }
                            </span>
                        </div>
                    </div>
                )

                section(
                    title: "Last interaction",
                    <div class="grid gap-4 sm:grid-cols-2">
                        field(
                            label: "Date",
                            id: "company-interaction-date",
                            <input id="company-interaction-date" name="date" type="date" max=(TODAY) value=(TODAY) class=(format!("{INPUT} tabular-nums"))>
                        )
                        field(
                            label: "Type",
                            id: "company-interaction-type",
                            select(id: "company-interaction-type", name: "type", options: INTERACTION_TYPES.map(String::from).to_vec())
                        )
                    </div>
                )

                <div class="border-line-strong flex items-center justify-end gap-2 border-t px-6 py-4">
                    if full {
                        <span class="caption-style text-danger mr-auto">"The table is full."</span>
                    }
                    <button type="button" commandfor="new-company" command="close" class=(button::secondary_lg())>"Cancel"</button>
                    <button type="submit" data-busy="true" disabled=(full) class=(format!("{} disabled:pointer-events-none disabled:opacity-50", button::primary_lg()))>
                        icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="size-4" })
                        "Create Company"
                    </button>
                </div>
            </form>
        </dialog>
    })
}

/// A titled section of the form.
#[component]
async fn section(cx: &Cx, title: &'static str, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <fieldset class="flex min-w-0 flex-col gap-4 px-6 py-5 shadow-[inset_0_-1px_0_var(--line-strong)] last-of-type:shadow-none">
            <legend class="eyebrow-style text-soft float-left mb-0 w-full">(title)</legend>
            (child)
        </fieldset>
    })
}

/// A field: a label over its control.
#[component]
async fn field(
    cx: &Cx,
    label: &'static str,
    id: &'static str,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex flex-col gap-2">
            <label for=(id) class="caption-style text-soft select-none">(label)</label>
            (child)
        </div>
    })
}

#[component]
async fn select(
    cx: &Cx,
    id: &'static str,
    name: &'static str,
    options: Vec<String>,
) -> Result<impl View> {
    Ok(view! {
        <div class="relative">
            <select id=(id) name=(name) class=(SELECT)>
                for option in options {
                    <option value=(option.clone())>(option)</option>
                }
            </select>
            icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="pointer-events-none absolute top-1/2 right-3 size-3 -translate-y-1/2 text-(--chevron)" })
        </div>
    })
}
