#!/usr/bin/env bash
# Pre-commit gate: the checks `review-change` lists, in one command. Run from the repo root.
#   ./scripts/commit-gate.sh          # fmt, clippy, both test sets, toolchain, lint
#   ./scripts/commit-gate.sh --full   # also `npm run check`, which needs the stack on :3001
# Exit 0: everything the gate covers passed. Exit 1: a check failed (its output is above).
set -euo pipefail

cd "$(dirname "$0")/.."
full=${1:-}
case "$full" in
"" | --full) ;;
*)
  echo "unknown option: $full (use --full or no argument)" >&2
  exit 2
  ;;
esac

run() { # label command...
  local label=$1
  shift
  echo "== $label"
  "$@"
}

run "cargo fmt --check" cargo fmt --check
run "cargo clippy" cargo clippy --all-targets --all-features -- -D warnings
run "cargo test (prod)" cargo test -p server
run "cargo test (preview)" cargo test -p server --features preview
run "toolchain + skills" ./scripts/check-toolchain.sh
run "npm run lint" npm run lint

# The browser checks need the running stack; without it they start their own server.
if [[ $full == --full ]]; then
  run "npm run check" npm run check
else
  echo "== npm run check (skipped: pass --full with the stack up)"
fi

echo "commit gate: ok"
