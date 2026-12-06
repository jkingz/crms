#!/bin/sh
# Every environment variable the code reads is listed in .env.example (AGENTS.md rule 10).
set -eu
cd "$(dirname "$0")/.."
missing=0
for name in $(grep -rhoE 'env::var(_os)?\("[A-Z0-9_]+"\)' src build.rs | sed -E 's/.*\("([A-Z0-9_]+)"\)/\1/' | sort -u); do
  grep -qE "^(# )?$name=" .env.example || { echo "check-env-example: $name is read by the code but missing from .env.example" >&2; missing=1; }
done
exit $missing
