---
name: git-workflow
description: Branch, commit, push and PR conventions for this repo. Use when the user asks to commit, push, open or update a PR, merge, or asks how git is done here.
---

# Git workflow

AGENTS.md rule 7 comes first: commit, push, PR or merge only when the user asks in this conversation. One go-ahead covers the action named, not the next one.

Three hooks enforce part of this. `.githooks/pre-commit` refuses staged secrets and unformatted Rust, and `.githooks/commit-msg` refuses a subject that isn't Conventional Commits (both need `git config core.hooksPath .githooks`, README §Setup). `.claude/hooks/block-dangerous-git.sh` stops the agent from running `--no-verify`, force-push, push to `main`, `reset --hard`, `clean -f`, `branch -D`, `checkout .`/`restore .` and `git add -A`/`.`. A block means: ask the user to run it, don't work around it.

## Branch

- One branch per issue, cut from an up-to-date `main`: `git switch main && git pull && git switch -c <type>/<slug>`.
- `<type>` is the commit type of the main change (below); `<slug>` is the issue in a few kebab-case words: `feat/sign-in`, `fix/compose-db-volume`, `docs/plan-m0`.

## Commit

- **Before `git add`:** run `git status --short`. Stage files by name, never `git add -A`. Nothing from `.env*`, `.claude/settings.local.json` or `target/`.
- **One logical change per commit.** Unrelated fixes go in their own commit, or their own issue (AGENTS.md rule 3).
- **Subject:** [Conventional Commits](https://www.conventionalcommits.org/): `<type>(<scope>): <summary> (#<issue>)`, no trailing period, ≤ 72 chars. The summary says what is now true, in GLOSSARY.md terms (capitalised terms stay capitalised): `feat(companies): sort the companies table by Pipeline Value (#12)`.
  - **Type:** `feat` (a user-visible capability), `fix` (a defect), `docs`, `test`, `refactor` (no behaviour change), `perf`, `build` (Cargo, Docker, deps), `ci`, `chore` (tooling, `.claude/`).
  - **Scope:** optional, one lower-case area: `shell`, `companies`, `detail`, `profile`, `palette`, `notifications`, `db`, `auth`, `deploy`.
  - **Breaking:** `!` after the type (`feat(db)!: ...`) plus a `BREAKING CHANGE:` footer, e.g. a migration that rewrites existing data.
  - Omit `(#<issue>)` only for work with no issue.
- **Body:** why the change exists, then the defect or gap it closes, so `git log` alone explains it. A short bullet list of the moving parts is fine when there are several.
- **Trailer:** end with the `Co-Authored-By` line the session gives.
- **Migrations:** a merged file in `migrations/` is never edited. Schema change = new numbered file + rebuilt ERD (`UPDATE_DIAGRAMS=1 cargo nextest run erd`, commits `docs/media/erd*.svg`), same commit.
- Never `--no-verify`, never `--no-gpg-sign`.

Write the message with a heredoc:

```bash
git commit -F - <<'EOF'
feat(auth): lock an email after repeated failed sign-ins (#23)

<why, and what was wrong before>

Co-Authored-By: ...
EOF
```

## Before push

1. `git fetch && git merge origin/main` (merge, don't rebase: history keeps "Merge remote-tracking branch 'origin/main' into <branch>" commits). Resolve conflicts, re-run checks.
2. Run the AGENTS.md **Checks** chain. It must print no errors. Say which ran and what they printed; any you skipped are "not verified".
3. `git push -u origin <type>/<slug>`. Force-push only on your own unshared branch, and only `--force-with-lease`. Never to `main`.

## Pull request

- **Title:** the main commit's subject without the `(#n)`, still in Conventional Commits form: `feat(auth): sign up a new Company and its first HR admin`.
- **Body:** first line `Closes #<issue>.`, then the `/pr` template (Summary, Evidence, Merge Danger). Evidence names each command run and its result, and for a new screen or layout change links its `ui-evidence` artifact (§Media), even where `/pr` asks for more. Add a **Not covered** line for anything CI can't reach: the Render deploy, and any check against `docs/design.md` you skipped.
- One PR per issue. No grab-bag PRs.
- Open it as a draft (`gh pr create --draft`) until CI is green, then `gh pr ready`. A PR touching only docs, designs or `.claude/` runs no CI. Review comments and red checks are handled with `/babysitting-a-pr`.
- **Merge:** merge commit (`gh pr merge --merge`), never squash or rebase; the PR's commits stay in `main`. Merging to `main` migrates staging, so a PR with a new migration says so under Merge Danger.
- Every change goes through a PR, docs included (see #19).

## Media

Only for a new screen or a layout change (AGENTS.md rule 11); any other PR has no media. Publishing a PR's artifact is part of the go-ahead to push that PR.

1. **Capture** with the `playwright-cli` skill against a local server (start and stop it yourself, rule 5): `before-1440.png` and `after-1440.png`, plus `before-390.png` and `after-390.png` only when the phone layout changes. Take "before" from `main` (a scratch worktree, or capture before changing the code); a new screen has none. Open only the "after" images to check them.
2. **Write** `report.md`: one line on what changed, then a Before | After table that references the local files with alt text.
3. **Publish** once the draft PR exists, then link the artifact under Evidence:
   ```bash
   gh extension install github/gh-pr-artifact   # once
   gh pr-artifact publish <pr> --name ui-evidence --body-file report.md --attach before-1440.png --attach after-1440.png   # one --attach per image
   ```

An artifact belongs to the PR's head commit: after a push that changes what the screenshots show, retake them and publish again under the same name. A PR that needs screenshots isn't ready without its artifact. Never delete the `pr-media` branch: older PRs link to its images.

## After merge

`git switch main && git pull && git branch -d <type>/<slug>`. End the reply with the AGENTS.md status line.
