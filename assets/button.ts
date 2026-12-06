// A submit button marked data-busy shows a spinner from the moment its form posts until the
// next page arrives (styles.css `.busy`). A submit an inline check cancelled shows none.
// shortcut: no "done" check mark, since every busy form navigates away; add one if a form starts saving in place.

document.addEventListener("submit", (event) => {
  const button = event.submitter;
  if (event.defaultPrevented || !(button instanceof HTMLButtonElement) || !button.hasAttribute("data-busy")) return;
  button.setAttribute("aria-busy", "true");
});

// Back to a page kept in the browser's cache would otherwise show a spinner forever.
window.addEventListener("pageshow", () => {
  for (const button of document.querySelectorAll("[data-busy][aria-busy=true]")) button.removeAttribute("aria-busy");
});
