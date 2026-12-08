#!/usr/bin/env bash
# Verify the tools the workflow needs and, with --setup, install what can be installed.
# Exit 0: everything needed is present. Exit 3: something is missing (and was not installed).
#   ./scripts/check-toolchain.sh           # check only
#   ./scripts/check-toolchain.sh --setup   # install Playwright + Chromium
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root
need_setup=${1:-}
readonly need_setup
report="$project_root/.toolchain-status"
readonly report
missing=()
actions=()

have() { command -v "$1" >/dev/null 2>&1; }

# Rust toolchain: cargo, clippy, rustfmt.
if have cargo && cargo clippy --version >/dev/null 2>&1 && cargo fmt --version >/dev/null 2>&1; then
  echo "ok   rust + clippy + rustfmt"
else
  missing+=("rust")
  actions+=("install rustup (https://rustup.rs), then: rustup component add clippy rustfmt")
fi

# Dioxus CLI: `dx build --web` produces the wasm client the browser checks use. It may live under
# $CARGO_HOME/bin rather than PATH, so accept the same fallback as e2e/lib.mjs.
dx_bin="${CARGO_HOME:-$HOME/.cargo}/bin/dx"
if have dx || [[ -x "$dx_bin" ]]; then
  echo "ok   dioxus-cli"
else
  missing+=("dioxus-cli")
  actions+=("cargo install dioxus-cli --version 0.7.10 --locked")
fi

# dx builds the fullstack server bundle for x86_64-unknown-linux-musl, so cc needs the musl gcc.
# The container has musl-dev; a source machine needs the package (or a local wrapper on PATH).
if have x86_64-linux-musl-gcc || [[ -x "${HOME}/.local/bin/x86_64-linux-musl-gcc" ]]; then
  echo "ok   musl-gcc"
else
  missing+=("musl-gcc")
  actions+=("Arch: sudo pacman -S musl; Debian/Ubuntu: sudo apt install musl-tools")
fi

# Dependency audit: `cargo audit` against the committed Cargo.lock. Advisory, like the shell lint:
# a missing tool is reported as a skip, a finding is reported and does not fail the gate.
if have cargo-audit; then
  echo "ok   cargo-audit $(cargo audit --version | awk '{print $2}')"
elif cargo audit --version >/dev/null 2>&1; then
  echo "ok   cargo-audit $(cargo audit --version | awk '{print $2}')"
else
  echo "skip cargo-audit (not installed)" >&2
  echo "     install: cargo install cargo-audit --locked" >&2
fi

# Containers: the review stack runs on podman. Presence is not enough: a stopped VM (or, on macOS,
# a stale ssh connection on a machine that still says Running) passes `command -v` and then breaks
# the first compose command, so connectivity is part of the check.
if have podman && have podman-compose && podman info >/dev/null 2>&1; then
  echo "ok   podman + podman-compose"
elif ! have podman || ! have podman-compose; then
  missing+=("podman")
  if [[ "$(uname -s)" == "Darwin" ]]; then
    actions+=("brew install podman podman-compose, then: podman machine init && podman machine start")
  else
    actions+=("install podman and podman-compose (see SPEC/setup/rust-htmx-pocketbase-blueprint.md)")
  fi
else
  missing+=("podman")
  if [[ "$(uname -s)" == "Darwin" ]]; then
    actions+=("podman machine stop && podman machine start  # installed but unreachable")
  else
    actions+=("systemctl --user start podman.socket  # installed but unreachable")
  fi
fi

# Node: runs the browser checks.
if have node; then
  echo "ok   node $(node --version)"
else
  missing+=("node")
  actions+=("install Node.js LTS (https://nodejs.org)")
fi

# Chromium is present only when its binary is on disk: `playwright install --dry-run` exits 0
# on a half-installed machine, so it cannot answer this question.
chromium_binary() {
  (cd "$project_root" && node --input-type=module -e '
    import { chromium } from "playwright";
    import { existsSync } from "node:fs";
    const binary = chromium.executablePath();
    process.exit(existsSync(binary) ? 0 : 1);
  ') >/dev/null 2>&1
}

# Playwright + Chromium: screenshots and the prototype comparison.
if ! have node; then
  missing+=("playwright")
  actions+=("install Node.js first, then run: ./scripts/check-toolchain.sh --setup")
elif [[ -d "$project_root/node_modules/playwright" ]] && chromium_binary; then
  echo "ok   playwright + chromium"
elif [[ "$need_setup" == "--setup" ]]; then
  echo "setup playwright + chromium"
  (cd "$project_root" && npm install --no-audit --no-fund)
  (cd "$project_root" && npx playwright install chromium)
  echo "ok   playwright + chromium installed"
else
  missing+=("playwright")
  actions+=("cd $project_root && ./scripts/check-toolchain.sh --setup")
fi

# Project skills: canonical folder, mirror and AGENTS.md index (scripts/check-skills.sh).
if "$project_root/scripts/check-skills.sh" >/dev/null; then
  echo "ok   skills"
else
  missing+=("skills")
  actions+=("$project_root/scripts/check-skills.sh  # prints what is wrong")
fi

# Shell lint for scripts/: same command as `npm run lint:shell`. An earlier form of this leg
# echoed "ok shellcheck" without the lint ever reporting a finding, so it now has to fail loudly.
lint_shell() {
  (cd "$project_root" && shellcheck -s bash scripts/*.sh && shfmt -i 2 -ln bash -d scripts/*.sh)
}
if ! have shellcheck || ! have shfmt; then
  echo "skip shellcheck + shfmt (not installed)" >&2
  echo "     install: brew install shellcheck shfmt (or run: npm run lint)" >&2
elif lint_shell; then
  echo "ok   shellcheck + shfmt"
else
  missing+=("shell")
  actions+=("cd $project_root && npm run lint:shell  # prints the findings")
fi

{
  echo "checked: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  if ((${#missing[@]} == 0)); then
    echo "status: ready"
  else
    echo "status: missing ${missing[*]}"
    printf 'run: %s\n' "${actions[@]}"
  fi
} >"$report"

if ((${#missing[@]} == 0)); then
  echo "toolchain ready"
  exit 0
fi
cat "$report" >&2
exit 3
