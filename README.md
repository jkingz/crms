# CRMS

[![CI](https://github.com/jkingz/crms/actions/workflows/ci.yml/badge.svg)](https://github.com/jkingz/crms/actions/workflows/ci.yml)

A sales CRM where account executives track the Companies they sell to: filter and sort a pipeline, open a Company's detail, jump anywhere with a command palette. Written in Rust on [Topcoat](https://github.com/tokio-rs/topcoat) 0.12, server-rendered with a small browser runtime.

CRMS is a rebuild of **crmx** (Next.js, kept beside this repo at `../crmx`). It reproduces crmx's look and nothing else: no React, Radix or zustand code is ported.

## Status

**Milestone M0 (setup) is in progress.** The app builds, serves `/` and `/healthz`, and ships as a Docker image, but `/` is still Topcoat's starter page. None of crmx's screens exist yet.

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
| Styling | Tailwind CSS v4 through Topcoat's `tailwind` feature; tokens copied from crmx |
| Overlays | Native `<dialog>` and `popover`, animated with CSS |
| Data | Built-in sample data held in memory (resets on restart) until M8 |
| Hosting | Docker on Render, deployed on every merge to `main` |

## Quick start

Requires Rust stable (pinned by `rust-toolchain.toml`).

```sh
cargo install topcoat-cli cargo-nextest
git config core.hooksPath .githooks   # once per clone
topcoat dev                           # http://127.0.0.1:3000, rebuilds on save
```

The first build downloads the Tailwind CLI (version pinned by Topcoat).

### Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `HOST` | `127.0.0.1` | Bind address (the Docker image sets `0.0.0.0`) |
| `PORT` | `3000` | Listen port (the Docker image sets `10000`) |

There are no secrets or database settings yet.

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
| `styles.css` | Tailwind input and design tokens (from crmx's `app/globals.css`) |
| `docs/` | Implementation plan, ADRs, issue-tracker conventions |
| `GLOSSARY.md` | The domain vocabulary: Company, Segment, Stage, Owner and the rest |

## Docker and deploy

```sh
docker build -t crms .
docker run --rm -p 3000:10000 crms     # http://127.0.0.1:3000
```

The image builds the release binary, runs `topcoat asset bundle --release`, and serves from a slim Debian base. `render.yaml` describes the Render service (health check `/healthz`, auto-deploy from `main`). Until M8 all data lives in memory, so every restart or free-plan sleep resets it.

## Contributing

Read [AGENTS.md](AGENTS.md) first: working rules, the skill for each stage, and the checks. In short:

- Use the words in [GLOSSARY.md](GLOSSARY.md) in code, UI copy and docs.
- Decisions are recorded in [docs/adr/](docs/adr/); reversing one needs a new ADR.
- Work is tracked in [GitHub Issues](https://github.com/jkingz/crms/issues), one branch and one PR per issue.
- Each UI milestone ends with crmx and CRMS screenshotted side by side at 1440 and 390 px wide.

## License

No license has been chosen yet. All rights reserved until one is added.
