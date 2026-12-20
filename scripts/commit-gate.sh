#!/usr/bin/env bash
# Pre-commit gate: the mechanical checks `close-run` runs before its review, in one command. Run from the repo root.
#   ./scripts/commit-gate.sh          # fmt, clippy, both test sets, toolchain, lint
#   ./scripts/commit-gate.sh --full   # also `npm run check` + `npm run navigation`, which need the stack on :3001
# cargo audit needs python3 to read its JSON; without either, the audit leg is skipped.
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
run "cargo clippy" cargo clippy --workspace --all-targets --all-features -- -D warnings
# `--all-features` cannot see the prod-only cfg(not(feature = "preview")) code.
run "cargo clippy (prod web)" cargo clippy -p web --no-default-features --features server --all-targets -- -D warnings
run "cargo test --workspace (golden frames, controller replay, realtime guards)" cargo test --workspace
run "cargo test (prod)" cargo test -p web --no-default-features --features server
run "cargo test (preview)" cargo test -p web --all-features
run "toolchain + skills" ./scripts/check-toolchain.sh
run "UI contract" node scripts/check-ui-contract.mjs
if command -v shellcheck >/dev/null 2>&1; then
  run "shellcheck" shellcheck install.sh scripts/*.sh
else
  echo "== shellcheck (skipped: install shellcheck)" >&2
fi
if command -v shfmt >/dev/null 2>&1; then
  shfmt_diff=$(shfmt -i 2 -d install.sh scripts/*.sh || true)
  if [[ -n $shfmt_diff ]]; then
    printf '%s\n' "$shfmt_diff"
    echo "commit gate: shfmt found formatting changes (run: shfmt -i 2 -w install.sh scripts/*.sh)" >&2
    exit 1
  fi
  echo "== shfmt: clean"
else
  echo "== shfmt (skipped: install shfmt)" >&2
fi
run "npm run lint" npm run lint

# Dependency audit: fails on a vulnerable locked crate; unmaintained warnings are printed but do
# not block (proc-macro-error arrives through maud's build macros today). `cargo audit` exits 1 for
# warnings too, so the decision reads the `--json` vulnerability list, not the exit code.
if cargo audit --version >/dev/null 2>&1; then
  cargo audit || true
  audit_json=$(cargo audit --json 2>/dev/null || true)
  audit_vulns=$(printf '%s' "$audit_json" | python3 -c '
import json, sys
print(len(json.load(sys.stdin).get("vulnerabilities", {}).get("list", [])))
' 2>/dev/null || echo error)
  if [[ $audit_vulns == 0 ]]; then
    echo "== cargo audit: no vulnerabilities (warnings above do not block)"
  else
    echo "commit gate: cargo audit found $audit_vulns vulnerable crate(s)" >&2
    exit 1
  fi
else
  echo "== cargo audit (skipped: cargo install cargo-audit --locked)" >&2
fi

# The browser checks need the running stack; without it they start their own server.
if [[ $full == --full ]]; then
  run "install check" ./scripts/check-install.sh
  run "npm run check" npm run check
  run "npm run navigation" npm run navigation
else
  echo "== npm run check (skipped: pass --full with the stack up)"
fi

echo "commit gate: ok"
