"use strict";
// Written in command-palette.ts; command-palette.js is tsc's output, never edited by hand (see tsconfig.json).
// The command palette's browser-only parts: Cmd/Ctrl+K, filtering, arrow keys,
// Enter and reset on close. Each option carries its lowercase search text in data-search.
// shortcut: substring match in list order, not fuzzy ranking; rank if users ask.
if (!window.crmsPaletteBound) {
    window.crmsPaletteBound = true;
    document.addEventListener("keydown", (event) => {
        if (event.key.toLowerCase() !== "k" || !(event.metaKey || event.ctrlKey))
            return;
        if (event.altKey || event.shiftKey)
            return;
        const dialog = document.getElementById("command-palette");
        if (!dialog)
            return;
        event.preventDefault();
        dialog.open ? dialog.close() : dialog.showModal();
    });
}
function crmsPaletteInput(dialog) {
    return dialog.querySelector("input");
}
function crmsPaletteOptions(dialog) {
    return [...dialog.querySelectorAll("[role=option]:not([hidden])")];
}
function crmsPaletteSelect(dialog, option) {
    for (const o of dialog.querySelectorAll("[aria-selected=true]"))
        o.setAttribute("aria-selected", "false");
    const input = crmsPaletteInput(dialog);
    if (!option)
        return input.removeAttribute("aria-activedescendant");
    option.setAttribute("aria-selected", "true");
    input.setAttribute("aria-activedescendant", option.id);
    option.scrollIntoView({ block: "nearest" });
}
function crmsPaletteFilter(dialog) {
    const input = crmsPaletteInput(dialog);
    const query = input.value.trim().toLowerCase();
    for (const option of dialog.querySelectorAll("[role=option]")) {
        option.hidden = !(option.dataset.search ?? "").includes(query);
    }
    for (const group of dialog.querySelectorAll("[data-group]")) {
        group.hidden = !group.querySelector("[role=option]:not([hidden])");
    }
    const options = crmsPaletteOptions(dialog);
    // Like cmdk: the separator only shows unfiltered, the header and empty text by result count.
    dialog.querySelector("[data-separator]").hidden = query !== "";
    dialog.querySelector("[data-header]").hidden = options.length === 0;
    const empty = dialog.querySelector("[data-empty]");
    empty.hidden = options.length > 0;
    empty.textContent = `No results for “${input.value}”`;
    crmsPaletteSelect(dialog, options[0]);
}
function crmsPaletteKey(event, dialog) {
    // Esc only closes the palette, not a sheet beneath it (see the layout's onkeydown).
    if (event.key === "Escape")
        return event.stopPropagation();
    const options = crmsPaletteOptions(dialog);
    const at = options.findIndex((o) => o.getAttribute("aria-selected") === "true");
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        const step = event.key === "ArrowDown" ? 1 : -1;
        crmsPaletteSelect(dialog, options[(at + step + options.length) % options.length]);
    }
    else if (event.key === "Enter" && at >= 0) {
        event.preventDefault();
        options[at].click();
    }
}
function crmsPaletteHover(event, dialog) {
    const option = event.target.closest("[role=option]");
    if (option && option.getAttribute("aria-selected") !== "true")
        crmsPaletteSelect(dialog, option);
}
function crmsPaletteReset(dialog) {
    crmsPaletteInput(dialog).value = "";
    crmsPaletteFilter(dialog);
}
