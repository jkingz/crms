# CRMS

Sales CRM where account executives track the Companies they sell to. Rust on Topcoat 0.12; see [docs/implementation-plan.md](docs/implementation-plan.md) for where it stands and [README.md](README.md) for setup.

## Rules

1. **Be concise.** State the change, the result, and the one thing you need from me.
2. **No "done" without a command.** Name the command run and what it printed. Untested = "not verified".
3. **Scope is the request.** A nearby problem is one line in the reply, never in the diff.
4. **Delete unused, but prove it.** Grep callers first; say what you removed and how you checked.
5. **End clean.** No orphaned dev server, database or background job.
6. **Secrets stay secret.** Reference by name, never value. `.env*` never enters git.
7. **Git actions need my go-ahead.** Commit, push, PR or merge only when asked. No `--no-verify`, no force-push to a shared branch.
8. **Unknowns are labelled, not invented.** Once code exists it is the truth; when a doc disagrees, fix the doc.
9. **README stays current.** A change to setup, configuration, env vars, routes users see, features or deploy updates README.md in the same PR. CI fails a PR that changes `.env.example`, `Dockerfile`, `rust-toolchain.toml` or `.githooks/` without touching README.md (`scripts/check-readme-touched.sh`).
10. **Every env var is in `.env.example`.** Placeholders only, each with a comment saying what it does and whether it's required. CI fails when the code reads one that isn't listed (`scripts/check-env-example.sh`).
11. **Evidence, sized to the change.** Every PR body shows the failing then passing test or command output. Only a PR that adds a screen or changes a screen's layout also carries screenshots, to keep token use down: one before/after pair at 1440 wide, plus a 390 pair only when the phone layout changes. Copy, state and logic changes need none, and no GIFs unless I ask. They go in a `ui-evidence` artifact on the PR's Artifacts tab, linked from the body. How: git-workflow skill §Media.

Coding mode: Ponytail (full), the smallest complete change; known limits get a `shortcut:` comment.

Rust: the `rust-best-practices` skill applies where it doesn't conflict with Ponytail. `[lints.clippy]` in Cargo.toml enforces its rules, so CI fails on them: no `unwrap()`/`expect()` outside tests unless `#[expect(clippy::expect_used, reason = "...")]` says why it can't fail, and `#[expect(..., reason)]` instead of `#[allow]`. Not adopted: `clippy::pedantic` as a whole, one assertion per test, `thiserror`/`anyhow`, `deny(missing_docs)`, and `TODO(#n)` (use `shortcut:`).

## Workflow

| Stage | Skill |
| --- | --- |
| Stress-test an idea | `/grilling` |
| Tickets | `/to-tickets` (from the implementation plan or a spec) → GitHub issues |
| Triage | `/triage` |
| Domain terms and decisions | `/domain-modeling` → `GLOSSARY.md`, `docs/adr/` |
| Build | `/implement`, or `/tdd` for risky logic (sorting, filtering, Activity Window, CSV); Rust follows `/rust-best-practices` |
| Bug | `/diagnosing-bugs` |
| Review | `/code-review` (vs the plan, ADRs and `/rust-best-practices`), `/ponytail-review` (bloat, safety) |
| Branch, commit, push, PR, merge | `/git-workflow` |
| PR body | `/pr` |
| Watch a PR to ready | `/babysitting-a-pr` |
| Post on a PR or issue | `/leaving-pr-comment` |

**PR body.** An AI-written PR body starts with this note, before "Closes #n". Get `<login>` from `gh api user -q .login` when you open the PR (never hardcode it; plain link, no `@`):

```markdown
> [!NOTE]
> Written by Claude Code for the PR Author: [<img src="https://github.com/<login>.png?size=20" width="20" height="20" align="absmiddle" alt=""> <login>](https://github.com/<login>). Verify independently.
```

For another tool, change the tool name.

Project docs live in `docs/`, not the root.

## Status

GitHub is the single source of truth for progress: read it fresh, keep no status file.

- **Status line.** Every reply that touched an issue or PR ends with one line: `Status: #<issue> <title> → <branch / PR #, CI state> · next: #<n>`.
- **"Status" asked** (also "project status", "where did we leave off"). Gather it all fresh, then report these sections in this order:
  1. **Where you left off:** current branch, uncommitted changes (`git status --short`), the last 3 merged PRs (`gh pr list --state merged -L 3`) and when.
  2. **Milestone:** the first milestone in `docs/implementation-plan.md` whose "Done when" isn't met. List its bullets as done (struck through, or the issue is closed) or open (with its issue number), then its "Done when", then the milestones after it in one line.
  3. **Issues:** run `gh issue list --state open --json number,title,labels` and count each issue's open blockers (see `docs/agents/issue-tracker.md`). Group them as **in review** (open PRs, the issue each closes, CI state), **next up** (unblocked `ready-for-agent`, lowest number first), **blocked** (and by what), **needs you** (`ready-for-human`, `needs-info`).
  4. **Continue with:** one sentence naming the single next action.

## Agent skills

### Issue tracker

GitHub Issues in jkingz/crms, via the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

The default five: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.

## Checks

```bash
sh scripts/check-env-example.sh && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo nextest run --no-tests=pass && cargo build --release && topcoat asset bundle --release   # same chain as CI
```

A PR that changes `migrations/` rebuilds the ERD (`UPDATE_DIAGRAMS=1 cargo nextest run erd`) and commits `docs/media/erd*.svg`; the `erd` test fails otherwise. A PR that adds an outside service to `.env.example` adds it to `SERVICES` in `src/architecture.rs` and rebuilds the architecture diagram (`UPDATE_DIAGRAMS=1 cargo nextest run architecture`); the `architecture` test fails otherwise. The roadmap (`src/roadmap.rs`) is never edited by hand: `.github/workflows/roadmap.yml` redraws it from the plan's milestone headings and GitHub Milestones and opens a `chore: refresh diagrams` PR. A milestone added to `docs/implementation-plan.md` needs a GitHub Milestone titled `M<n> — <title>`, or that workflow fails the PR.

Tests need `DATABASE_URL` pointing at a Postgres server where the user can create databases: copy `.env.example` to `.env` and load it (README §Configuration).

## Where things are decided

- **Vocabulary:** [GLOSSARY.md](GLOSSARY.md). Use its terms in code, UI copy and docs; each term lists the words it replaces. When a concept is new or changes meaning, update the glossary before the code.
- **Build order:** [docs/implementation-plan.md](docs/implementation-plan.md), milestones M0–M8, each with a "done when".
- **Decisions:** [docs/adr/](docs/adr/). Reversing one takes a new ADR that supersedes it.
- **UI:** [docs/design.md](docs/design.md) describes the look (tokens, type, layout, motion, parts). New screens follow it and the screens already built. Each UI milestone ends with screenshots at 1440 and 390 wide, checked against it.
- **Browser code:** TypeScript only, in `assets/*.ts`. `build.rs` compiles it to the `.js` that `asset!` serves; that `.js` is git-ignored build output, never written or committed. Never add a `.js` file.
- **Styling:** use only class names generated from the tokens in `styles.css` (see docs/design.md); raw hex colours live in `styles.css` only. A Tailwind class with no matching token generates no CSS and fails silently.

## Before a new feature

Always start from a current `main`, never from the last feature branch:

```bash
git switch main && git pull origin main   # then check `git status --short` is clean and `git log -3 --oneline` shows the last merged PR
```

Then cut the branch. If `main` can't fast-forward or the tree isn't clean, stop and tell me.

## Cleanup after a feature is merged

**Remind me.** At the start of each new feature (after the pull above), and whenever a PR of mine merges, run the checks below and give me one line: `Cleanup due: <what>` or `Cleanup: nothing due`. Don't delete anything I haven't approved, except what step 1 lists as safe.

- `git worktree list`: any worktree whose branch is in `git branch --merged main` is stale.
- `git branch --merged main`: merged local branches still around.
- `du -sh target ../CRMS-*/target 2>/dev/null`: due when a `target/` passes 5 GB, or any worktree `target/` belongs to a stale worktree.
- `pgrep -fl "target/release/crms|topcoat dev|cargo"` and `lsof -i :3000`: leftover dev server or build from an earlier session (rule 5).


Feature work often happens in a git worktree beside this checkout (`../CRMS-<feature>`), and each worktree has its own multi-GB `target/`. When a feature branch has been merged into `main`:

1. If it was built in a worktree, check `git -C <worktree> status --short` is empty, then from this checkout run `git worktree remove <worktree>` and `git branch -d <branch>`. Removing the worktree deletes its `target/` too.
2. In this checkout, run `cargo sweep --time 7` (install once with `cargo install cargo-sweep`) to delete build files unused for 7 days. Don't run `cargo clean` unless asked: it forces a full rebuild.
3. Never remove a worktree with uncommitted changes, or one whose branch isn't merged (`git branch --merged main` must list it).
