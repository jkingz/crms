<div align="center">

# CRMS

**A fast, server-rendered sales CRM for account executives, written in Rust.**

Track the Companies you sell to, run the pipeline from a Deals Board, forecast the quarter, and jump anywhere with ⌘K.

[![CI](https://github.com/jkingz/crms/actions/workflows/ci.yml/badge.svg)](https://github.com/jkingz/crms/actions/workflows/ci.yml)
![Rust 2024](https://img.shields.io/badge/rust-2024_edition-000?logo=rust)
![Topcoat 0.12](https://img.shields.io/badge/topcoat-0.12-4124fb)
![Postgres 17](https://img.shields.io/badge/postgres-17-336791?logo=postgresql&logoColor=white)

<img src="docs/media/tour.gif" alt="Opening a Company's detail sheet from the companies table, closing it, then finding Disney with the command palette" width="900">

</div>

## Contents

- [Features](#features)
- [Status and roadmap](#status-and-roadmap)
- [AI workflows](#ai-workflows)
- [Architecture](#architecture)
- [Quick start](#quick-start)
- [Configuration](#configuration)
- [Development](#development)
- [JSON API](#json-api)
- [Security and privacy](#security-and-privacy)
- [Deploy](#deploy)
- [Contributing](#contributing)
- [License](#license)

## Features

| | |
| --- | --- |
| <img src="docs/media/companies.png" alt="Companies table with Segment and Stage Tags, Owners, Pipeline Value, Win Probability and Activity Trend" width="440"> | **Companies table.** Sort by five keys; filter by Owner, Team, Segment, Stage and Activity Window. Every filter lives in the URL, so a view is a link you can share (ADR 0001). Export the filtered rows, or only the ticked ones, as CSV. |
| <img src="docs/media/company-detail.png" alt="Company Detail sheet for LVMH with Score Cards and Pipeline Health" width="440"> | **Company Detail.** A sheet over the table with the account summary, Pipeline Health per Phase, activity trend and Score Cards. Esc and the back button close it. |
| <img src="docs/media/deals-board.png" alt="Deals Board with one column per Phase" width="440"> | **Deals Board.** One column per Phase (Discovery, Evaluation, Procurement, Won, Lost), and the Deals add up to the table's Open Deals and Pipeline Value. |
| <img src="docs/media/forecast.png" alt="Forecast table per Owner for one quarter" width="440"> | **Forecast.** Open, Weighted and Won per Owner for the Deals closing in a quarter. |
| <img src="docs/media/command-palette.png" alt="Command palette filtering Company names" width="440"> | **Command palette.** ⌘K / Ctrl+K finds any Company and opens it. |
| <img src="docs/media/mobile-companies.png" alt="Companies table at 390 pixels wide" width="200"> | **Works at 390 px.** Every screen is checked at 1440 and 390 wide against [docs/design.md](docs/design.md): filters move into a sheet, the Deals Board scrolls sideways. |

Also: Contacts and Activities pages, Notifications with unread counts, New Company with logo upload, editing and deleting a Company, adding a Deal and moving it between Phases, adding and editing Contacts, logging Activities, light and dark themes, email and password sign-in, email verification, password reset by email, a Members page where an Admin invites people by email and removes Members (their Companies and Deals pass to that Admin), a sidebar switcher for a User in more than one Workspace, and a one-click read-only demo from the landing page.

<details>
<summary>Landing page</summary>

<img src="docs/media/landing.png" alt="CRMS landing page: the headline &quot;The whole pipeline in one quiet table&quot; over a live preview of the Companies table" width="900">

</details>

The words used here (Company, Owner, Segment, Stage, Deal, Phase, Activity Window and the rest) are defined in [GLOSSARY.md](GLOSSARY.md).

## Status and roadmap

The web app (M0–M8, M14–M18) is built. Next, CRMS becomes a paid SaaS for small B2B sales teams in the Philippines, the EU and the US: separate Workspaces per team, billing, compliance, an MCP endpoint so customers can connect Claude and other assistants to their Workspace, and in-product automation (Reminders, Rules, AI summaries). Next up is M28, an AI call intake: a voice agent's calls become Activities through an LLM, with retries, an alert when writes stop, a Slack or Discord post and an MCP endpoint. The public demo stays as it is.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/roadmap-dark.svg">
  <img src="docs/media/roadmap.svg" alt="Roadmap: every milestone of the implementation plan in build order, with how many of its GitHub Milestone's issues are closed and a dot on the next one; the Mobile milestones are paused" width="900">
</picture>

Each milestone and its "done when" is in [docs/implementation-plan.md](docs/implementation-plan.md); decisions are in [docs/adr/](docs/adr/); progress is tracked in [GitHub Issues](https://github.com/jkingz/crms/issues).

Nobody edits the roadmap. `src/roadmap.rs` draws it from the plan's `### M<n> — Title` headings and each GitHub Milestone's open and closed issues (M0–M18 shipped before Milestones and show as done; a section that says "Paused until" shows as paused). When an issue closes or reopens, a Milestone changes, or `main` moves, [.github/workflows/roadmap.yml](.github/workflows/roadmap.yml) fetches the Milestones into `docs/media/roadmap-milestones.json`, redraws the SVGs and opens or updates one `chore: refresh diagrams` PR (branch `bot/refresh-diagrams`) to merge; it never pushes to `main`, and opens nothing when the roadmap is unchanged. On a PR, the same workflow fails when the plan has a milestone with no GitHub Milestone: create one titled `M<n> — <title>`. Rebuild locally the same way: run the workflow's "Fetch Milestones" command, then `UPDATE_DIAGRAMS=1 cargo nextest run roadmap`.

## AI workflows

M28 ([in the plan](docs/implementation-plan.md#m28--ai-call-intake)): a voice agent's phone Calls become Activities in CRMS. All five steps are built.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/ai-call-intake-dark.svg">
  <img src="docs/media/ai-call-intake.svg" alt="AI call intake: a voice agent sends each Call to a signed webhook; the intake saves it raw, an LLM turns it into a Call Activity and a Contact in CRMS, and a processed Call posts to Slack or Discord. Failed Calls retry and can be replayed, an alert fires when none are processed for 2 hours, and Claude Desktop reads and logs Activities over /mcp with a bearer token" width="900">
</picture>

1. **Intake.** The voice agent posts each Inbound Call to `POST /api/v1/intake/calls`, signed with `INTAKE_SECRET` (see [JSON API](#json-api)). It is saved raw as `received` before anything else runs, so a Call is never lost, and Members of the Workspace named by `INTAKE_WORKSPACE_ID` see it at `/intake` (#152).
2. **LLM.** Right after a Call is saved, an LLM (Gemini by default, through its OpenAI-compatible endpoint; `LLM_BASE_URL` and `LLM_MODEL` switch to Groq, OpenAI or Claude) reads the transcript and answers with the Company, the topic, the caller, a summary and the next step. CRMS checks the answer, then logs a Call Activity on that Company and adds the caller as a Contact if new, in one transaction, and marks the Call `processed`. A non-JSON or incomplete answer, an unknown Company, a timeout (30 s) or a missing key marks it `failed`, with the reason on `/intake`, and writes nothing (#153). The Workspace's Company names and ids and the transcript are sent to the LLM provider.
3. **Recovery.** A failed Call is due again 15 minutes after its first attempt, then 1, 4 and 16 hours after each next one; after 5 attempts it stays `failed`. `GET /api/v1/intake/retry` retries the ones that are due. Vercel cron calls it once a day (`vercel.json`), the most the Hobby plan allows: a more frequent schedule there fails the deploy, so on Hobby retries run daily whatever the backoff. `/intake` shows each Call's attempts and last error, and **Replay** runs a failed one again now, past the limit too. A Call is never logged twice (#154). The same route then checks for a stall: when a Call has waited 2 hours and none has been processed since it arrived, the Workspace's Members get one Notification linking to `/intake`, removed as soon as a Call is processed (#155). On Hobby that check is daily too; for an alert within the hour, have another scheduler call the route hourly.
4. **Notify.** With `CHAT_WEBHOOK_URL` set to a Slack or Discord incoming webhook, each processed Call posts one line there: the Company, the Contact, the next step and a link to the Company. A failed post is logged and not sent again; the Call stays `processed` (#156).
5. **MCP.** Claude Desktop and other assistants use `/mcp` with an API bearer token to search Companies, get a Company, list Activities and log an Activity (#157, see [Connect an AI assistant](#connect-an-ai-assistant)).

### Demo the AI call intake

`scripts/demo-intake.sh` runs the whole thing on your machine, with its own `crms_demo` database and made-up callers.

**Set up once**

1. Install what [Quick start](#quick-start) requires: Rust, Node, Postgres and `cargo install topcoat-cli`. The script creates its own database, so skip `createdb`.
2. Get an LLM API key. The default is Gemini, which has a free tier: create a key in [Google AI Studio](https://aistudio.google.com/apikey). For another provider, also set `LLM_BASE_URL` and `LLM_MODEL` ([Configuration](#configuration)).
3. Optional: create a Slack or Discord incoming webhook, so each processed Call posts to that channel.

**Before each demo**

```sh
brew services start postgresql@17            # or start your Postgres another way
export LLM_API_KEY=<your key>                # or put it in .env, which git ignores
export CHAT_WEBHOOK_URL=<your webhook URL>   # optional
scripts/demo-intake.sh start                 # builds, runs on port 3000, prints the sign-in details
```

Port 3000 must be free. Run through the steps once before a client sees them: the LLM words each summary differently.

**Show it**

| Step | Run | Show |
| --- | --- | --- |
| Before the client joins | `scripts/demo-intake.sh start` | Sign in with the email and password it prints |
| 1. It works | `scripts/demo-intake.sh call 1` | `/intake`: the Call is Processed with a summary. Open Acme Rockets for the new Activity and Contact |
| 2. It breaks | `scripts/demo-intake.sh break`, then `call 2` | `/intake`: the Call is saved but Failed, with the reason. Nothing is lost |
| 3. It tells you | `scripts/demo-intake.sh alert` | Reload: the bell has the alert. This moves the Calls 3 hours back instead of waiting |
| 4. It recovers | `scripts/demo-intake.sh fix`, then click **Replay** on `/intake` | The Call is Processed, its Activity is on Harbor Logistics, and the alert is gone |
| Afterwards | `scripts/demo-intake.sh reset` | Deletes the demo database (`stop` keeps it) |

`call 3` is a caller from no known Company: it fails with that reason instead of being logged on the wrong one. To send a sample Call to a deployed CRMS, run `INTAKE_SECRET=... scripts/demo-intake.sh call 1 https://your-crms`; its intake Workspace needs the Company the caller names.

## Architecture

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/architecture-dark.svg">
  <img src="docs/media/architecture.svg" alt="Architecture: the browser, UptimeRobot and the voice agent reach src/app in the crms binary on Vercel; src/app calls src/features, which talks to Neon Postgres through sqlx, sends email through Resend, asks Gemini to read Inbound Calls and posts each processed one to Slack or Discord; Vercel deploys every merge to main after GitHub Actions checks" width="900">
</picture>

A test draws it (`src/architecture.rs`), and its outside services come from `.env.example`: a variable for a new service fails CI until the diagram knows it and is rebuilt with `UPDATE_DIAGRAMS=1 cargo nextest run architecture`. The SaaS plan (M19–M27) is in [docs/implementation-plan.md](docs/implementation-plan.md).

One Rust binary serves everything. Pages are rendered on the server by [Topcoat](https://github.com/tokio-rs/topcoat), and a small browser runtime reruns them when a signal changes, so page state lives in the URL (ADR 0001) and there is no client-side framework.

- **`src/app/`**: routes, layouts and pages. It calls `src/features/`.
- **`src/features/`**: the data and rules for each feature. It never imports from `app` (checked: `grep -rn "crate::app" src/features` finds nothing). The most connected types are `Filters` and `Company` in `features/companies.rs`; `features/db.rs` holds the connection pool.
- **`migrations/`**: SQL embedded in the binary and run at startup.

The database schema, drawn by a test from the migrated database (`src/erd.rs`):

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/media/erd-dark.svg">
  <img src="docs/media/erd.svg" alt="Entity-relationship diagram of the Postgres tables: users and workspaces joined by memberships; sessions reference a user and the workspace they look at; companies reference their workspace; deals, contacts, activities and notifications belong to a company (a notification about stalled intake has none); read_notifications records which each user has read" width="900">
</picture>

| Concern | Choice |
| --- | --- |
| Framework | Topcoat 0.12: module routing, `view!` macro, reactive signals in the browser |
| Styling | Tailwind CSS v4 through Topcoat's `tailwind` feature; tokens in `styles.css` ([docs/design.md](docs/design.md)) |
| Overlays | Native `<dialog>` and `popover`, animated with CSS; no JS UI library |
| Browser code | TypeScript in `assets/*.ts`, compiled by `build.rs` |
| Data | Neon Postgres through sqlx. Each Workspace's Companies, Owners, Deals, Contacts, Activities and Notifications are read from it on every request, and which Notifications are read is kept per User; the built-in data, compiled in, only seeds the Demo Workspace at startup (its avatar and logo files, the Score Cards and the fixed demo date are still compiled in), so more than one instance can serve ([ADR 0005](docs/adr/0005-workspaces-keep-each-teams-data-apart.md)) |
| Auth | Email and password (Argon2id), cookie sessions storing only a SHA-256 of the token |
| Email | Resend's HTTP API (`features/email.rs`) |
| LLM | Gemini's OpenAI-compatible API by default (`features/llm.rs`), reading Inbound Call transcripts |
| Hosting | Docker container on Vercel, deployed on every merge to `main` |

## Quick start

Requires Rust stable (pinned by `rust-toolchain.toml`), Node (`build.rs` runs `npx tsc` on `assets/*.ts`) and a Postgres server (any recent version; CI uses 17).

```sh
cargo install topcoat-cli cargo-nextest
git config core.hooksPath .githooks          # once per clone
cp .env.example .env                         # then edit if your Postgres isn't on localhost
set -a && . ./.env && set +a                 # load it into this shell
createdb crms                                # once; the app runs its migrations at startup
topcoat dev                                  # http://127.0.0.1:3000, rebuilds on save
```

Open the landing page and click the demo button to look around as the read-only Demo User, or sign up: signing up creates your own Workspace, with you as its Admin. The first build downloads the Tailwind CLI (version pinned by Topcoat).

## Configuration

Every variable the code reads is listed in [`.env.example`](.env.example); CI fails if one is missing (`scripts/check-env-example.sh`).

| Variable | Default | Purpose |
| --- | --- | --- |
| `DATABASE_URL` | none, required | Postgres connection string. Tests use it too: each `#[sqlx::test]` creates its own database on that server, so the user needs `CREATEDB`. On Vercel it's Neon's direct (non-pooled) connection string, set in the project's Environment Variables |
| `HOST` | `127.0.0.1` | Bind address (the Docker image sets `0.0.0.0`) |
| `PORT` | `3000` | Listen port (the Docker image sets `10000`) |
| `CLIENT_IP_HEADER` | unset (the connection's address) | Header the nearest proxy sets to the client's IP, read for sign-in, sign-up and demo rate limits. On Vercel use `x-real-ip`, which Vercel overwrites with the visitor's IP so it can't be spoofed. Wrong or missing, every visitor shares one limit |
| `PUBLIC_URL` | `RENDER_EXTERNAL_URL`, else `http://localhost:3000` | Base URL for absolute links in link previews and emails |
| `RENDER_EXTERNAL_URL` | unset | Fallback for `PUBLIC_URL`, set by Render only; on Vercel set `PUBLIC_URL` |
| `RESEND_API_KEY` | unset | [Resend](https://resend.com) API key (secret) for the emails that verify a new User's address and reset a password. Unset, `topcoat dev` prints each email, with its link, to the console; a release build sends none and logs it |
| `EMAIL_FROM` | `CRMS <onboarding@resend.dev>` | Sender of those emails, on a domain verified in Resend. The default reaches only the Resend account's own address |
| `INTAKE_SECRET` | unset | Shared secret (secret) a voice agent signs each Inbound Call with. Set it and `INTAKE_WORKSPACE_ID` together; with either unset, the intake webhook answers 404 and `/intake` isn't shown |
| `INTAKE_WORKSPACE_ID` | unset | Id of the Workspace Inbound Calls go into (`select id, name from workspaces`); its Members see `/intake` |
| `LLM_API_KEY` | unset | API key (secret) for the LLM that reads Inbound Calls. Unset, Calls are saved but marked `failed` |
| `LLM_BASE_URL` | `https://generativelanguage.googleapis.com/v1beta/openai` | OpenAI-compatible endpoint the LLM is called at (`/chat/completions` is added) |
| `LLM_MODEL` | `gemini-3.5-flash-lite` | Model name sent to that endpoint |
| `CRON_SECRET` | unset | Secret a scheduler sends to retry failed Inbound Calls and check for a stall; Vercel cron sends it by itself. Unset, `/api/v1/intake/retry` answers 404, nothing retries and no alert is raised |
| `CHAT_WEBHOOK_URL` | unset | Slack or Discord incoming webhook URL (secret) each processed Inbound Call posts a line to. Unset, nothing is posted |
| `UPDATE_DIAGRAMS` | unset | Tests only: `1` rewrites `docs/media/erd*.svg` and `docs/media/architecture*.svg` instead of failing when they're stale |

## Development

### Checks

The same chain CI runs:

```sh
sh scripts/check-env-example.sh && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run --no-tests=pass && cargo build --release && topcoat asset bundle --release
```

CI also runs `cargo audit`, and on pull requests `scripts/check-readme-touched.sh`: a PR that changes `.env.example`, `Dockerfile`, `rust-toolchain.toml` or `.githooks/` must update this README.

A PR that changes `migrations/` rebuilds the ERD above with `UPDATE_DIAGRAMS=1 cargo nextest run erd` and commits `docs/media/erd*.svg`; otherwise the `erd` test fails. A PR that adds an outside service to `.env.example` adds it to `SERVICES` in `src/architecture.rs`, rebuilds with `UPDATE_DIAGRAMS=1 cargo nextest run architecture` and commits `docs/media/architecture*.svg`.

Clippy rules live in `[lints.clippy]` in `Cargo.toml`: no `unwrap()`/`expect()` outside tests unless an `#[expect(..., reason = "...")]` says why it can't fail.

### Git hooks

`.githooks/pre-commit` refuses staged secrets (`.env*` except `.env.example`) and unformatted Rust. `.githooks/commit-msg` requires [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<scope>): <summary> (#issue)`, 72 characters or fewer, no trailing period.

### Project layout

| Path | Contents |
| --- | --- |
| `src/app.rs`, `src/app/` | Routes: the router, layouts, pages, `/api/v1`, `/mcp`, sign-in, rate limits, security headers |
| `src/features.rs`, `src/features/` | Each feature's data and rules: companies, deals, contacts, activities, notifications, users, db |
| `src/icons.rs` | Hand-written SVG icons as `IconData` |
| `assets/*.ts` | Browser scripts, TypeScript only. `build.rs` writes the git-ignored `.js` beside each |
| `migrations/` | SQL migrations, embedded in the binary and run at startup. A merged migration is never edited |
| `src/erd.rs` | Test that draws `docs/media/erd*.svg` from the migrated schema |
| `src/architecture.rs` | Test that draws `docs/media/architecture*.svg`, its outside services from `.env.example` |
| `styles.css` | Tailwind input and design tokens (see docs/design.md) |
| `scripts/` | CI checks for `.env.example` and README, and the AI call intake demo |
| `docs/` | Implementation plan, design, ADRs, issue-tracker conventions; `docs/media/` holds this README's images |
| `GLOSSARY.md` | The domain vocabulary |

## JSON API

`/api/v1` serves the same `features/` functions as the pages, for the (paused) mobile app. Trade an email and password for a bearer token, then send `Authorization: Bearer <token>`; a token ends when idle or 30 days after it was issued.

| Method | Path | Returns |
| --- | --- | --- |
| `POST` | `/api/v1/auth` | `{ "token": "..." }`; a wrong email or password gets 401 |
| `GET` | `/api/v1/companies` | Companies, with the same filters as the table |
| `GET` | `/api/v1/companies/{id}` | One Company with its detail |
| `GET` | `/api/v1/owners/{name}` | An Owner Profile |
| `GET` | `/api/v1/notifications` | Notifications and the unread count |
| `POST` | `/api/v1/notifications/{id}/read` | Marks one read |
| `POST` | `/api/v1/notifications/read` | Marks all read |
| `POST` | `/api/v1/intake/calls` | Saves the JSON body as an Inbound Call and answers 202. No bearer token: send `X-Signature-256: sha256=<hex HMAC-SHA256 of the body keyed by INTAKE_SECRET>`; a bad or missing signature gets 401 and stores nothing, a body that isn't JSON gets 400 |
| `GET` | `/api/v1/intake/retry` | Retries the failed Inbound Calls that are due, raises a Notification if none has been processed for 2 hours, and answers 204. For a scheduler: send `Authorization: Bearer <CRON_SECRET>`, else 401 |

### Connect an AI assistant

`POST /mcp` is a streamable HTTP [MCP](https://modelcontextprotocol.io) endpoint. It takes the same bearer token, and its tools reach only that User's Workspace:

| Tool | Does |
| --- | --- |
| `search_companies` | Finds Companies by name, or lists them all |
| `get_company` | One Company with its detail |
| `list_activities` | The 50 newest Activities, for one Company or all |
| `log_activity` | Logs a Call, Email, Meeting or Note; refused for the Demo User |

Get a token with `POST /api/v1/auth`. It can read and write as you, so keep it as secret as your password; resetting your password ends it.

**Claude Desktop** connects through the [`mcp-remote`](https://github.com/geelen/mcp-remote) bridge (needs Node). In `claude_desktop_config.json` (Settings → Developer → Edit Config), then restart Claude Desktop:

```json
{
  "mcpServers": {
    "crms": {
      "command": "npx",
      "args": ["-y", "mcp-remote", "https://<your CRMS>/mcp", "--header", "Authorization:${CRMS_AUTH}"],
      "env": { "CRMS_AUTH": "Bearer <token>" }
    }
  }
}
```

**Claude Code:** `claude mcp add --transport http crms https://<your CRMS>/mcp --header "Authorization: Bearer <token>"`

Signing in from the assistant instead of pasting a token (OAuth) is planned for M23 ([ADR 0008](docs/adr/0008-mcp-uses-api-tokens-until-oauth.md), [ADR 0007](docs/adr/0007-crms-is-its-own-oauth-server-for-mcp.md)).

## Security and privacy

- Passwords hashed with Argon2id; session and API tokens stored only as SHA-256 hashes, ending 30 days after sign-in at the latest.
- A new User verifies their email with a link that works once and expires in 24 hours, stored only as a SHA-256 hash.
- A forgotten password is reset with an emailed link that works once and expires in 1 hour, stored the same way. Asking for one answers the same whether or not the email has a User, and using it ends their other sessions.
- An invite link works once and expires in 7 days, stored only as a SHA-256 hash. Only a verified Admin can send one.
- Rate limits on sign-in, sign-up, the demo button, new verify and reset links, and invites.
- Content-Security-Policy, HSTS and a strict referrer policy on every response, errors included (`src/app/security_headers.rs`).
- No analytics, advertising or third-party scripts; the only cookies are the session, the theme and the sidebar state ([/privacy](src/app/legal.rs)).
- `cargo audit` on every CI run; secrets never enter git (pre-commit hook, `.gitignore`).

The SaaS compliance work (export and deletion, audit log, DPA, privacy notice for the Philippine Data Privacy Act, GDPR and US law) is milestone M21 in the [plan](docs/implementation-plan.md). Found a vulnerability? Email the contact address on the [/privacy](src/app/legal.rs) page rather than opening a public issue.

## Deploy

```sh
docker build -t crms .
docker run --rm -p 3000:10000 -e DATABASE_URL=postgres://host.docker.internal/crms crms   # http://127.0.0.1:3000
```

The image builds the release binary, runs `topcoat asset bundle --release`, and serves from a slim Debian base. Production is the `crms` project on Vercel (Container preset, so Vercel builds the `Dockerfile`; region `iad1`), live at https://crms-swart.vercel.app and deployed on every merge to `main`. Other branches get no preview deploy (`vercel.json`): previews have no `DATABASE_URL`, and the Hobby plan builds one deploy at a time. Its variables are set in the Vercel project, not in git: `DATABASE_URL` (Neon, ADR 0002), `PORT`, `CLIENT_IP_HEADER`, `PUBLIC_URL`, for email `RESEND_API_KEY` and `EMAIL_FROM`, and for the AI call intake `INTAKE_SECRET`, `INTAKE_WORKSPACE_ID`, `LLM_API_KEY`, `CRON_SECRET` and `CHAT_WEBHOOK_URL`. An UptimeRobot monitor watches `/healthz`.

## Contributing

Read [AGENTS.md](AGENTS.md) first: working rules, the skill for each stage, and the checks. In short:

- Use the words in [GLOSSARY.md](GLOSSARY.md) in code, UI copy and docs.
- Decisions are recorded in [docs/adr/](docs/adr/); reversing one needs a new ADR.
- One issue, one branch, one PR, merged with a merge commit.
- A PR shows the failing then passing test or command output. One that adds a screen or changes a layout also carries a before/after screenshot at 1440 wide (and 390, if the phone layout changes), in a `ui-evidence` artifact on its Artifacts tab.
- A PR that changes setup, configuration or deploy updates this README.

## License

No license has been chosen yet. All rights reserved until one is added.
