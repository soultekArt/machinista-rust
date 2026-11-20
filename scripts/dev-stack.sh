#!/usr/bin/env bash
# Start (or refresh) the review stack: PocketBase + the preview app, in the podman pod.
# Non-destructive to data: the pb_data volume is kept, containers are recreated around it.
#   ./scripts/dev-stack.sh           # start / restart both, refresh the admin token
#   ./scripts/dev-stack.sh --build   # also rebuild the preview image (after Rust changes, or if it is missing)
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
readonly preview_image="localhost/web-app-rust_app-preview:latest"

cd "$(dirname "$0")/.."

# The client installs fine while its VM is stopped - or, on macOS, while it still reports
# "Currently running" but its SSH connection is stale. Every compose call then dies with
# "Cannot connect to Podman", often halfway through a build, so fail here instead.
if ! command -v podman >/dev/null || ! command -v podman-compose >/dev/null; then
  echo "podman and podman-compose are required (brew install podman podman-compose)" >&2
  exit 1
fi
if ! podman info >/dev/null 2>&1; then
  echo "podman is not reachable: $(podman info 2>&1 | tail -n 1)" >&2
  if [[ "$(uname -s)" == "Darwin" ]]; then
    echo "fix: podman machine stop && podman machine start" >&2
    echo "     ('podman machine list' can say Running while its ssh connection is dead)" >&2
  else
    echo "fix: start the podman service (systemctl --user start podman.socket)" >&2
  fi
  exit 1
fi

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
  sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
  ;;
*)
  echo "unknown option: $1 (use --build, --prod or --status)" >&2
  exit 2
  ;;
esac

# Another process on the port makes the app container unable to join the pod. The stack's own
# container is the only expected listener; anything else is named so it can be stopped.
# Checked before any build, so a conflict is reported in seconds, not after a rebuild.
# `ss` is the Linux default; `lsof` is the fallback (some images ship neither, hence the wording).
port_holder() { # port
  local port=$1 line pid name
  if command -v ss >/dev/null; then
    line=$(ss -ltnp 2>/dev/null | awk -v suffix=":$port" '$4 ~ suffix "$" { print; exit }')
    pid=$(printf '%s' "$line" | grep -oE 'pid=[0-9]+' | head -n 1 | cut -d= -f2)
    name=$(printf '%s' "$line" | sed -n 's/.*users:(("\([^"]*\)".*/\1/p')
    [[ -n $line ]] && echo "${pid:-?} ${name:-unknown process}"
    return 0
  fi
  if command -v lsof >/dev/null; then
    lsof -nP -iTCP:"$port" -sTCP:LISTEN 2>/dev/null | awk 'NR == 2 { print $2, $1 }'
  fi
}
if ! podman ps --format '{{.Names}}' | grep -qx web-app-rust_app-preview_1; then
  holder=$(port_holder "${PREVIEW_PORT:-3001}")
  if [[ -n $holder ]]; then
    echo "port ${PREVIEW_PORT:-3001} is held by another process (pid, command: $holder)" >&2
    echo "stop it (kill <pid>) or set PREVIEW_PORT, then run again" >&2
    exit 1
  fi
fi

if [[ "${1:-}" == "--build" ]]; then
  "${COMPOSE[@]}" build app-preview
fi

# Without the image compose tries a registry pull, which fails with "access denied" after the
# PocketBase container has already started. Stop before anything starts instead.
if ! podman image exists "$preview_image"; then
  echo "preview image $preview_image is missing; build it first: ./scripts/dev-stack.sh --build" >&2
  exit 1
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

# A fresh pb_data volume has no superuser, and the image does not create one: auth-with-password
# then answers 400 and the stack stops before the app starts. `upsert` is idempotent, so the .env
# account exists (and matches .env) on every start, including the first on a new machine.
if ! podman exec web-app-rust_pocketbase_1 /usr/local/bin/pocketbase superuser upsert \
  "$email" "$password" --dir=/pb_data >/dev/null 2>&1; then
  echo "could not create the PocketBase superuser from .env; is web-app-rust_pocketbase_1 up?" >&2
  exit 1
fi

# `|| true`: without it `set -e` exits on curl's 4xx before the message below can explain it.
response=$(curl -sf -X POST "$pb_url/api/collections/_superusers/auth-with-password" \
  -H 'content-type: application/json' \
  --data-binary "@$token_file" || true)
token=$(printf '%s' "$response" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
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
wait_for "$app_url/__health" "preview app" 30

# Booted with a prototype folder that has since been deleted (the volume is read-only, so the
# container keeps the old mount): recreate it so the preview serves the folder chosen above.
inside="/app/${prototypes#"$project_root"/}"
# `ls dir/*.html` fails when the glob matches nothing, which is also the healthy "no prototypes
# yet" case; ask for any file in the folder instead.
if ! podman exec web-app-rust_app-preview_1 sh -c "[ -d '$inside' ]" 2>/dev/null; then
  echo "preview app cannot see $inside; recreating it"
  podman rm -f web-app-rust_app-preview_1 >/dev/null
  "${COMPOSE[@]}" up -d --no-build app-preview
  wait_for "$app_url/__health" "preview app" 30
fi

show_stack
echo "review app:  $app_url"
echo "pocketbase:  $pb_url/_/"
echo "after Rust changes or a missing image: ./scripts/dev-stack.sh --build"
