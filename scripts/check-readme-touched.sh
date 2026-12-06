#!/bin/sh
# A PR that changes how CRMS is set up, configured or deployed also updates README.md
# (AGENTS.md rule 9). Usage: scripts/check-readme-touched.sh <base-ref>
set -eu
base=${1:-origin/main}
changed=$(git diff --name-only "$base"...HEAD)
setup=$(printf '%s\n' "$changed" | grep -E '^(\.env\.example|render\.yaml|Dockerfile|rust-toolchain\.toml|\.githooks/)' || true)
if [ -n "$setup" ] && ! printf '%s\n' "$changed" | grep -qx 'README.md'; then
  echo "check-readme-touched: these change setup or deploy, but README.md is unchanged:" >&2
  printf '%s\n' "$setup" >&2
  exit 1
fi
