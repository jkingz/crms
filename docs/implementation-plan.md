# Implementation plan

CRMS is a sales CRM in Rust on Topcoat 0.12. Its look is described in [design.md](design.md). Terms are in [GLOSSARY.md](../GLOSSARY.md); page state follows [ADR 0001](adr/0001-page-state-in-url-rendered-on-server.md).

## Decisions that shape every milestone

- **Styling:** Topcoat's `tailwind` feature (Tailwind v4 CLI, pinned in `build.rs`). `styles.css` holds every token: `@theme`, `:root` colours, tag colours, radius, layout padding, easing curves. `tw-animate-css` is vendored as a plain CSS file; `tailwind-scrollbar` is replaced with `scrollbar-width` / `scrollbar-color`.
- **Fonts:** vendored `Geist-latin.woff2` and `InterDisplay-Medium.woff2`, loaded from local files. No remote fonts.
- **Icons:** SVGs as `IconData` constants in `src/icons.rs` (`currentColor` where CSS colours them); images (avatars, logos, detail pictures) are `asset!`s.
- **Overlays:** the browser's `<dialog>` and `popover`, opened by Topcoat signals, animated with CSS (`@starting-style`, `transition-behavior: allow-discrete`) on the easing curves in `styles.css`. No JS UI or animation library.
- **Animation:** all CSS in the app, including `SlidingNumber` (a column of digits a signal slides). The landing page alone uses GSAP and Lenis (ADR 0004). Rive/Lottie runtimes only when a real file needs one.
- **Demo data:** the built-in Companies, Owners and Notifications are compiled in (one Segment, zero or more Stages per Company). All data lives in Neon Postgres and the built-in data only seeds the read-only Demo Workspace (ADR 0005).
- **Deploy:** Docker on Render from M0, moved to a Vercel container in December 2026; every merge to `main` deploys. The database is Neon Postgres, reached through `DATABASE_URL`.
- **Done when (every UI milestone):** the Checks chain in AGENTS.md is green, and screenshots at 1440 and 390 wide match [design.md](design.md) by eye.

## Milestones

### M0 — Setup

- Topcoat crate with module routing, the browser runtime and Tailwind. ✔ (scaffolded)
- `styles.css` with the design tokens; `tw-animate-css` vendored; native scrollbar CSS.
- Fonts loaded locally; dark `color-scheme` on `<html>`.
- CI running the Checks chain; Dockerfile and `render.yaml`. ✔ (written; CI first runs on the first push)
- `GET /healthz` for Render's health check. ✔
- First deploy: connect `jkingz/crms` to Render as a Blueprint (reads `render.yaml`).

**Done when:** `/` on the Render URL renders a blank page in the background colour and Geist, and CI is green.

### M1 — Shell: sidebar and companies table

- Sidebar (sections, nav items, collapsed state) and page header.
- Companies table with every column: logo, name, Tags, Owner, Open Deals, Pipeline Value, Win Probability, Trend sparkline, Last Interaction; row selection checkboxes; table footer.
- Built-in data module (`features/companies`).

**Done when:** the shell and table match the design at 1440 wide.

### M2 — Toolbar, filters and CSV export

- Sort by the five sort keys; Owner, Stage and Activity Window filters; reset. All in the URL (ADR 0001).
- `GET /companies.csv` with the same query string.
- Unit tests: sorting, filtering, Activity Window, CSV escaping.

**Done when:** every filter and sort combination gives the expected rows, and the CSV opens in a spreadsheet.

### M3 — Detail and profile sheets

- Company detail sheet (`?company=<id>`): score card, Pipeline Health, activity trend, sections.
- Owner profile sheet (`?profile=<name>`): account details.
- Slide-in/out transitions on the design's easing curves; Esc and the back button close them.

### M4 — New-company dialog

- `<dialog>` form with sections and validation; logo upload with preview.
- New Company and its logo held in memory; logo served from `/logos/{id}`.

### M5 — Command palette

- Cmd/Ctrl+K opens a `<dialog>`; a small script filters the in-page list of Company names (the runtime's expressions have no lowercase or key handling); Enter opens the detail sheet.

### M6 — Notifications

- Notifications popover with the five kinds, unread dots, mark one / mark all read (in memory); `SlidingNumber` unread count.

### M7 — Mobile parity

- Breakpoints, mobile filter sheet and sidebar behaviour at 390 wide.

**Done when:** every M1–M6 screen also matches the design at 390 wide.

### M8 — Database and sign-in

- Neon Postgres (ADR 0002): store added Companies and read Notifications behind the same functions the pages call; users and sessions come with sign-in.
- Email and password sign-in, with open sign-up; every signed-in User sees every Company (ADR 0003).

**Done when:** data survives a restart and a signed-out visitor is sent to sign in.

## Sidebar pages

Every sidebar item either opens a page or is removed. New pages use read-only, compiled-in demo data, sit behind sign-in, keep their filters in the URL (ADR 0001), open the Company Detail sheet on `?company=`, and follow the Companies table's 390-wide patterns (Deals Board columns scroll sideways). Demo dates are stored as days ago, so they never go stale. No `/api/v1` routes until mobile resumes. Terms: Deal, Phase, Deals Board, Forecast, Contact, Activity, Team (GLOSSARY.md).

### M14 — Sidebar and table

- Remove Email Sequences, Invite teammates and Help.
- Each Owner on one Team; a Team item opens `/` with `?team=`, which combines with the Owner filter.
- Segment filter.
- Export selected: with rows ticked, Export downloads only those (`/companies.csv?id=a&id=b`); otherwise every filtered row.
- Unit tests: Team and Segment filters, `id` selection in the CSV.

**Done when:** every remaining sidebar item is a link or a page in a later milestone, and each new filter and Export selected give the expected rows.

### M15 — Deals Board

- Demo Deals per Company: its Open Deals count in open Phases, plus about one Won or Lost. A test checks each built-in Company's open Deals match its Open Deals and Pipeline Value.
- `/deals`: one column per Phase, cards with logo, Deal name, value and Owner; Owner and Segment filters.
- Deals Board badge = count of open Deals.

**Done when:** the Deals add up to the table's figures, and the board matches design.md at 1440 and 390 wide.

### M16 — Forecast

- `/forecast?quarter=`: one row per Owner plus a total; Open, Weighted, Won for Deals closing that quarter; table only.
- Unit tests: quarter bucketing and weighted sums.

**Done when:** the totals match the Deals for each quarter.

### M17 — Contacts

- Demo Contacts, 1–3 per Company.
- `/contacts`: Name, Title, Company, Email, Phone; Owner and Segment filters. No search, CSV or editing.
- Contacts badge = Contact count; Forecast and Activities lose their badges.

**Done when:** the table and filters work at 1440 and 390 wide.

### M18 — Activities

- Demo Activities (Call, Email, Meeting, Note), 3–6 per Company.
- Last Interaction and the Activity Window count come from a Company's newest Activity; Companies added with New Company keep what was entered.
- `/activities`: feed, newest first; Owner, type and Activity Window filters.
- Unit tests: deriving Last Interaction, the filters.

**Done when:** the Companies table shows the same rows and Last Interactions as before for the built-in data, and the feed works at 1440 and 390 wide.

## SaaS

CRMS becomes a paid SaaS for small B2B sales teams in the Philippines, the EU and the US, built solo with Claude. The Demo Workspace stays public and unchanged for prospects and the portfolio. Decisions: ADR 0005 (Workspaces), 0006 (billing), 0007 (MCP sign-in). Terms: Workspace, Admin, Member, Demo Workspace, Seat, Connected App, Reminder, Digest, Rule (GLOSSARY.md).

- **Hosting:** a Docker container on Vercel, watched by UptimeRobot on `/healthz`. Which Vercel plan after the first paying customer: not decided.
- **Email:** Resend over its HTTP API, key in `RESEND_API_KEY`.
- **Pricing:** US$2.99, €2.99 or ₱169 per Seat per month, at least 3 Seats, 14-day trial, read-only when unpaid (ADR 0006).
- **Not yet:** two-factor sign-in, SOC 2 / ISO 27001, annual billing, a custom Rule editor, Postgres row-level security. Each waits for a customer to ask.

### M19 — Workspaces and data in Postgres

- Workspaces, membership and `workspace_id` on every row; one query helper adds the Workspace (ADR 0005).
- Companies, Deals, Contacts, Activities and Notifications in Postgres, editable; read Notifications per User; Owners are Members.
- The built-in data seeds the read-only Demo Workspace; Companies added under ADR 0003 move into one Workspace owned by the earliest User.
- Tests: a Member of one Workspace can't read or change another's rows, through pages, CSV and `/api/v1`.

**Done when:** two Workspaces side by side see only their own data, the Demo Workspace looks as it does today, and data survives a restart.

### M20 — Email, roles and invites

- Resend; email verification before inviting or paying; password reset by email.
- Admin and Member; Admins invite by email (link lasts 7 days) and remove Members.
- Signing up creates a Workspace; an invite joins an existing one.

**Done when:** a new User signs up, verifies, invites a second User who joins as a Member, and a forgotten password can be reset.

### M28 — AI call intake

Pulled ahead of M21 (decided 2026-12-18): a client-facing demo of an AI phone agent logging into CRMS, built at zero cost. The why and the stack are in [ai-agents-plan.md](ai-agents-plan.md).

- Inbound Calls arrive on a signed webhook and are saved raw before any processing (#152).
- An LLM (Gemini free tier through an OpenAI-compatible endpoint) turns each into a Call Activity and a Contact (#153).
- Failed Inbound Calls retry on a schedule and can be replayed (#154); an alert fires when Calls arrive but none are processed for 2 hours (#155).
- A processed Inbound Call posts to Slack or Discord (#156).
- `/mcp` on API bearer tokens: search Companies, get a Company, list Activities, log an Activity; ADR 0008 defers ADR 0007's OAuth (#157).
- Demo script, runbook and README diagram (#158); a 2-minute Loom (#159).

**Done when:** a sample Call sent by the demo script shows up as an Activity and in Slack or Discord; with the LLM key revoked, the alert fires and a Replay after the fix logs the missed Call; and Claude Desktop logs an Activity over `/mcp`.

### M21 — Compliance

- Admins export the Workspace (CSV and JSON) and delete it; any User deletes their own account.
- Audit log: sign-ins, invites, removals, exports, deletions, billing changes; Admins can read it.
- Legal pages: privacy notice covering the Philippine Data Privacy Act, GDPR and US law; Terms; a DPA customers accept at sign-up; a public list of the services that handle data (Vercel, Neon, Resend, PayMongo, Anthropic); EU Standard Contractual Clauses for data in Oregon; the Data Protection Officer's contact.
- Breach runbook in `docs/`: who is told, within 72 hours (NPC and GDPR).
- Backups: Neon point-in-time restore checked once and the steps written down.
- Before starting: confirm NPC registration rules (Circular 2022-04 thresholds) and get a one-off review from a Philippine lawyer before launch.

**Done when:** an Admin can export and delete a Workspace, the audit log shows each listed event, and the legal pages and DPA are live.

### M22 — Billing

- Subscription rows in CRMS; PayMongo in test mode behind one `features/` module and a webhook route (ADR 0006).
- 14-day trial; Seats counted from Members, at least 3; read-only when unpaid.
- Pricing page in USD, EUR or PHP by the visitor's country, with a switcher.
- Before starting: confirm PayMongo's test mode, recurring billing, currencies and fees, and that Cloudflare's country header reaches the app on Vercel.

**Done when:** a test-mode payment turns a trial Workspace active, a failed renewal turns it read-only, and paying again unlocks it.

### M23 — MCP read tools

- `/mcp` streamable HTTP endpoint; CRMS as OAuth 2.1 server with PKCE and dynamic client registration (ADR 0007).
- Read tools: search Companies, get a Company, list Deals, Forecast, list Activities; scoped to one Workspace.
- Admins see and revoke Connected Apps.
- Tests: PKCE, redirect URI matching, scope and Workspace checks, token expiry.

**Done when:** Claude adds CRMS as a custom connector, signs in, and answers "which Deals close this quarter?" from a Workspace's data.

### M24 — Reminders and Digest

- A scheduled job raises Reminders: Companies with no Activity for 14 days (per Workspace setting), Deals 7 days before close.
- Users get a time zone and a daily Digest at 8am, which they can turn off.

**Done when:** a Company left alone past the limit raises one Reminder, and the Digest arrives once a day.

### M25 — Rules

- A fixed list of Rules per Workspace (about 5 events and a few actions: notify, email, add a Stage), turned on by Admins.

**Done when:** each Rule on the list fires once for its event, and none fires when off.

### M26 — MCP write tools

- Write tools behind the `write` scope: log an Activity, move a Deal to another Phase, add a Contact; each change lands in the audit log.

**Done when:** a Connected App with `write` makes each change and one with only `read` is refused.

### M27 — AI summaries

- Company summary and suggested next step with `claude-haiku-5-5`, up to 50 per Workspace per month, Admins can turn it off; Anthropic added to the list of services that handle data.

**Done when:** a summary appears on the Company Detail and the 51st in a month is refused politely.

### Later

- A BCC address per Workspace that logs emails as Activities (first check Resend can receive email).
- Gmail and Outlook sync, after 5 paying customers.

## Mobile (Exact)

Paused until billing ships (M22; issues labelled `deferred`). `/api/v1` gains a Workspace on every request before it resumes.

Native iOS and Android app built with [Exact](https://github.com/expo/exact) (pre-1.0, MIT; not Expo/React Native). App name "CRMS", bundle ID `pro.jkingz.crms` on both stores. Look comes from the design tokens ([design.md](design.md)). v1 is read-mostly: sign-in, Companies list with filters, company detail, Owner profile, Notifications. Create-company, CSV and the command palette stay web-only. No push and no over-the-air updates in v1 (`deploy.store.ios` = `"0"`). One Vercel deployment serves web and `/api/v1`. App lives in `mobile/` (decided after S0). Versions come from git tags (`EXACT_VERSION`); `EXACT_BUILD_NUMBER` is a counter raised on every upload. Builds run locally first; store uploads are manual.

### S0 — Spike (scratch checkout, parallel to M7/M8)

- One Contract screen of the Companies list from hardcoded data, on the iOS simulator and an Android emulator.
- Fetch one JSON endpoint from CRMS.
- One signed TestFlight build and one Play Internal Testing build (proves the manual upload path).
- Note whether push works on iOS and Android.

**Done when:** all of the above run, or a written reason to drop Exact exists.

### M9 — API

- `/api/v1` JSON routes on the same `features/` functions the pages call; bearer-token sign-in at `/api/v1/auth`. Needs M8.

**Done when:** every v1 screen's data is available as JSON and a signed-out request gets 401.

### M10 — App shell and Companies list

- `mobile/` scaffold, sign-in (token in Keychain / encrypted storage), Companies list and filters.

**Done when:** the list matches the web app at 390 wide on both platforms.

### M11 — Detail and Notifications

- Company detail, Owner profile, Notifications list (fetched on open).

**Done when:** each screen matches the web app at 390 wide on both platforms.

### M12 — Test builds

- Documented local release script; tags and build numbers; TestFlight and Play Internal Testing.

**Done when:** a tagged build installs from both internal tracks.

### M13 — Store release

- Checklist: privacy policy URL (on `jkingz.pro`), icons, screenshots, age rating, data-safety form; review submission. First-time walkthrough with the user.

**Done when:** the app is live on both stores.
