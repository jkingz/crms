# CRMS

[![CI](https://github.com/jkingz/crms/actions/workflows/ci.yml/badge.svg)](https://github.com/jkingz/crms/actions/workflows/ci.yml)

A sales CRM where account executives track the Companies they sell to: filter and sort a pipeline, open a Company's detail, jump anywhere with a command palette. Written in Rust on [Topcoat](https://github.com/tokio-rs/topcoat) 0.12, server-rendered with a small browser runtime.

The look is described in [docs/design.md](docs/design.md). The app ships with demo Companies, Owners and Notifications compiled in.

## Status

Progress lives in [GitHub Issues](https://github.com/jkingz/crms/issues); the milestones are below.

| Milestone | Scope |
| --- | --- |
| M0 | Setup: design tokens, fonts, CI, Docker, first Render deploy |
| M1 | Sidebar and companies table |
| M2 | Sort, filters, CSV export |
| M3 | Company detail and Owner profile sheets |
| M4 | New-company dialog and logo upload |
| M5 | Command palette |
| M6 | Notifications |
| M7 | Mobile parity |
| M8 | Database and sign-in |

Details and "done when" criteria: [docs/implementation-plan.md](docs/implementation-plan.md).

## Stack

| Concern | Choice |
| --- | --- |
| Framework | Topcoat 0.12 (module routing, `view!` macro, reactive signals in the browser) |
| Styling | Tailwind CSS v4 through Topcoat's `tailwind` feature; tokens in `styles.css` ([docs/design.md](docs/design.md)) |
| Overlays | Native `<dialog>` and `popover`, animated with CSS |
| Data | Built-in sample data compiled in; added Companies and read Notifications in Neon Postgres via sqlx ([ADR 0002](docs/adr/0002-neon-postgres-stores-what-users-change.md)) |
| Hosting | Docker on Render, deployed on every merge to `main` |

## Quick start

Requires Rust stable (pinned by `rust-toolchain.toml`), Node (`build.rs` runs `npx tsc` on `assets/*.ts`) and a Postgres server (any recent version; CI uses 17).

```sh
cargo install topcoat-cli cargo-nextest
git config core.hooksPath .githooks   # once per clone
createdb crms                         # once; the app runs its migrations at startup
export DATABASE_URL=postgres://localhost/crms
topcoat dev                           # http://127.0.0.1:3000, rebuilds on save
```

The first build downloads the Tailwind CLI (version pinned by Topcoat).

### Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `HOST` | `127.0.0.1` | Bind address (the Docker image sets `0.0.0.0`) |
| `PORT` | `3000` | Listen port (the Docker image sets `10000`) |
| `DATABASE_URL` | none, required | Postgres connection string. Tests use it too: each `#[sqlx::test]` creates its own database on that server, so the user needs `CREATEDB`. On Render it's Neon's direct (non-pooled) connection string, set in the dashboard |
| `CLIENT_IP_HEADER` | unset (the connection's address) | Header the nearest proxy sets to the client's IP, read for sign-in, sign-up and demo rate limits. `render.yaml` sets `true-client-ip` (Cloudflare in front of Render; not confirmed in Render's docs). Wrong or missing, every visitor shares one limit |

### Checks

The same chain CI runs:

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run --no-tests=pass && cargo build --release && topcoat asset bundle --release
```
### Git hooks

`.githooks/pre-commit` refuses staged secrets (`.env*`) and unformatted Rust. `.githooks/commit-msg` requires [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<scope>): <summary> (#issue)`, 72 characters or fewer, no trailing period.

## Project layout

| Path | Contents |
| --- | --- |
| `src/app.rs`, `src/app/` | Routes: the router, layouts and pages (`/`, `/healthz`) |
| `src/features.rs`, `src/features/` | Each feature's data and rules. Pages use features; features never import from `app` |
| `src/icons.rs` | Hand-written SVG icons as `IconData` |
| `assets/*.ts` | Browser scripts, TypeScript only. `build.rs` runs `tsc` to write the git-ignored `.js` beside each, which pages load with `asset!` |
| `migrations/` | SQL migrations, embedded in the binary and run at startup. A merged migration is never edited |
| `styles.css` | Tailwind input and design tokens (see docs/design.md) |
| `docs/` | Implementation plan, ADRs, issue-tracker conventions |
| `GLOSSARY.md` | The domain vocabulary: Company, Segment, Stage, Owner and the rest |

## Docker and deploy

```sh
docker build -t crms .
docker run --rm -p 3000:10000 -e DATABASE_URL=postgres://host.docker.internal/crms crms   # http://127.0.0.1:3000
```

The image builds the release binary, runs `topcoat asset bundle --release`, and serves from a slim Debian base. `render.yaml` describes the Render service (health check `/healthz`, auto-deploy from `main`) with `DATABASE_URL` pointing at the Neon database; see ADR 0002.

## Contributing

Read [AGENTS.md](AGENTS.md) first: working rules, the skill for each stage, and the checks. In short:

- Use the words in [GLOSSARY.md](GLOSSARY.md) in code, UI copy and docs.
- Decisions are recorded in [docs/adr/](docs/adr/); reversing one needs a new ADR.
- Work is tracked in [GitHub Issues](https://github.com/jkingz/crms/issues), one branch and one PR per issue.
- Each UI milestone ends with screenshots at 1440 and 390 px wide, checked against [docs/design.md](docs/design.md).

## License

No license has been chosen yet. All rights reserved until one is added.
