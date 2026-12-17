//! The New Company dialog, and the same form editing a Company from its Company Detail. A native
//! modal `<dialog>`; the form posts to `/companies` or `/companies/{id}`.

use topcoat::{
    Result,
    context::Cx,
    icon::icon,
    view::{Child, View, attributes, component, view},
};

use crate::{
    app::button,
    features::companies::{
        Company, Filters, INTERACTION_TYPES, LOGO_TYPES, Logo, Owner, TODAY, Tag, encode,
    },
    icons,
};

pub const INPUT: &str = "flex h-9 w-full min-w-0 rounded-lg border border-line-strong bg-secondary px-3 text-[14px] leading-none text-foreground outline-none transition-[border-color] duration-150 ease-power3-out placeholder:text-subtle focus-visible:border-ring";

/// The select-trigger look on a native `<select>`.
// shortcut: the open list is the browser's own, not a styled popover with Owner avatars; switch
// to `appearance: base-select` once Safari and Firefox support it.
pub const SELECT: &str = "flex h-9 w-full min-w-0 cursor-pointer appearance-none items-center rounded-lg border border-line-strong bg-secondary pr-8 pl-3 text-[14px] leading-none text-foreground outline-none transition-[border-color] duration-150 ease-power3-out focus-visible:border-ring";

/// A slider on a native range input; the script sets `--win` as it moves.
const RANGE: &str = "h-5 w-full cursor-pointer appearance-none bg-transparent outline-none [&::-webkit-slider-runnable-track]:h-1.5 [&::-webkit-slider-runnable-track]:rounded-full [&::-webkit-slider-runnable-track]:bg-[linear-gradient(to_right,var(--soft)_var(--win),var(--track)_var(--win))] [&::-webkit-slider-thumb]:-mt-[5px] [&::-webkit-slider-thumb]:size-4 [&::-webkit-slider-thumb]:cursor-grab [&::-webkit-slider-thumb]:appearance-none [&::-webkit-slider-thumb]:rounded-full [&::-webkit-slider-thumb]:bg-foreground [&::-webkit-slider-thumb]:shadow-[0px_2px_6px_0px_rgba(0,0,0,0.5),0px_0px_0px_1px_var(--raised-edge)] focus-visible:[&::-webkit-slider-thumb]:shadow-[0px_2px_6px_0px_rgba(0,0,0,0.5),0px_0px_0px_4px_rgba(255,255,255,0.12)] [&::-moz-range-track]:h-1.5 [&::-moz-range-track]:rounded-full [&::-moz-range-track]:bg-[linear-gradient(to_right,var(--soft)_var(--win),var(--track)_var(--win))] [&::-moz-range-thumb]:size-4 [&::-moz-range-thumb]:rounded-full [&::-moz-range-thumb]:border-0 [&::-moz-range-thumb]:bg-foreground";

/// The dialogs' surface; the caller adds a max width.
pub const DIALOG: &str = "border-line-strong bg-popover text-popover-foreground shadow-overlay m-auto max-h-[calc(100dvh-2rem)] w-[calc(100%-2rem)] scale-95 overflow-y-auto rounded-xl border p-0 opacity-0 outline-none transition-[opacity,scale,display,overlay] transition-discrete duration-200 ease-power3-in backdrop:bg-black/60 backdrop:opacity-0 backdrop:backdrop-blur-[6px] backdrop:transition-[opacity,display,overlay] backdrop:transition-discrete backdrop:duration-200 open:scale-100 open:opacity-100 open:duration-250 open:ease-power3-out open:backdrop:opacity-100 starting:open:scale-95 starting:open:opacity-0 starting:open:backdrop:opacity-0";

const WIN_CELLS: usize = 40;
const WIN_DEFAULT: usize = 50;

#[component]
pub async fn new_company(
    cx: &Cx,
    filters: Filters,
    /// The Company being edited, with where to go once saved; `None` adds one.
    #[default]
    edit: Option<(Company, String)>,
    /// The Workspace's Owners, the Account owner choices.
    owners: Vec<Owner>,
    /// The Workspace holds `MAX_COMPANIES` already.
    full: bool,
) -> Result<impl View> {
    let editing = edit.is_some();
    let (company, next) = edit.unzip();
    let action = match (&company, next) {
        (Some(c), Some(next)) => format!("/companies/{}?next={}", encode(&c.id), encode(&next)),
        _ => format!("/companies{}", filters.href().trim_start_matches('/')),
    };
    // The dialog's id, and the prefix of its fields', so the two dialogs don't share any.
    let (dialog, p) = if editing {
        ("edit-company", "edit-company-field")
    } else {
        ("new-company", "company")
    };
    let (heading, description, submit) = if editing {
        (
            "Edit Company",
            "Open Deals and Pipeline Value add up from the Company's Deals.",
            "Save changes",
        )
    } else {
        (
            "New Company",
            "Add a company to the pipeline. It appears in the list right away.",
            "Create Company",
        )
    };
    let label_of = |segment: bool| {
        company.as_ref().and_then(|c| {
            c.tags
                .iter()
                .find(|t| t.is_segment() == segment)
                .map(|t| t.label().to_owned())
        })
    };
    let (segment, stage) = (label_of(true), label_of(false));
    let current_owner = company.as_ref().map(|c| c.owner.clone());
    let name = company.as_ref().map(|c| c.name.clone()).unwrap_or_default();
    let initial: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
    // The saved logo, which the preview starts with.
    let saved = company
        .as_ref()
        .filter(|c| c.logo == Logo::Uploaded)
        .map(|c| format!("/logos/{}", encode(&c.id)));
    let win = company
        .as_ref()
        .map_or(WIN_DEFAULT, |c| usize::from(c.win_probability));
    let (date, interaction) = company.as_ref().map_or((TODAY.to_owned(), None), |c| {
        (
            c.last_interaction.date.clone(),
            Some(c.last_interaction.label.to_owned()),
        )
    });
    let mut owner_names: Vec<String> = owners.into_iter().map(|o| o.name).collect();
    // An Owner who has left the Workspace stays choosable.
    if let Some(owner) = &current_owner
        && !owner_names.contains(owner)
    {
        owner_names.push(owner.clone());
    }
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
    let filled = (win * WIN_CELLS + 50) / 100;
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
        <dialog
            id=(dialog)
            aria-labelledby=(format!("{dialog}-title"))
            aria-describedby=(format!("{dialog}-description"))
            closedby="any"
            onclose="crmsNewCompanyReset(this)"
            class=(format!("{DIALOG} max-w-[560px]"))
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
                    <h2 id=(format!("{dialog}-title")) class="h2-style">(heading)</h2>
                    <p id=(format!("{dialog}-description")) class="caption-style text-soft">(description)</p>
                </div>
                <button
                    type="button"
                    commandfor=(dialog)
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
                        data-current=(saved.clone())
                        data-has-logo=(saved.is_some().then_some(""))
                        ondragover="event.preventDefault(); this.dataset.dragging = ''"
                        ondragleave="delete this.dataset.dragging"
                        ondrop="crmsLogoDrop(event, this)"
                        class="group/logo data-dragging:border-line-strong flex items-center gap-4 rounded-xl border border-dashed border-transparent transition-[border-color,background-color] duration-150 ease-power3-out data-dragging:bg-ink/3"
                    >
                        <span class="bg-muted flex size-14 shrink-0 items-center justify-center overflow-hidden rounded-[14px] shadow-[0px_6px_6px_0px_rgba(15,15,15,0.24),0px_0px_0px_1.5px_var(--border)]">
                            <img src=(saved.clone()) alt="Company logo preview" class="hidden size-9 object-contain group-data-has-logo/logo:block">
                            <span data-initial="true" class="h2-style text-soft peer empty:hidden group-data-has-logo/logo:hidden">(initial)</span>
                            icon(data: icons::BUILDING, attrs: attributes! { aria-hidden="true" class="text-subtle size-5 peer-[:not(:empty)]:hidden group-data-has-logo/logo:hidden" })
                        </span>
                        <div class="flex min-w-0 flex-col gap-2">
                            <div class="flex flex-wrap items-center gap-2">
                                <label for=(format!("{p}-logo")) aria-describedby=(format!("{p}-logo-hint")) class=(format!("{} has-[+input:focus-visible]:ring-2", button::secondary_sm()))>
                                    <span class="group-data-has-logo/logo:hidden">"Upload logo"</span>
                                    <span class="hidden group-data-has-logo/logo:inline">"Replace logo"</span>
                                </label>
                                <span class="hidden group-data-has-logo/logo:contents">
                                    <button type="button" onclick="crmsLogoRemove(this)" class=(button::ghost_sm())>"Remove logo"</button>
                                </span>
                            </div>
                            <span id=(format!("{p}-logo-hint")) data-hint="true" role="none" class="caption-style text-subtle data-error:text-danger block">
                                "PNG, JPG, WebP or SVG up to 2 MB. You can also drop a file here."
                            </span>
                        </div>
                        if editing {
                            <input name="remove_logo" type="checkbox" class="hidden">
                        }
                        <input
                            id=(format!("{p}-logo"))
                            name="logo"
                            type="file"
                            accept=(LOGO_TYPES.join(","))
                            onchange="crmsLogo(this)"
                            class="sr-only"
                        >
                    </div>

                    <div class="flex flex-col gap-2">
                        <label for=(format!("{p}-name")) class="caption-style text-soft select-none">
                            "Company name"
                            <span aria-hidden="true" class="text-subtle">" *"</span>
                        </label>
                        <input
                            id=(format!("{p}-name"))
                            name="name"
                            value=(name)
                            maxlength="80"
                            placeholder="Acme Inc."
                            autocomplete="off"
                            autofocus="autofocus"
                            aria-describedby=(format!("{p}-name-error"))
                            oninput="crmsInitial(this); this.removeAttribute('aria-invalid')"
                            class=(format!("{INPUT} peer aria-invalid:border-danger"))
                        >
                        <span id=(format!("{p}-name-error")) role="alert" class="caption-style text-danger hidden peer-aria-invalid:block">"Enter a company name."</span>
                    </div>

                    <div class="grid gap-4 sm:grid-cols-2">
                        field(label: "Segment", id: format!("{p}-segment"), select(id: format!("{p}-segment"), name: "segment", options: segments, selected: segment))
                        field(label: "Stage", id: format!("{p}-stage"), select(id: format!("{p}-stage"), name: "stage", options: stages, selected: stage))
                    </div>
                )

                section(
                    title: "Ownership & deal",
                    field(
                        label: "Account owner",
                        id: format!("{p}-owner"),
                        select(id: format!("{p}-owner"), name: "owner", options: owner_names, selected: current_owner)
                    )
                    if !editing {
                        <div class="grid gap-4 sm:grid-cols-2">
                            field(
                                label: "Pipeline value",
                                id: "company-pipeline".to_owned(),
                                <div class="relative">
                                    <span aria-hidden="true" class="text-subtle pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-[14px] leading-none">"$"</span>
                                    <input id="company-pipeline" name="pipeline" type="number" min="0" step="1000" inputmode="numeric" placeholder="250000" class=(format!("{INPUT} pl-6 tabular-nums"))>
                                </div>
                            )
                            field(
                                label: "Open deals",
                                id: "company-deals".to_owned(),
                                <input id="company-deals" name="deals" type="number" min="0" inputmode="numeric" value="1" class=(format!("{INPUT} tabular-nums"))>
                            )
                        </div>
                    }
                    <div class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-2">
                            <label for=(format!("{p}-win")) class="caption-style text-soft select-none">"Win probability"</label>
                            <output for=(format!("{p}-win")) data-win="true" class="caption-style text-foreground tabular-nums">(win) "%"</output>
                        </div>
                        <div class="flex flex-col gap-3">
                            <input
                                id=(format!("{p}-win"))
                                name="win"
                                type="range"
                                min="0"
                                max="100"
                                step="1"
                                value=(win)
                                style=(format!("--win:{win}%"))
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
                            id: format!("{p}-interaction-date"),
                            <input id=(format!("{p}-interaction-date")) name="date" type="date" max=(TODAY) value=(date) class=(format!("{INPUT} tabular-nums"))>
                        )
                        field(
                            label: "Type",
                            id: format!("{p}-interaction-type"),
                            select(id: format!("{p}-interaction-type"), name: "type", options: INTERACTION_TYPES.map(String::from).to_vec(), selected: interaction)
                        )
                    </div>
                )

                <div class="border-line-strong flex items-center justify-end gap-2 border-t px-6 py-4">
                    if full {
                        <span class="caption-style text-danger mr-auto">"The table is full."</span>
                    }
                    <button type="button" commandfor=(dialog) command="close" class=(button::secondary_lg())>"Cancel"</button>
                    <button type="submit" data-busy="true" disabled=(full) class=(format!("{} disabled:pointer-events-none disabled:opacity-50", button::primary_lg()))>
                        if !editing {
                            icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="size-4" })
                        }
                        (submit)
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
pub(super) async fn field(
    cx: &Cx,
    label: &'static str,
    id: String,
    #[default] child: Child<'_>,
) -> Result<impl View> {
    Ok(view! {
        <div class="flex flex-col gap-2">
            <label for=(id) class="caption-style text-soft select-none">(label)</label>
            (child)
        </div>
    })
}

/// A select of Companies by id, since two can share a name.
#[component]
pub(super) async fn company_select(
    cx: &Cx,
    id: &'static str,
    companies: Vec<Company>,
    /// The chosen Company's id; any other value leaves the first one chosen.
    #[default]
    selected: String,
) -> Result<impl View> {
    Ok(view! {
        <div class="relative">
            <select id=(id) name="company" class=(SELECT)>
                for c in companies {
                    <option value=(c.id.as_str()) selected=(c.id == selected)>(c.name.as_str())</option>
                }
            </select>
            icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="pointer-events-none absolute top-1/2 right-3 size-3 -translate-y-1/2 text-(--chevron)" })
        </div>
    })
}

#[component]
pub(super) async fn select(
    cx: &Cx,
    id: String,
    name: &'static str,
    options: Vec<String>,
    selected: Option<String>,
) -> Result<impl View> {
    Ok(view! {
        <div class="relative">
            <select id=(id) name=(name) class=(SELECT)>
                for option in options {
                    <option value=(option.clone()) selected=(selected.as_ref() == Some(&option))>(option)</option>
                }
            </select>
            icon(data: icons::CHEVRON_DOWN, attrs: attributes! { aria-hidden="true" class="pointer-events-none absolute top-1/2 right-3 size-3 -translate-y-1/2 text-(--chevron)" })
        </div>
    })
}
