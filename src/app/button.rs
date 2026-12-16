//! Button variants as class strings. Join a base, a variant and a size.
//! The six button rules (size, label, contrast, depth, detail, motion) are in docs/design.md.

/// Shape, focus and motion shared by every button. Feedback lands within 100ms; a press
/// sinks 1px. On touch screens the tap area grows to at least 44px. No font weight: each
/// size sets its own, since Tailwind would apply two weights without class merging.
pub const BASE: &str = "inline-flex shrink-0 cursor-pointer items-center justify-center whitespace-nowrap rounded-full leading-none outline-none select-none transition-[background-color,color,box-shadow,translate] duration-100 ease-power3-out active:translate-y-px motion-reduce:transition-none motion-reduce:active:translate-y-0 pointer-coarse:min-h-11 pointer-coarse:min-w-11 focus-visible:ring-2 focus-visible:ring-ring";

const SECONDARY: &str = "shadow-raised bg-secondary text-secondary-foreground hover:bg-muted";
const PRIMARY: &str =
    "shadow-primary bg-primary text-primary-foreground hover:bg-(--primary-hover)";
const SM: &str = "gap-1.5 p-[9px] text-[12px] font-medium";
/// 48px tall, 24px sides, 17px semibold, the icon 10px from the label. `relative` holds the
/// spinner a `data-busy` submit button shows while its form posts (assets/button.ts).
const LG: &str = "busy relative h-12 gap-2.5 px-6 text-[17px] font-semibold";

/// `variant="secondary" size="icon"`.
pub fn secondary_icon() -> String {
    format!("{BASE} {SECONDARY} size-[30px] p-0 font-medium")
}

/// `variant="secondary"` with no size padding, for callers that set their own.
pub fn secondary() -> String {
    format!("{BASE} {SECONDARY} p-0 font-medium")
}

/// `variant="nav" size="md"`; `active` is the current page. The current page is a marker,
/// not an action, so it keeps a quiet outline instead of the raised edge.
pub fn nav(active: bool, quiet: bool) -> String {
    let state = if active {
        "h-8 bg-sidebar-primary text-foreground shadow-[0px_0px_0px_1px_var(--raised-edge)]"
    } else if quiet {
        "h-[30px] text-subtle hover:text-foreground"
    } else {
        "h-[30px] text-sidebar-foreground hover:text-foreground"
    };
    format!(
        "{BASE} group w-full justify-start rounded-lg gap-1.5 px-2 py-0 text-[14px] font-medium {state}"
    )
}

/// `variant="secondary" size="sm"`.
pub fn secondary_sm() -> String {
    format!("{BASE} {SECONDARY} {SM}")
}

/// `variant="secondary" size="lg"`.
pub fn secondary_lg() -> String {
    format!("{BASE} {SECONDARY} {LG} [--busy:var(--secondary-foreground)]")
}

/// `variant="primary" size="sm"`.
pub fn primary_sm() -> String {
    format!("{BASE} {PRIMARY} {SM}")
}

/// `variant="primary" size="lg"`: a view's main action.
pub fn primary_lg() -> String {
    format!("{BASE} {PRIMARY} {LG} [--busy:var(--primary-foreground)]")
}

/// `variant="ghost" size="sm"`. No fill, so no edge to meet 3:1; its label still meets 4.5:1.
pub fn ghost_sm() -> String {
    format!("{BASE} text-subtle hover:bg-ink/6 hover:text-foreground {SM}")
}

/// Destructive, `size="sm"`.
pub fn danger_sm() -> String {
    format!("{BASE} text-danger hover:bg-ink/6 {SM}")
}

/// Destructive, `size="lg"`: the button that confirms a delete.
pub fn danger_lg() -> String {
    format!(
        "{BASE} shadow-raised bg-secondary text-danger hover:bg-muted {LG} [--busy:var(--danger)]"
    )
}

/// `variant="subtle" size="sm"`.
pub fn subtle_sm() -> String {
    format!("{BASE} shadow-raised bg-border text-foreground hover:bg-muted {SM}")
}

/// `variant="item" size="none"`. Not built on [`BASE`]: its alignment, weight and wrapping
/// replace BASE's, and Tailwind would apply both without class merging.
pub const ITEM: &str = "inline-flex w-full shrink-0 cursor-pointer items-start justify-start gap-3 rounded-lg p-0 text-left font-normal leading-none whitespace-normal text-foreground outline-none select-none transition-[background-color,color,box-shadow] duration-100 ease-power3-out hover:bg-ink/4 focus-visible:ring-2 focus-visible:ring-ring";

/// `variant="ghost" size="icon-sm"`.
pub fn ghost_icon_sm() -> String {
    format!("{BASE} text-subtle hover:bg-ink/6 hover:text-foreground size-6 p-0 font-medium")
}
