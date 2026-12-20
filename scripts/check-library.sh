#!/usr/bin/env bash
# Browser check for the read-only library server against the raw prototype (ticket 0159).
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cargo build --manifest-path "$root/Cargo.toml" -p machinista-app
cd "$root"
node crates/machinista-web/tests/browser.mjs
