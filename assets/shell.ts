// Keyboard focus for the sheets and the sidebar, which open without a native <dialog>.

// A panel's visibility transition keeps it hidden for its first frame, where focus() does nothing.
function crmsFocus(el: HTMLElement, tries = 10): void {
  el.focus();
  if (document.activeElement !== el && tries > 0) setTimeout(() => crmsFocus(el, tries - 1), 30);
}

// Sheets open and close by navigation (src/app/sheet.rs). When one opens, focus moves to its
// close link; when it closes, back to the link that opened it.
let sheetOpener: string | null = null;
let sheetOpen = false;

document.addEventListener(
  "click",
  (event) => {
    const link = event.target instanceof Element ? event.target.closest("a[href]") : null;
    if (!(link instanceof HTMLAnchorElement)) return;
    const query = new URL(link.href).searchParams;
    if (["company", "profile", "contact", "activity"].some((key) => query.has(key))) sheetOpener = link.getAttribute("href");
  },
  true,
);

function crmsSyncSheet(): void {
  const close = document.querySelector<HTMLElement>("[role=dialog][aria-modal=true][data-open] [data-close]");
  if (close && !sheetOpen) crmsFocus(close);
  if (!close && sheetOpen && sheetOpener !== null) {
    document.querySelector<HTMLElement>(`a[href="${CSS.escape(sheetOpener)}"]`)?.focus();
    sheetOpener = null;
  }
  sheetOpen = close !== null;
}

// Runs after the runtime's own post-navigation focus, so this one wins.
new MutationObserver(crmsSyncSheet).observe(document.documentElement, {
  subtree: true,
  childList: true,
  attributes: true,
  attributeFilter: ["data-open"],
});
document.addEventListener("DOMContentLoaded", crmsSyncSheet);

// The sidebar (src/app/sidebar.rs). Below lg it slides in over the page, which goes inert so Tab
// stays inside; Esc or the backdrop closes it. From lg up a button in it hides it, one in the header
// brings it back, and the
// `nav` cookie lets the server render that choice on the next page.
let navOpener: HTMLElement | null = null;

function crmsNavPage(inert: boolean): void {
  const sidebar = document.getElementById("sidebar");
  for (const sibling of sidebar?.parentElement?.children ?? []) {
    if (sibling !== sidebar && !sibling.hasAttribute("data-nav-backdrop")) sibling.toggleAttribute("inert", inert);
  }
}

function crmsNavOpen(button: HTMLElement): void {
  const sidebar = document.getElementById("sidebar");
  if (!sidebar) return;
  navOpener = button;
  sidebar.setAttribute("data-open", "");
  button.setAttribute("aria-expanded", "true");
  crmsNavPage(true);
  const first = sidebar.querySelector<HTMLElement>("a[href]");
  if (first) crmsFocus(first);
}

function crmsNavClose(): void {
  const sidebar = document.getElementById("sidebar");
  if (!sidebar?.hasAttribute("data-open")) return;
  sidebar.removeAttribute("data-open");
  crmsNavPage(false);
  navOpener?.setAttribute("aria-expanded", "false");
  navOpener?.focus();
  navOpener = null;
}

function crmsNavToggle(): void {
  const closed = document.documentElement.classList.toggle("nav-closed");
  document.cookie = closed ? "nav=closed; path=/; max-age=31536000; samesite=lax" : "nav=; path=/; max-age=0; samesite=lax";
  // The button just pressed is gone; focus its counterpart.
  const next = document.querySelector<HTMLElement>(closed ? "[data-nav-show]" : "[data-nav-hide]");
  if (next) crmsFocus(next);
}

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") crmsNavClose();
});
// Widening past lg turns the slide-in sheet back into a column: drop its open state.
matchMedia("(min-width: 64rem)").addEventListener("change", crmsNavClose);
