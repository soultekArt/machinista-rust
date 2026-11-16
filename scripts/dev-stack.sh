#!/usr/bin/env bash
# Start (or refresh) the review stack: PocketBase + the preview app, in the podman pod.
# Non-destructive to data: the pb_data volume is kept, containers are recreated around it.
#   ./scripts/dev-stack.sh           # start / restart both, refresh the admin token
#   ./scripts/dev-stack.sh --build   # also rebuild the preview image (after Rust changes)
#   ./scripts/dev-stack.sh --prod    # build + start the prod image on PROD_PORT (default 3000)
#   ./scripts/dev-stack.sh --status  # print state and stop
#
# Containers are recreated by podman-compose, not by hand: compose tracks the container
# ids and the pod membership, and a manual `podman run` would trip over both.
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root
readonly COMPOSE=(podman-compose --profile preview)
# The prod image is its own profile, and the two share a port only by override.
readonly COMPOSE_PROD=(podman-compose --profile prod)
readonly pb_url="http://127.0.0.1:${PB_PORT:-8090}"
readonly app_url="http://127.0.0.1:${PREVIEW_PORT:-3001}"

cd "$(dirname "$0")/.."

if [[ ! -f .env ]]; then
  cp .env.example .env
  echo "created .env from .env.example"
fi

# Reads KEY=value from .env without sourcing it.
env_value() {
  grep -E "^$1=" .env | head -n 1 | cut -d= -f2-
}

wait_for() { # url label timeout
  local url=$1 label=$2 timeout=$3
  local i=0
  printf 'waiting for %s' "$label"
  until curl -sf "$url" >/dev/null 2>&1; do
    i=$((i + 1))
    if [[ $i -ge $timeout ]]; then
      echo " - timed out"
      return 1
    fi
    printf '.'
    sleep 1
  done
  echo " up"
}

# -a: a review image left stopped-but-present and the prod image both matter to --status.
show_stack() {
  podman ps -a --format '{{.Names}}\t{{.Status}}\t{{.Ports}}' | grep web-app-rust || echo "stack not running"
}

# Prod build + run: no review tooling, no admin token, its own port. `scripts/prod-smoke.sh` is the
# scripted version of this that also asserts the split.
run_prod() {
  local url="http://127.0.0.1:${PROD_PORT:-3000}"
  "${COMPOSE_PROD[@]}" build app
  "${COMPOSE[@]}" up -d --no-build pocketbase
  wait_for "$pb_url/api/health" pocketbase 60
  PROD_PORT="${PROD_PORT:-3000}" "${COMPOSE_PROD[@]}" up -d --no-build app
  wait_for "$url/__health" "prod app" 30
  show_stack
  echo "prod app:    $url (APP_MODE=prod, no review routes)"
  echo "stop it:     podman-compose --profile prod stop app"
}

if [[ "${1:-}" == "--status" ]]; then
  show_stack
  exit 0
fi

# Only --build rebuilds; any other argument is a typo that would otherwise be ignored.
case "${1:-}" in
"" | --build) ;;
--prod)
  run_prod
  exit 0
  ;;
--status | -h | --help)
  sed -n '2,9p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
  ;;
*)
  echo "unknown option: $1 (use --build, --prod or --status)" >&2
  exit 2
  ;;
esac

if [[ "${1:-}" == "--build" ]]; then
  "${COMPOSE[@]}" build app-preview
fi

# PocketBase first: the app container needs a valid admin token at start. Migrations run on
# start, so an exiting PocketBase is rephrased by compose; `up` alone leaves it exited.
"${COMPOSE[@]}" up -d --no-build pocketbase
if ! curl -sf "$pb_url/api/health" >/dev/null 2>&1; then
  echo "pocketbase is not answering (a migration may have failed); restarting it"
  "${COMPOSE[@]}" up -d --no-build --force-recreate pocketbase >/dev/null 2>&1 ||
    "${COMPOSE[@]}" up -d --no-build pocketbase >/dev/null 2>&1 || true
fi
wait_for "$pb_url/api/health" pocketbase 60

email=$(env_value PB_ADMIN_EMAIL)
password=$(env_value PB_ADMIN_PASSWORD)
if [[ -z $email || -z $password ]]; then
  echo "PB_ADMIN_EMAIL and PB_ADMIN_PASSWORD must be set in .env (see .env.example)" >&2
  exit 1
fi

token_file=$(mktemp)
updated_file=$(mktemp)
trap 'rm -f "$token_file" "$updated_file"' EXIT

# Values from .env are escaped as JSON strings before they reach curl.
json_string() {
  local value=$1
  value=${value//\\/\\\\}
  value=${value//\"/\\\"}
  printf '"%s"' "$value"
}
printf '{"identity":%s,"password":%s}' "$(json_string "$email")" "$(json_string "$password")" >"$token_file"

token=$(curl -sf -X POST "$pb_url/api/collections/_superusers/auth-with-password" \
  -H 'content-type: application/json' \
  --data-binary "@$token_file" |
  sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
if [[ -z "$token" ]]; then
  echo "could not authenticate the superuser; check PB_ADMIN_EMAIL / PB_ADMIN_PASSWORD" >&2
  exit 1
fi

printf '%s' "$token" >.pb_admin_token
chmod 600 .pb_admin_token

update_env_token() { # token
  local new_token=$1
  while IFS= read -r line || [[ -n $line ]]; do
    if [[ $line == POCKETBASE_ADMIN_TOKEN=* ]]; then
      printf 'POCKETBASE_ADMIN_TOKEN=%s\n' "$new_token"
    else
      printf '%s\n' "$line"
    fi
  done <.env >"$updated_file"
  cat "$updated_file" >.env
}
update_env_token "$token"

# Each container gets its own netns here (no shared pod netns), so PocketBase is reached
# by its container DNS name on the compose network.
# One prototype home: SPEC/html, written first and read by the preview as-is.
prototypes="$project_root/SPEC/html"
mkdir -p "$prototypes"
# Exported: podman-compose reads SPEC_HTML_DIR for its substitution, not just as a passthrough.
export POCKETBASE_URL=http://pocketbase:8090
export SPEC_HTML_DIR="/app/${prototypes#"$project_root"/}"
"${COMPOSE[@]}" up -d --no-build app-preview
wait_for "$app_url/" "preview app" 30

# Booted with a prototype folder that has since been deleted (the volume is read-only, so the
# container keeps the old mount): recreate it so the preview serves the folder chosen above.
inside="/app/${prototypes#"$project_root"/}"
# `ls dir/*.html` fails when the glob matches nothing, which is also the healthy "no prototypes
# yet" case; ask for any file in the folder instead.
if ! podman exec web-app-rust_app-preview_1 sh -c "[ -d '$inside' ]" 2>/dev/null; then
  echo "preview app cannot see $inside; recreating it"
  podman rm -f web-app-rust_app-preview_1 >/dev/null
  "${COMPOSE[@]}" up -d --no-build app-preview
  wait_for "$app_url/" "preview app" 30
fi

show_stack
echo "review app:  $app_url"
echo "pocketbase:  $pb_url/_/"
echo "after Rust changes: ./scripts/dev-stack.sh --build"
