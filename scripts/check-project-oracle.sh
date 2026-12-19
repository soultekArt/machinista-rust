#!/usr/bin/env bash
# Optional project read-back check against the original Python model (ticket 0144).
#
#   ./scripts/check-project-oracle.sh [fixture]
#
# MACHINISTA_ORACLE defaults to /home/riban/Apps/machinista. The oracle is a development-only
# check; the Rust tests do not depend on it.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
oracle=${MACHINISTA_ORACLE:-/home/riban/Apps/machinista}
input=${1:-$root/fixtures/project/full.json}

if [ ! -d "$oracle/app" ]; then
  echo "oracle not found at $oracle (set MACHINISTA_ORACLE)" >&2
  exit 2
fi

temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

cargo run --quiet --manifest-path "$root/Cargo.toml" -p machinista-app -- \
  save-project "$input" "$temporary/saved.json" >/dev/null

python3 - "$oracle" "$temporary/saved.json" <<'PY'
import json
import sys

sys.path.insert(0, sys.argv[1])
from app.model import validate_project

project = json.load(open(sys.argv[2]))
validate_project(project)
print(f"project oracle: valid ({project['name']}, tempo {project['tempo']}, {len(project['groups'])} groups)")
PY
