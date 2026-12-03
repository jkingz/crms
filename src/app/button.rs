//! crmx's `Button` variants as class strings. Join a base, a variant and a size.

pub const BASE: &str = "inline-flex shrink-0 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded-full font-medium leading-none outline-none select-none transition-[background-color,color,box-shadow] duration-150 ease-power3-out focus-visible:ring-2 focus-visible:ring-ring/60";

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
        "{BASE} {RAISED} bg-muted text-foreground hover:bg-(--muted-hover) p-2 text-[14px] leading-none"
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
