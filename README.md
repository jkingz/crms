# CRMS

A sales CRM in Rust on [Topcoat](https://github.com/tokio-rs/topcoat) 0.12. It rebuilds the look of crmx (`../crmx`, Next.js) without porting its code. Rules and workflow: [AGENTS.md](AGENTS.md). Build order: [docs/implementation-plan.md](docs/implementation-plan.md).

## Setup

```sh
cargo install topcoat-cli cargo-nextest
git config core.hooksPath .githooks   # once per clone: secrets guard, rustfmt, Conventional Commits
topcoat dev                           # http://127.0.0.1:3000, rebuilds on save
```

The first build downloads the Tailwind CLI (v4, pinned by Topcoat).

## Layout

| Path | Contents |
| --- | --- |
| `src/app.rs`, `src/app/` | Routes: the router, layouts, pages (`/`, `/healthz`). |
| `src/features.rs`, `src/features/` | Each feature's data and rules (Companies, Notifications). Pages use features; features never import from `app`. |
| `src/icons.rs` | Hand-written SVG icons as `IconData`. |
| `styles.css` | Tailwind input and design tokens, copied from crmx's `app/globals.css`. |

## Deploy

Render builds the `Dockerfile` and deploys every merge to `main` (`render.yaml`). Data lives in memory until M8, so each restart resets it.
