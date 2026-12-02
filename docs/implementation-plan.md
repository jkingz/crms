# Implementation plan

CRMS rebuilds crmx (`../crmx`) in Rust on Topcoat 0.12. Only crmx's look comes across: no React, Radix, zustand or Drizzle code is ported. Terms are in [GLOSSARY.md](../GLOSSARY.md); page state follows [ADR 0001](adr/0001-page-state-in-url-rendered-on-server.md).

## Decisions that shape every milestone

- **Styling:** Topcoat's `tailwind` feature (Tailwind v4 CLI, pinned in `build.rs`). crmx's `app/globals.css` is copied into `styles.css` almost unchanged: `@theme`, `:root` colours, tag colours, radius, layout padding, easing curves. `tw-animate-css` is vendored as a plain CSS file; `tailwind-scrollbar` is replaced with `scrollbar-width` / `scrollbar-color`.
- **Fonts:** crmx's vendored `Geist-latin.woff2` and `InterDisplay-Medium.woff2`, loaded from local files. No remote fonts.
- **Icons:** crmx's SVGs under `public/assets/images` become `IconData` constants in `src/icons.rs` (`currentColor` where crmx styled them with CSS); images (avatars, logos, detail pictures) are `asset!`s.
- **Overlays:** the browser's `<dialog>` and `popover`, opened by Topcoat signals, animated with CSS (`@starting-style`, `transition-behavior: allow-discrete`) on crmx's easing curves. No JS UI or animation library.
- **Animation:** all CSS, including `SlidingNumber` (a column of digits a signal slides). Rive/Lottie runtimes only when a real file needs one.
- **Data until M8:** the Companies, Owners and Notifications from crmx's `data/*.ts`, converted to Rust and cleaned to the glossary (one Segment, zero or more Stages). Changes (new Companies, uploaded logos, read Notifications) live in server memory and are lost on restart.
- **Deploy:** Docker on Render, deploying every merge to `main` from M0. In-memory data resets on each restart until M8.
- **Done when (every UI milestone):** the Checks chain in AGENTS.md is green, and screenshots of crmx and CRMS side by side at 1440 and 390 wide match by eye.

## Milestones

### M0 — Setup

- Topcoat crate with module routing, the browser runtime and Tailwind. ✔ (scaffolded)
- `styles.css` from crmx's `globals.css`; `tw-animate-css` vendored; native scrollbar CSS.
- Fonts loaded locally; dark `color-scheme` on `<html>`.
- CI running the Checks chain; Dockerfile and `render.yaml`. ✔ (written; CI first runs on the first push)
- `GET /healthz` for Render's health check. ✔
- First deploy: connect `jkingz/crms` to Render as a Blueprint (reads `render.yaml`).

**Done when:** `/` on the Render URL renders a blank page in crmx's background colour and Geist, and CI is green.

### M1 — Shell: sidebar and companies table

- Sidebar (sections, nav items, collapsed state) and page header.
- Companies table with every column: logo, name, Tags, Owner, Open Deals, Pipeline Value, Win Probability, Trend sparkline, Last Interaction; row selection checkboxes; table footer.
- Built-in data module (`features/companies`).

**Done when:** the shell and table match crmx at 1440 wide.

### M2 — Toolbar, filters and CSV export

- Sort by the five crmx sort keys; Owner, Stage and Activity Window filters; reset. All in the URL (ADR 0001).
- `GET /companies.csv` with the same query string.
- Unit tests: sorting, filtering, Activity Window, CSV escaping.

**Done when:** every filter and sort combination crmx offers gives the same rows, and the CSV opens in a spreadsheet.

### M3 — Detail and profile sheets

- Company detail sheet (`?company=<id>`): score card, Pipeline Health, activity trend, sections.
- Owner profile sheet (`?profile=<name>`): account details.
- Slide-in/out transitions on crmx's easing curves; Esc and the back button close them.

### M4 — New-company dialog

- `<dialog>` form with crmx's sections and validation; logo upload with preview.
- New Company and its logo held in memory; logo served from `/logos/{id}`.

### M5 — Command palette

- Cmd/Ctrl+K opens a `<dialog>`; a signal filters the in-page list of Company names; Enter opens the detail sheet.

### M6 — Notifications

- Notifications popover with the five kinds, unread dots, mark one / mark all read (in memory); `SlidingNumber` unread count.

### M7 — Mobile parity

- crmx's breakpoints, mobile filter sheet and sidebar behaviour at 390 wide.

**Done when:** every M1–M6 screen also matches crmx at 390 wide.

### M8 — Database and sign-in

- Choose Render Postgres or Neon; schema for Companies, Owners, Notifications, users and sessions; replace the in-memory store behind the same functions the pages call.
- Email and password sign-in. Decide who sees which Companies (today: the Current User sees all).

**Done when:** data survives a restart and a signed-out visitor is sent to sign in.
