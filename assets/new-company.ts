// The New Company and edit dialogs' browser-only parts: logo preview, drop and checks,
// the live initial, the Win Probability readout, and reset on close.
const LOGO_TYPES = ["image/png", "image/jpeg", "image/webp", "image/svg+xml"];
const HINT = "PNG, JPG, WebP or SVG up to 2 MB. You can also drop a file here.";

function crmsLogo(input: HTMLInputElement): void {
  const zone = input.closest<HTMLElement>("[data-logo]")!;
  const hint = zone.querySelector<HTMLElement>("[data-hint]")!;
  const preview = zone.querySelector("img")!;
  const file = input.files?.[0];
  URL.revokeObjectURL(preview.src);
  // The edit dialog's saved logo and its hidden Remove logo box.
  const current = zone.dataset.current;
  const removed = zone.querySelector<HTMLInputElement>("[name=remove_logo]");
  let error: string | null = null;
  if (file && !LOGO_TYPES.includes(file.type)) error = "Use a PNG, JPG, WebP or SVG image.";
  else if (file && file.size > 2 * 1024 * 1024) error = "Keep the image under 2 MB.";
  if (error || !file) {
    // An invalid file is dropped; any earlier choice goes with it.
    input.value = "";
    if (current && !removed?.checked) {
      preview.src = current;
      zone.dataset.hasLogo = "";
    } else {
      preview.removeAttribute("src");
      delete zone.dataset.hasLogo;
    }
  } else {
    if (removed) removed.checked = false;
    preview.src = URL.createObjectURL(file);
    zone.dataset.hasLogo = "";
  }
  hint.textContent = error ?? HINT;
  hint.toggleAttribute("data-error", !!error);
  hint.setAttribute("role", error ? "alert" : "none");
}

function crmsLogoRemove(button: HTMLButtonElement): void {
  const input = button.closest("[data-logo]")!.querySelector<HTMLInputElement>("input[type=file]")!;
  input.value = "";
  const removed = button.closest("[data-logo]")!.querySelector<HTMLInputElement>("[name=remove_logo]");
  if (removed) removed.checked = true;
  crmsLogo(input);
}

function crmsLogoDrop(event: DragEvent, zone: HTMLElement): void {
  event.preventDefault();
  delete zone.dataset.dragging;
  const input = zone.querySelector<HTMLInputElement>("input[type=file]")!;
  if (event.dataTransfer) input.files = event.dataTransfer.files;
  crmsLogo(input);
}

function crmsInitial(input: HTMLInputElement): void {
  input.form!.querySelector("[data-initial]")!.textContent = input.value.trim().slice(0, 1).toUpperCase();
}

// Mirrors the segment-bar component: red, amber, then green thirds of the filled cells.
function crmsWin(input: HTMLInputElement): void {
  const form = input.form!;
  const cells = form.querySelectorAll<HTMLElement>("[data-cell]");
  const filled = Math.round((Number(input.value) / 100) * cells.length);
  const red = Math.floor(filled / 3);
  const amber = Math.ceil(filled / 3);
  cells.forEach((cell, i) => {
    cell.dataset.cell = i >= filled ? "off" : i < red ? "red" : i < red + amber ? "amber" : "green";
  });
  form.querySelector("[data-win]")!.textContent = input.value + "%";
  input.style.setProperty("--win", input.value + "%");
}

function crmsField(form: HTMLFormElement, name: string): HTMLInputElement {
  return form.elements.namedItem(name) as HTMLInputElement;
}

// Only the name is checked before creating; the server checks everything again.
function crmsNewCompanySubmit(event: SubmitEvent, form: HTMLFormElement): void {
  const name = crmsField(form, "name");
  if (name.value.trim()) return;
  event.preventDefault();
  name.setAttribute("aria-invalid", "true");
  name.focus();
}

function crmsNewCompanyReset(dialog: HTMLDialogElement): void {
  const form = dialog.querySelector("form")!;
  form.reset();
  crmsField(form, "name").removeAttribute("aria-invalid");
  crmsLogo(crmsField(form, "logo"));
  crmsInitial(crmsField(form, "name"));
  crmsWin(crmsField(form, "win"));
}
