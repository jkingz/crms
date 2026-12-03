//! crmx's `Button` variants as class strings. Join a base, a variant and a size.

pub const BASE: &str = "inline-flex shrink-0 cursor-pointer items-center justify-center whitespace-nowrap rounded-full font-medium leading-none outline-none select-none transition-[background-color,color,box-shadow] duration-150 ease-power3-out focus-visible:ring-2 focus-visible:ring-ring/60";

const RAISED: &str = "shadow-[0px_0px_0px_1px_rgba(0,0,0,0.4),inset_0px_1px_0px_0px_rgba(255,255,255,0.1),inset_0px_0px_0px_1px_rgba(255,255,255,0.06)]";

/// `variant="secondary" size="icon"`.
pub fn secondary_icon() -> String {
    format!("{BASE} {RAISED} bg-secondary text-secondary-foreground hover:bg-muted size-[30px] p-0")
}

/// `variant="secondary"` with no size padding, for callers that set their own.
pub fn secondary() -> String {
    format!("{BASE} {RAISED} bg-secondary text-secondary-foreground hover:bg-muted p-0")
}

/// `variant="muted" size="md"`.
pub fn muted_md() -> String {
    format!(
        "{BASE} {RAISED} bg-muted text-foreground hover:bg-(--muted-hover) gap-1.5 p-2 text-[14px] leading-none"
    )
}

/// `variant="nav" size="md"`; `active` is the current page.
pub fn nav(active: bool, quiet: bool) -> String {
    let state = if active {
        format!("h-8 bg-sidebar-primary text-foreground {RAISED}")
    } else if quiet {
        "h-[30px] text-subtle hover:text-foreground".to_owned()
    } else {
        "h-[30px] text-sidebar-foreground hover:text-foreground".to_owned()
    };
    format!("{BASE} group w-full justify-start rounded-lg gap-1.5 px-2 py-0 text-[14px] {state}")
}

/// `variant="secondary" size="sm"`.
pub fn secondary_sm() -> String {
    format!(
        "{BASE} {RAISED} bg-secondary text-secondary-foreground hover:bg-muted gap-1.5 p-[9px] text-[12px]"
    )
}

/// `variant="primary" size="sm"`.
pub fn primary_sm() -> String {
    format!(
        "{BASE} bg-primary text-primary-foreground hover:bg-(--primary-hover) shadow-[0px_4px_4px_0px_rgba(42,42,42,0.32),0px_0px_0px_1px_var(--edge),inset_0px_4px_6px_0px_rgba(255,255,255,0.2),inset_0px_0px_0px_1px_rgba(255,255,255,0.15),inset_0px_-8px_14px_0px_rgba(0,0,0,0.15)] gap-1.5 p-[9px] text-[12px]"
    )
}

/// `variant="ghost" size="sm"`.
pub fn ghost_sm() -> String {
    format!("{BASE} text-subtle hover:bg-white/6 hover:text-foreground p-[9px] text-[12px]")
}

/// `variant="subtle" size="sm"`.
pub fn subtle_sm() -> String {
    format!(
        "{BASE} bg-border text-foreground shadow-[0px_0px_0px_1px_var(--muted-hover)] hover:bg-muted p-[9px] text-[12px]"
    )
}

/// `variant="item" size="none"`. Not built on [`BASE`]: its alignment, weight and wrapping
/// replace BASE's, and without crmx's class merging both would apply.
pub const ITEM: &str = "inline-flex w-full shrink-0 cursor-pointer items-start justify-start gap-3 rounded-lg p-0 text-left font-normal leading-none whitespace-normal text-foreground outline-none select-none transition-[background-color,color,box-shadow] duration-150 ease-power3-out hover:bg-white/4 focus-visible:ring-2 focus-visible:ring-ring/60";

/// `variant="ghost" size="icon-sm"`.
pub fn ghost_icon_sm() -> String {
    format!("{BASE} text-subtle hover:bg-white/6 hover:text-foreground size-6 p-0")
}

/// `variant="link" size="none"`.
pub fn link() -> String {
    format!(
        "{BASE} rounded-none text-foreground underline decoration-from-font underline-offset-2 hover:text-soft p-0"
    )
}
