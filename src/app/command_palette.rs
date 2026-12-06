//! The command palette. A native modal
//! `<dialog>` opened by Cmd/Ctrl+K or the header's Search button; `command-palette.js` filters
//! the in-page list, so searching never reaches the server.

use topcoat::{
    Result,
    asset::asset,
    context::Cx,
    icon::icon,
    runtime::{link_attrs, prefetch_mode},
    view::{View, attributes, component, view},
};

use crate::{
    app::companies::{company_logo, owner_avatar, segment_bar, tag_chip},
    features::{
        activities::last_interaction,
        companies::{
            Company, Filters, Owner, companies, format_date, format_money, owner_of, owners,
            split_tags,
        },
        db::WorkspaceId,
    },
    icons,
};

const GRID: &str = "grid grid-cols-[minmax(0,1fr)_96px] gap-x-4 md:grid-cols-[minmax(0,1.1fr)_minmax(0,1.4fr)_minmax(0,1fr)_96px] lg:grid-cols-[minmax(0,1.1fr)_minmax(0,1.5fr)_minmax(0,1.1fr)_96px_120px_minmax(0,1fr)]";

const HEADERS: [(&str, &str); 6] = [
    ("Company", ""),
    ("Segment & Stage", "hidden md:block"),
    ("Account owner", "hidden md:block"),
    ("Pipeline", "text-right"),
    ("Win probability", "hidden text-right lg:block"),
    ("Last interaction", "hidden lg:block"),
];

/// One result row; the script moves `aria-selected`.
const ITEM: &str = "text-soft aria-selected:text-foreground aria-selected:bg-ink/6 relative flex h-10 cursor-pointer items-center gap-3 rounded-lg px-2.5 text-[14px] leading-none transition-colors duration-150 ease-power3-out outline-none select-none";

const KBD: &str = "caption-style border-line-strong bg-muted text-soft inline-flex h-5 min-w-5 items-center justify-center rounded-md border px-1.5 font-sans";

const TILE: &str = "bg-muted flex size-6 shrink-0 items-center justify-center rounded-md shadow-[0px_0px_0px_1px_var(--border)]";

#[component]
pub async fn command_palette(
    cx: &Cx,
    filters: Filters,
    /// The read-only Demo User gets no New Company action.
    demo: bool,
    /// The Workspace whose Companies it searches.
    workspace: WorkspaceId,
) -> Result<impl View> {
    let rows = companies(workspace).await?;
    let owners = owners(workspace).await?;
    Ok(view! {
        <script src=(asset!("../../assets/command-palette.js"))></script>
        <dialog
            id="command-palette"
            aria-label="Search"
            aria-describedby="command-palette-description"
            closedby="any"
            onclose="crmsPaletteReset(this)"
            onkeydown="crmsPaletteKey(event, this)"
            class="border-line-strong bg-popover text-popover-foreground shadow-overlay mx-auto mt-[12dvh] w-[calc(100%-2rem)] max-w-[960px] scale-[0.98] overflow-hidden rounded-xl border p-0 opacity-0 outline-none transition-[opacity,scale,display,overlay] transition-discrete duration-150 ease-power3-in backdrop:bg-black/60 backdrop:opacity-0 backdrop:backdrop-blur-[6px] backdrop:transition-[opacity,display,overlay] backdrop:transition-discrete backdrop:duration-150 open:scale-100 open:opacity-100 open:duration-200 open:ease-power3-out open:backdrop:opacity-100 open:backdrop:duration-200 starting:open:scale-[0.98] starting:open:opacity-0 starting:open:backdrop:opacity-0"
        >
            <p id="command-palette-description" class="sr-only">"Search companies by name, owner, segment or stage"</p>
            <div class="border-line-strong flex h-12 items-center gap-2.5 border-b px-4">
                icon(data: icons::SEARCH, attrs: attributes! { aria-hidden="true" class="text-subtle size-3.5 shrink-0" })
                <input
                    type="text"
                    role="combobox"
                    aria-label="Search"
                    aria-expanded="true"
                    aria-controls="command-palette-list"
                    aria-autocomplete="list"
                    autocomplete="off"
                    spellcheck="false"
                    autofocus="autofocus"
                    placeholder="Search companies, owners, stages…"
                    oninput="crmsPaletteFilter(this.closest('dialog'))"
                    class="text-foreground placeholder:text-subtle h-full min-w-0 flex-1 bg-transparent text-[14px] leading-none outline-none"
                >
                <kbd class=(KBD)>"Esc"</kbd>
            </div>
            <div data-header="true" aria-hidden="true" class=(format!("{GRID} caption-style border-line-strong text-subtle h-9 items-center border-b px-4"))>
                for (label, class) in HEADERS {
                    <span class=(format!("truncate {class}"))>(label)</span>
                }
            </div>
            <div class="max-h-[min(360px,50dvh)] overflow-y-auto">
                <div
                    id="command-palette-list"
                    role="listbox"
                    aria-label="Results"
                    onclick="if (event.target.closest('[role=option]')) this.closest('dialog').close()"
                    onpointermove="crmsPaletteHover(event, this.closest('dialog'))"
                    class="p-1.5"
                >
                    <p data-empty="true" hidden="hidden" class="caption-style text-subtle py-10 text-center"></p>
                    <div data-group="companies" role="group">
                        for company in rows.iter() {
                            command_row(company: company, owner: owner_of(&owners, &company.owner), href: filters.href_with_company(&company.id))
                        }
                    </div>
                    if !demo {
                    <div data-separator="true" class="bg-line-strong -mx-1.5 my-1.5 h-px"></div>
                    <div data-group="actions" role="group" aria-labelledby="command-palette-actions">
                        <div id="command-palette-actions" class="text-faint px-2.5 pt-2 pb-1.5 text-[12px] leading-none font-medium tracking-[1px] uppercase">"Actions"</div>
                        // An invoker: closing the palette on click, then this opens the dialog.
                        <button
                            type="button"
                            id="command-palette-new-company"
                            role="option"
                            aria-selected="false"
                            tabindex="-1"
                            data-search="new company add create"
                            commandfor="new-company"
                            command="show-modal"
                            class=(format!("{ITEM} w-full"))
                        >
                            <span class=(TILE)>
                                icon(data: icons::PLUS, attrs: attributes! { aria-hidden="true" class="text-soft size-3" })
                            </span>
                            "New Company"
                        </button>
                    </div>
                    }
                </div>
            </div>
            <div class="caption-style border-line-strong text-subtle flex h-10 items-center gap-4 border-t px-4">
                <span class="flex items-center gap-1.5">
                    <kbd class=(KBD)>"↑"</kbd>
                    <kbd class=(KBD)>"↓"</kbd>
                    "Navigate"
                </span>
                <span class="flex items-center gap-1.5">
                    <kbd class=(KBD)>"↵"</kbd>
                    "Open"
                </span>
            </div>
        </dialog>
    })
}

#[component]
async fn command_row(cx: &Cx, company: &Company, owner: Owner, href: String) -> Result<impl View> {
    let last = last_interaction(company);
    let (shown, hidden) = split_tags(&company.tags);
    // What the search matches: name, Owner, Segment and Stages.
    let search = std::iter::once(company.name.as_str())
        .chain([owner.name.as_str()])
        .chain(company.tags.iter().map(|t| t.label()))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    Ok(view! {
        <a
            (link_attrs(cx, href, prefetch_mode(cx)))
            id=(format!("command-palette-{}", company.id))
            role="option"
            aria-selected="false"
            tabindex="-1"
            data-search=(search)
            class=(format!("{ITEM} {GRID} text-foreground h-11 gap-x-4"))
        >
            <span class="flex min-w-0 items-center gap-2.5">
                <span class=(TILE)>
                    company_logo(company: company, alt: String::new(), class: "size-3.5")
                </span>
                <span class="truncate">(company.name.as_str())</span>
            </span>
            <span class="hidden min-w-0 items-center gap-[3px] overflow-hidden md:flex">
                for tag in shown.iter().copied() {
                    tag_chip(tag: tag, small: true)
                }
                if hidden > 0 {
                    <span class="inline-flex h-[22px] shrink-0 items-center justify-center rounded-full border border-(--tag-neutral-border) bg-(--tag-neutral-bg) px-1.5 text-[14px] leading-none whitespace-nowrap text-(--tag-neutral-text)">
                        "+" (hidden)
                    </span>
                }
            </span>
            <span class="text-soft hidden min-w-0 items-center gap-1.5 md:flex">
                owner_avatar(owner: &owner)
                <span class="truncate">(owner.name.as_str())</span>
            </span>
            <span class="flex items-center justify-end gap-1 tabular-nums">
                <span class="text-muted-foreground">"$"</span>
                (format_money(company.pipeline_value))
            </span>
            <span class="hidden items-center justify-end gap-2 tabular-nums lg:flex">
                segment_bar(percent: company.win_probability, width: "w-[60px]")
                <span class="w-[4ch] text-right">(company.win_probability) "%"</span>
            </span>
            <span class="text-soft hidden min-w-0 items-center gap-1 lg:flex">
                icon(data: icons::CALENDAR, attrs: attributes! { aria-hidden="true" class="size-3.5 shrink-0" })
                <span class="shrink-0 tabular-nums">(format_date(&last.0))</span>
                <span aria-hidden="true" class="mx-[3px] h-2 w-px shrink-0 bg-ink/15"></span>
                <span class="truncate">(last.1)</span>
            </span>
        </a>
    })
}
