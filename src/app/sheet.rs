//! crmx's `Sheet`: a right-hand panel over a backdrop, with a header holding a title and a close
//! link. It is always in the page so the runtime's morph flips `data-open` and the slide plays
//! both ways. Closing is a link to the page URL without the sheet's query value.

use topcoat::{
    Result,
    context::Cx,
    icon::{IconData, icon},
    runtime::{link_attrs, prefetch_mode},
    view::{Child, View, attributes, component, view},
};

use crate::{app::button, icons};

/// Shared by the panel and backdrop: hidden and inert when closed, sliding or fading on
/// crmx's 350ms in / 250ms out curves.
const MOTION: &str = "invisible transition-[translate,opacity,visibility] duration-250 ease-power3-in data-open:visible data-open:duration-350 data-open:ease-power3-out";

// shortcut: focus isn't moved into the sheet on open or back to its opener on close (crmx does
// both); add a small focus script when keyboard use is tested.
#[component]
pub async fn sheet(
    cx: &Cx,
    /// Prefixes the title's id.
    id: &'static str,
    open: bool,
    title: &'static str,
    glyph: IconData,
    close: String,
    close_label: &'static str,
    /// The panel's width from `sm` up, as Tailwind classes.
    width: &'static str,
    #[default] child: Child<'_>,
) -> Result<impl View> {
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
            aria-labelledby=(format!("{id}-title"))
            data-open=(open)
            inert=(!open)
            class=(format!("{MOTION} {width} bg-background text-foreground border-line-strong fixed inset-y-0 right-0 z-50 flex h-dvh w-full translate-x-full flex-col border-l outline-none data-open:translate-x-0 starting:data-open:translate-x-full"))
        >
            <div class="border-line-strong flex h-14 shrink-0 items-center justify-between gap-2 border-b px-6">
                <div class="flex items-center gap-2">
                    icon(data: glyph, attrs: attributes! { aria-hidden="true" class="text-icon size-3.5" })
                    <h2 id=(format!("{id}-title")) class="lead-style">(title)</h2>
                </div>
                // Esc clicks this (see the layout's `onkeydown`).
                <a
                    data-close="true"
                    (link_attrs(cx, close, prefetch_mode(cx)))
                    aria-label=(close_label)
                    class=(format!("{} -mr-1", button::ghost_icon_sm()))
                >
                    icon(data: icons::X, attrs: attributes! { aria-hidden="true" class="text-foreground size-4" })
                </a>
            </div>
            (child)
        </div>
    })
}

/// crmx's `SheetFooter`.
pub const FOOTER: &str =
    "border-line-strong flex h-[62px] shrink-0 items-center justify-between gap-2 border-t px-6";
