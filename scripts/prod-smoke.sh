#!/usr/bin/env bash
# Prod smoke check (ticket 0022): build the image, run it, assert the review tooling is absent and
# the review surfaces are 404, inspect the binary, then stop the service. Read the docker/podman
# file so the image it runs is exactly what the app itself serves.
#   ./scripts/prod-smoke.sh             # build (if stale) + run + assert + stop
#   ./scripts/prod-smoke.sh --keep      # leave the service running afterwards
#   ./scripts/prod-smoke.sh --expect-fail  # CI self-test: exit 0 only if it DID fail
set -euo pipefail

cd "$(dirname "$0")/.."

readonly COMPOSE=(podman-compose --profile prod)
readonly port="${PROD_PORT:-3000}"
readonly app_url="http://127.0.0.1:$port"
project_name=${COMPOSE_PROJECT_NAME:-}
if [[ -z $project_name && -f .env ]]; then
  project_name=$({ grep -E '^COMPOSE_PROJECT_NAME=' .env | head -n 1 | cut -d= -f2-; } || true)
fi
if [[ -z $project_name ]]; then
  project_name=$(basename "$PWD" | tr '[:upper:]' '[:lower:]' | sed 's/[^-_a-z0-9]/-/g; s/^-*//; s/-*$//')
fi
readonly project_name
export COMPOSE_PROJECT_NAME="$project_name"
readonly service_id="${project_name}_app_1"
mode=${1:-}
failures=0

case "$mode" in
"" | --keep | --expect-fail) ;;
*)
  echo "unknown option: $mode (use --keep or --expect-fail)" >&2
  exit 2
  ;;
esac

# .env holds PB_ADMIN_PASSWORD, which compose requires to start the stack; create it if absent.
[[ -f .env ]] || cp .env.example .env

check() { # label, expected, actual
  local label=$1 expected=$2 actual=$3
  if [[ $actual == "$expected" ]]; then
    printf 'ok   %-46s %s\n' "$label" "$actual"
  else
    printf 'FAIL %-46s expected %s, got %s\n' "$label" "$expected" "$actual" >&2
    failures=$((failures + 1))
  fi
}

code() { curl -s -o /dev/null -w '%{http_code}' "$1"; }

echo "building the prod image (no review feature)"
"${COMPOSE[@]}" build app

echo "starting the prod service on :$port"
# --force-recreate: a stopped container from an earlier image would otherwise be inspected
# instead of the one just built, which is exactly how a stale binary passes a smoke check.
PROD_PORT=$port "${COMPOSE[@]}" up -d --no-build --force-recreate app 2>/dev/null ||
  PROD_PORT=$port "${COMPOSE[@]}" up -d --no-build --force-recreate app

# The health route is the readiness signal; a crash-looping app never answers it.
for _ in $(seq 60); do
  [[ $(code "$app_url/__health") == 200 ]] && break
  sleep 1
done

echo "routes"
check "/ answers 200" 200 "$(code "$app_url/")"
check "/manage answers 200" 200 "$(code "$app_url/manage")"
check "/about answers 404" 404 "$(code "$app_url/about")"
check "/static/manifest.webmanifest answers 200" 200 "$(code "$app_url/static/manifest.webmanifest")"
check "/static/icons/icon-192.png answers 200" 200 "$(code "$app_url/static/icons/icon-192.png")"
check "/sw.js answers 200" 200 "$(code "$app_url/sw.js")"
for path in /__preview/prototype/index /__preview/inspect.js /__preview/comments /__preview/run; do
  check "$path answers 404" 404 "$(code "$app_url$path")"
done

echo "responses carry no review chrome"
for path in / /manage; do
  for needle in preview-bar preview-prototype-panel inspect.js __preview; do
    hits=$(curl -fsS "$app_url$path" | grep -cF -- "$needle" || true)
    check "$path free of '$needle'" 0 "$hits"
  done
done

# The worker is `include_str!`d into the binary (pwa.rs), so it is both served and compiled in.
worker=$(curl -fsS "$app_url/sw.js" | grep -cF '/static/manifest.webmanifest' || true)
check "/sw.js served from the binary" 1 "$worker"
worker=$(curl -fsS "$app_url/sw.js" | grep -cF '__preview' || true)
check "/sw.js free of '__preview'" 0 "$worker"

echo "the running binary carries no review tooling"
# `strings` is not in the runtime image, so lift the binary out and inspect it on the host.
# mktemp -d, not /tmp: podman's copier refuses a host path that resolves through a symlinked
# /tmp ("too many levels of symbolic links").
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
binary=$scratch/prod-smoke-server
strings_file=$scratch/prod-smoke-strings
podman cp "$service_id:/app/web" "$binary"
strings "$binary" >"$strings_file"
# An empty or truncated binary would make every grep below count 0 and pass: fail loudly instead.
check "binary lifted and non-empty" 1 "$([[ $(wc -c <"$binary") -gt 1000000 ]] && echo 1 || echo 0)"
for needle in preview-bar __preview inspect.js prototype_comments; do
  hits=$(grep -cF -- "$needle" "$strings_file" || true)
  check "binary free of '$needle'" 0 "$hits"
done

# Not in the ticket's list but the same claim: the health route says which binary this is.
check "/__health reports prod without review tooling" 'ok' "$(curl -fsS "$app_url/__health" | python3 -c 'import json,sys; d=json.load(sys.stdin); print("ok" if d.get("status")=="ok" and d.get("preview") is False and isinstance(d.get("build"),str) and len(d["build"])==16 and isinstance(d.get("pid"),int) else d)')"

if [[ $mode != --keep ]]; then
  echo "stopping the prod service"
  "${COMPOSE[@]}" stop app >/dev/null
fi

if ((failures > 0)); then
  echo "prod smoke: $failures failure(s)" >&2
  # Self-test: the assertions must be able to fail. Report that honestly rather than passing.
  [[ $mode == --expect-fail ]] && exit 0
  exit 1
fi
if [[ $mode == --expect-fail ]]; then
  echo "prod smoke: passed, but --expect-fail was asked for" >&2
  exit 1
fi
echo "prod smoke: ok"
