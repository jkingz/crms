# Design

CRMS's look: a dense, quiet tool UI in light and dark. Neutral greys, one violet primary, colour reserved for Tags, status and trends. Every value below lives in `styles.css`; use the Tailwind classes it generates and never a raw hex outside it.

## Colour

Every colour token is `light-dark(<light>, <dark>)`; the hex values below are the dark ones. The theme follows the system setting until the user picks one with the header switch; the pick is the `theme` cookie, and the server puts `light` or `dark` on `<html>` so the first paint is right. Text tokens meet WCAG AA (4.5:1) on every surface they sit on, in both themes.

- For hover tints and hairlines use `ink` with an opacity (`bg-ink/6`), never `white/…` or `black/…`: it is black in light and white in dark.
- White logo artwork is `Logo::Mono`; it is inverted in light mode.

| Role | Tokens | Use |
| --- | --- | --- |
| Surfaces | `background` #161616, `sidebar` #171717, `secondary` #1e1e1e, `card` #1b1d20, `muted` #2a2a2a, `popover` | Page, sidebar, buttons and inputs, cards, hover and selected states, overlays |
| Text | `foreground` #f9fbff, `chip`, `soft` #a4a4a4, `muted-foreground` / `sidebar-foreground` #7f7f7f, `subtle` #676767, `faint` | Primary text, then four steps down for secondary text, labels, placeholders and disabled |
| Lines | `border` #232323, `line-strong` / `input` #393939, `ring` #676767 | Table and panel rules, overlay and field edges, focus rings |
| Primary | `primary` #4124fb, `--primary-hover` | One primary action per view (New Company, submit) |
| Status | `success`, `warning`, `danger` / `destructive`, `status`, `trend`, `trend-muted`, `track` | Win Probability cells, errors, the selected-option dot, Activity Trend bars |
| Tags | `--tag-<tone>-bg/-border/-text` for blue, purple, green, moss, red, orange, amber, teal, yellow, neutral | Segment and Stage labels; each Tag maps to one tone (see `Tag::tone`) |

## Type

- **Faces:** Geist (variable, body and UI) and Inter Display Medium (display), both self-hosted from `fonts/`.
- **Scale:** small and flat. `h1` 16px medium, `h2` 16px semibold, `h3` 16px regular, `p` 14px, `.lead-style` 14px, `.caption-style` 12px, `.eyebrow-style` 12px uppercase with 1px tracking. Line height is 1 for UI text, 1.15 for paragraphs.

## Space, shape and layout

- **Radius:** `--radius` 0.5rem (`rounded-lg`); `sm`, `md` and `xl` step 4px, 2px and +4px from it. Buttons and badges are pills (`rounded-full`); overlays use `rounded-xl`.
- **Rhythm:** 4px steps. Page gutters are 16px (`px-4`); sheets and dialogs pad 24px (`px-6`). Header row 14px vertical padding, sheet header 56px tall, sheet footer 62px.
- **Shell:** a 254px sidebar beside the page from `lg` up, hidden by the panel button in its top row and brought back by the one that then appears at the start of the header (remembered in the `nav` cookie); below `lg` it slides in as a sheet from the menu button and closes on Esc or the backdrop. Sheets and the sidebar move focus inside when they open and back to their opener when they close (`assets/shell.ts`).
- **Breakpoints:** Tailwind's defaults. `sm` switches the toolbar menus for the mobile filter sheet and widens sheets; `md` and `lg` add command-palette columns.
- **Depth:** light comes from above. Buttons use `shadow-raised` or `shadow-primary`: an edge, a lit top line and a shadow falling below. Overlays use `shadow-overlay` and a `black/60` backdrop with a 6px blur.

## Motion

- **Curves:** the `ease-power1` to `ease-power4` families and `ease-smooth-in-out`. Enter on `-out`, leave on `-in`.
- **Durations:** 100ms for button hover and press, 150ms for other hover and colour, 200 to 250ms for popovers and dialogs, 350ms in and 250ms out for sheets.
- **Reduced motion:** in the app, one rule in `styles.css` limits transitions to opacity, colour and visibility, so sheets, dialogs, popovers and counters change state without sliding or zooming; the page cross-fade is off.
- **Properties:** transitions animate `translate`, `scale`, `opacity`, colour and visibility; never `width`, `height`, `top` or `left`, which make the browser redo layout every frame.
- **How:** CSS only in the app, with `@starting-style` and `transition-behavior: allow-discrete` on native `<dialog>` and `popover`. Full page loads cross-fade with `@view-transition`.
- **Landing page:** `/welcome` alone uses GSAP and Lenis (ADR 0004), from `assets/landing.ts`: a word-by-word headline, smooth scrolling, open Deals drifting slowly behind the headline (CSS alone, `.drift`; a strip above it below `lg`; "Pause background" stops it), and a preview table that updates every few seconds as if a teammate were working in it (browser-only, paused off screen). The visit is a Deal: a Win Probability meter in the header climbs from Discovery to Won with the scroll, and the last section draws it as wide as the page. One section is held still while it scrolls (from `lg`): a phone call whose kept phrases travel into their fields, on a full-width `primary` ground used nowhere else. Marked Deals move to Won once, and the Forecast follows. Sections don't fade in. Same curves (`power3.out` and `power4.out` enters). With reduced motion nothing animates and nothing starts hidden.

## UX rules

The UI should work when the user scans instead of reads. If a screen needs instructions, fix the screen, not the copy.

1. **Constraints before helper text.** Input types, `required`, `min`/`max`, `maxlength` and `inputmode` stop bad input; a hint under a field is for a rule the control can't show ("At least 8 characters.").
2. **Errors at the field.** A field's error sits under that field with `aria-invalid` on the control (New Company's name). Only an error that belongs to no single field (wrong email or password, too many attempts) goes in the alert above the submit button.
3. **Defaults decide for the user.** Preselect the common choice: New Company starts with one Deal and today's date.
4. **App screens are workspaces.** Hero type and marketing copy belong on `/welcome` and the public pages. Once signed in, pixels go to the Companies and the next action, not to headers that repeat the sidebar.
5. **One sentence.** When something must be explained, one short sentence. Needing more means the screen should change.
6. **Deletion pass.** Before a new screen is styled, mark every visible element keep, shrink, move or delete. Delete boxes inside boxes and labels that repeat what the layout already says; keep the accessible name (`aria-label`, region label) when a visible label goes.

## Parts

| Part | Where | Use |
| --- | --- | --- |
| Buttons | `app/button.rs` | `secondary` for most actions, `primary` once per view, `ghost` for low-weight actions (Reset, close), `nav` in the sidebar, `item` for list rows |
| Sheet | `app/sheet.rs` | Right-hand panel for a Company Detail, Owner profile, Contact form or Log Activity form; open state in the URL (ADR 0001) |
| Dialog | New Company, Edit Company, New Deal, delete confirmation, command palette | Native modal `<dialog>` centred, or a bottom sheet below `sm` (mobile filters) |
| Popover | Filter menus, Notifications, a Deal card's "Move to" menu | Native `popover` anchored with CSS anchor positioning |
| Banner | `app/verify_email.rs` | One line on `card` above the page header with one `secondary` action, for something the User must do |
| Tag | `app/companies.rs` | Segment or Stage label in its tone; at most two per row, then `+n` |
| Field and select | New Company, mobile filters | 12px `soft` label over a 36px control on `secondary` with a `line-strong` edge |
| Count badge | Sidebar, Notifications, mobile filters | 16px pill on `muted` with `chip` text |

### Button rules

1. **Size.** `lg` (`primary_lg`, `secondary_lg`) is 48px tall with 24px side padding: the landing page actions, sign-in and sign-up, and the submit row of a dialog or sheet. `sm` stays compact for dense toolbars and rows, and every button grows to at least 44px on touch screens (`pointer-coarse`), where thumbs miss anything smaller.
2. **Label.** `lg` is 17px semibold, `sm` 12px medium. Sentence case, a verb plus an object: "Add Company", "Export CSV", "Reset filters". Glossary terms keep their capitals. Exempt: Cancel, Sign in and Sign up, sidebar pages, and icon buttons (they carry an `aria-label`).
3. **Contrast.** Label at least 4.5:1 on its fill, and the edge at least 3:1 on the surface beneath (`--button-edge`, `--primary-edge`), in both themes. A flat grey fill with no edge sits near 1.1:1 and vanishes. `ghost` and `link` have no fill, so only the label rule applies.
4. **Depth.** Light from above: a lit top edge, a shadow falling down, and a recessed track behind any segmented control.
5. **Detail.** Pills (`rounded-full`), so the radius always covers height + 2. At most one icon; 10px from the label at `lg`, 6px at `sm`.
6. **Motion.** Feedback within 100ms: hover changes colour, press sinks 1px. A `data-busy` submit button swaps its label for a spinner and stays pressed while its form posts, and a light runs once around its rim in 200ms when clicked (`assets/button.ts`). Reduced motion drops the press and the rim light, and slows the spinner.

## Screenshots

A new screen or a layout change ends with a screenshot at 1440 wide, and at 390 when the phone layout changes, checked against this document and the screens already built.

When the change opens a sheet, dialog or popover, also tab through it with the keyboard: focus moves inside when it opens, stays inside a modal while it is open, and returns to the control that opened it when Esc or Close shuts it.
