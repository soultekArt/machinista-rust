#!/usr/bin/env bash
# Build the host-native preview app in the debug/dev profile: stylesheet, wasm client and server
# binary. Shared by dev-stack.sh and e2e/lib.mjs so dev previews and browser checks build the same
# way. The wasm bundle lands in target/dx/web/debug/web/public.
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root

dx_bin=${DX:-}
if [[ -z $dx_bin ]]; then
  if [[ -x "${CARGO_HOME:-$HOME/.cargo}/bin/dx" ]]; then
    dx_bin="${CARGO_HOME:-$HOME/.cargo}/bin/dx"
  elif command -v dx >/dev/null 2>&1; then
    dx_bin=$(command -v dx)
  else
    echo "dx not found: install dioxus-cli 0.7.10 or set DX" >&2
    exit 1
  fi
fi

cd "$project_root"
npm run css
# Run dx from the crate, as the browser checks always have; the wasm bundle is shared at the
# workspace target directory.
(cd crates/web && "$dx_bin" build --web)
cargo build -p web --features preview
# The build id the browser checks compare with /__health; it catches a stale server still on the
# preview port after Rust or embedded-script changes.
"$project_root/target/debug/web" --build-id >"$project_root/target/preview-build.id"
