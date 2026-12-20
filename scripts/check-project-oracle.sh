#!/usr/bin/env bash
# Optional project read-back check against the original Python model (tickets 0144/0161).
#
#   ./scripts/check-project-oracle.sh [fixture ...]
#
# With no arguments it saves and reads back both the full and rich fixtures. MACHINISTA_ORACLE
# defaults to /home/riban/Apps/machinista. The oracle is a development-only check; the Rust tests
# do not depend on it.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
oracle=${MACHINISTA_ORACLE:-/home/riban/Apps/machinista}
if [ $# -gt 0 ]; then
  inputs=("$@")
else
  inputs=("$root/fixtures/project/full.json" "$root/fixtures/project/rich.json")
fi

if [ ! -d "$oracle/app" ]; then
  echo "oracle not found at $oracle (set MACHINISTA_ORACLE)" >&2
  exit 2
fi

temporary=$(mktemp -d)
trap 'rm -rf "$temporary"' EXIT

for input in "${inputs[@]}"; do
  name=$(basename "$input")
  output="$temporary/$name"
  cargo run --quiet --manifest-path "$root/Cargo.toml" -p machinista-app -- \
    save-project "$input" "$output" >/dev/null
  PYTHONDONTWRITEBYTECODE=1 python3 - "$oracle" "$output" "$name" <<'PY'
import json
import sys

sys.path.insert(0, sys.argv[1])
from app.model import validate_project

project = json.load(open(sys.argv[2]))
validate_project(project)
print(f"project oracle: valid {sys.argv[3]} ({project['name']}, tempo {project['tempo']}, {len(project['groups'])} groups)")
PY
done
