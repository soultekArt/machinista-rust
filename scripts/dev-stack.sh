#!/usr/bin/env bash
# Start (or refresh) the review stack: PocketBase + the preview app, in the project's Podman pod.
# Non-destructive to data: the pb_data volume is kept, containers are recreated around it.
#   ./scripts/dev-stack.sh              # host-native preview (incremental build) + PocketBase + library
#   ./scripts/dev-stack.sh --container  # run the existing container preview image instead
#   ./scripts/dev-stack.sh --build      # build the container preview image, then run it
#   ./scripts/dev-stack.sh --prod       # build + start the prod image on PROD_PORT (default 3000)
#   ./scripts/dev-stack.sh --status     # print state
#   ./scripts/dev-stack.sh --watch      # host preview + rebuild/restart on crates/web or shared edits
#
# COMPOSE_PROJECT_NAME in .env (or the environment, else the checkout directory name) names the
# Podman pod (pod_<name>), containers, images and the PocketBase volume, so projects do not collide.
#
# Containers are recreated by podman-compose, not by hand: compose tracks the container ids and
# the pod membership, and a manual `podman run` would trip over both.
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root

cd "$project_root"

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

# Reads KEY=value from .env without sourcing it; a missing key is an empty string.
env_value() {
  { grep -E "^$1=" .env | head -n 1 | cut -d= -f2-; } || true
}

# Environment wins, then .env, then the default.
setting() { # key default
  local value
  value=$(printenv "$1" || true)
  if [[ -z $value ]]; then value=$(env_value "$1"); fi
  printf '%s' "${value:-$2}"
}

# Compose project name: environment, then .env, then the checkout folder, normalized the way
# podman-compose normalizes project names (lowercase letters, digits, '-', '_' only).
project_name=${COMPOSE_PROJECT_NAME:-}
if [[ -z $project_name ]]; then project_name=$(env_value COMPOSE_PROJECT_NAME); fi
if [[ -z $project_name ]]; then project_name=$(basename "$project_root"); fi
project_name=$(printf '%s' "$project_name" | tr '[:upper:]' '[:lower:]' | sed 's/[^-_a-z0-9]/-/g; s/^-*//; s/-*$//')
if [[ -z $project_name ]]; then
  echo "COMPOSE_PROJECT_NAME is empty after normalization; set a valid project name in .env" >&2
  exit 1
fi
readonly project_name
export COMPOSE_PROJECT_NAME="$project_name"

readonly legacy_project="web-app-rust"
readonly pb_volume="${project_name}_pb_data"
readonly legacy_pb_volume="${legacy_project}_pb_data"
readonly preview_image="localhost/${project_name}_app-preview:latest"
readonly preview_container="${project_name}_app-preview_1"
readonly pocketbase_container="${project_name}_pocketbase_1"
readonly pod_name="pod_${project_name}"

pb_port=$(setting PB_PORT 8090)
preview_port=$(setting PREVIEW_PORT 3001)
prod_port=$(setting PROD_PORT 3000)
readonly pb_port preview_port prod_port
readonly pb_url="http://127.0.0.1:$pb_port"
readonly app_url="http://127.0.0.1:$preview_port"
readonly COMPOSE=(podman-compose --profile preview)
# The prod image is its own profile, and the two share a port only by override.
readonly COMPOSE_PROD=(podman-compose --profile prod)

# Native read-only library server run on the host loopback and proxied by the preview app.
library_port=$(setting LIBRARY_PORT 8081)
library_root=${LIBRARY_ROOT:-$(env_value LIBRARY_ROOT)}
library_root=${library_root:-fixtures/library}
[[ $library_root = /* ]] || library_root="$project_root/$library_root"
serve_url=${MACHINISTA_SERVE_URL:-$(env_value MACHINISTA_SERVE_URL)}
serve_url=${serve_url:-http://127.0.0.1:$library_port}
readonly library_port library_root serve_url

library_bin="$project_root/target/debug/machinista"
library_pid_file="$project_root/target/machinista-serve.pid"
library_log_file="$project_root/target/machinista-serve.log"
preview_bin="$project_root/target/debug/web"
preview_pid_file="$project_root/target/preview-web.pid"
preview_log_file="$project_root/target/preview-web.log"
preview_public="$project_root/target/dx/web/debug/web/public"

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

process_up() { # pid_file
  [[ -f $1 ]] && kill -0 "$(cat "$1" 2>/dev/null || echo 0)" 2>/dev/null
}

# -a: a review image left stopped-but-present and the prod image both matter to --status.
show_stack() {
  local list
  list=$(podman ps -a --filter "label=io.podman.compose.project=$project_name" \
    --format '{{.Names}}\t{{.Status}}\t{{.Ports}}' 2>/dev/null || true)
  if [[ -n $list ]]; then printf '%s\n' "$list"; else echo "stack not running (pod $pod_name)"; fi
  if process_up "$library_pid_file"; then
    printf 'machinista serve (host)\tUp\t127.0.0.1:%s -> %s\n' "$library_port" "$library_root"
  else
    printf 'machinista serve (host)\tDown\n'
  fi
  if process_up "$preview_pid_file"; then
    printf 'preview web (host)\tUp\t%s\n' "$app_url"
  else
    printf 'preview web (host)\tDown\n'
  fi
}

# Prod build + run: no review tooling, no admin token, its own port. `scripts/prod-smoke.sh` is the
# scripted version of this that also asserts the split.
run_prod() {
  local url="http://127.0.0.1:$prod_port"
  "${COMPOSE_PROD[@]}" build app
  "${COMPOSE[@]}" up -d --no-build pocketbase
  wait_for "$pb_url/api/health" pocketbase 60
  PROD_PORT="$prod_port" "${COMPOSE_PROD[@]}" up -d --no-build app
  wait_for "$url/__health" "prod app" 30
  show_stack
  echo "prod app:    $url (APP_MODE=prod, no review routes)"
  echo "stop it:     podman-compose --profile prod stop app"
}

# Only --build builds; any other argument is a typo that would otherwise be ignored.
mode=host
build_preview_image=false
watch=false
case "${1:-}" in
"") ;;
--container) mode=container ;;
--build)
  mode=container
  build_preview_image=true
  ;;
--watch) watch=true ;;
--prod) mode=prod ;;
--status) mode=status ;;
-h | --help)
  sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
  exit 0
  ;;
*)
  echo "unknown option: $1 (use --container, --build, --prod or --status)" >&2
  exit 2
  ;;
esac
if (($# > 1)); then
  echo "only one option is accepted (use --container, --build, --prod or --status)" >&2
  exit 2
fi

if [[ $mode == status ]]; then
  show_stack
  exit 0
fi

# Another process on the port makes the app container unable to join the pod. The stack's own
# container/process is the only expected listener; anything else is named so it can be stopped.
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

stop_pid_file() { # pid_file
  local pid_file=$1 old
  if [[ -f $pid_file ]]; then
    old=$(cat "$pid_file" 2>/dev/null || true)
    if [[ -n $old ]] && kill -0 "$old" 2>/dev/null; then
      kill "$old" 2>/dev/null || true
      for _ in $(seq 1 20); do
        kill -0 "$old" 2>/dev/null || break
        sleep 0.1
      done
      if kill -0 "$old" 2>/dev/null; then kill -9 "$old" 2>/dev/null || true; fi
    fi
    rm -f "$pid_file"
  fi
}
stop_library_server() { stop_pid_file "$library_pid_file"; }
stop_preview_server() { stop_pid_file "$preview_pid_file"; }

# Switching to host preview: stop the container preview that may still hold the preview port.
stop_container_preview() {
  if podman ps -a --format '{{.Names}}' | grep -qx "$preview_container"; then
    echo "stopping container preview $preview_container"
    podman rm -f "$preview_container" >/dev/null 2>&1 || true
  fi
}

# Earlier checkouts carried the fixed web-app-rust project name. Retire its containers/pod so its
# ports are free, then copy its PocketBase volume to this project's volume the first time.
retire_legacy_stack() {
  [[ $project_name == "$legacy_project" ]] && return 0
  local ids id
  ids=$(podman ps -a --filter "label=io.podman.compose.project=$legacy_project" --format '{{.ID}}' 2>/dev/null || true)
  if [[ -n $ids ]]; then
    echo "stopping legacy $legacy_project containers (volume kept)"
    while IFS= read -r id; do
      if [[ -n $id ]]; then podman rm -f "$id" >/dev/null 2>&1 || true; fi
    done <<<"$ids"
  fi
  if podman pod inspect "pod_$legacy_project" >/dev/null 2>&1; then
    podman pod rm -f "pod_$legacy_project" >/dev/null 2>&1 || true
  fi
}

migrate_legacy_volume() {
  [[ $project_name == "$legacy_project" ]] && return 0
  podman volume exists "$pb_volume" >/dev/null 2>&1 && return 0
  podman volume exists "$legacy_pb_volume" >/dev/null 2>&1 || return 0
  echo "migrating $legacy_pb_volume -> $pb_volume (old volume kept as backup)"
  podman volume create --label "io.podman.compose.project=$project_name" \
    --label "com.docker.compose.project=$project_name" "$pb_volume" >/dev/null
  if ! podman volume export "$legacy_pb_volume" | podman volume import "$pb_volume" - >/dev/null; then
    podman volume rm -f "$pb_volume" >/dev/null 2>&1 || true
    echo "could not migrate $legacy_pb_volume into $pb_volume" >&2
    exit 1
  fi
}

start_library_server() {
  stop_library_server
  local holder
  holder=$(port_holder "$library_port")
  if [[ -n $holder ]]; then
    echo "library port $library_port is held by another process (pid, command: $holder)" >&2
    echo "stop it or set LIBRARY_PORT, then run again" >&2
    exit 1
  fi
  if [[ ! -d $library_root ]]; then
    echo "library root $library_root does not exist (set LIBRARY_ROOT or create fixtures/library)" >&2
    exit 1
  fi
  cargo build --quiet --manifest-path "$project_root/Cargo.toml" -p machinista-app
  mkdir -p "$(dirname "$library_log_file")"
  nohup "$library_bin" serve --bind 127.0.0.1 --port "$library_port" --root "$library_root" \
    >"$library_log_file" 2>&1 &
  local pid=$!
  echo "$pid" >"$library_pid_file"
  if ! wait_for "http://127.0.0.1:$library_port/" "library server" 30 || ! kill -0 "$pid" 2>/dev/null; then
    tail -20 "$library_log_file" >&2 || true
    stop_library_server
    exit 1
  fi
}

start_preview_server() {
  stop_preview_server
  local holder token_value
  holder=$(port_holder "$preview_port")
  if [[ -n $holder ]]; then
    echo "preview port $preview_port is held by another process (pid, command: $holder)" >&2
    echo "stop it or set PREVIEW_PORT, then run again" >&2
    exit 1
  fi
  "$project_root/scripts/build-preview.sh"
  token_value=$(cat .pb_admin_token 2>/dev/null || true)
  mkdir -p "$(dirname "$preview_log_file")"
  nohup env \
    PORT="$preview_port" \
    APP_MODE=preview \
    SPEC_HTML_DIR="$project_root/SPEC/html" \
    POCKETBASE_URL="$pb_url" \
    POCKETBASE_ADMIN_TOKEN="$token_value" \
    MACHINISTA_SERVE_URL="$serve_url" \
    DIOXUS_PUBLIC_PATH="$preview_public" \
    "$preview_bin" >"$preview_log_file" 2>&1 &
  local pid=$!
  echo "$pid" >"$preview_pid_file"
  if ! wait_for "$app_url/__health" "preview app" 60 || ! kill -0 "$pid" 2>/dev/null; then
    tail -30 "$preview_log_file" >&2 || true
    stop_preview_server
    exit 1
  fi
}

# The prod image is its own profile, and the two share a port only by override.
if [[ $mode == prod ]]; then
  retire_legacy_stack
  migrate_legacy_volume
  export PB_PORT="$pb_port"
  run_prod
  exit 0
fi

retire_legacy_stack
migrate_legacy_volume

if [[ $mode == host ]]; then
  stop_preview_server
  stop_container_preview
  holder=$(port_holder "$preview_port")
  if [[ -n $holder ]]; then
    echo "port $preview_port is held by another process (pid, command: $holder)" >&2
    echo "stop it (kill <pid>) or set PREVIEW_PORT, then run again" >&2
    exit 1
  fi
else
  stop_preview_server
  if ! podman ps --format '{{.Names}}' | grep -qx "$preview_container"; then
    holder=$(port_holder "$preview_port")
    if [[ -n $holder ]]; then
      echo "port $preview_port is held by another process (pid, command: $holder)" >&2
      echo "stop it (kill <pid>) or set PREVIEW_PORT, then run again" >&2
      exit 1
    fi
  fi
  if [[ $build_preview_image == true ]]; then
    "${COMPOSE[@]}" build app-preview
  fi
  # Without the image compose tries a registry pull, which fails with "access denied" after the
  # PocketBase container has already started. Stop before anything starts instead.
  if ! podman image exists "$preview_image"; then
    echo "preview image $preview_image is missing; build it first: ./scripts/dev-stack.sh --build" >&2
    exit 1
  fi
fi

# PocketBase first: the app container needs a valid admin token at start. Migrations run on
# start, so an exiting PocketBase is rephrased by compose; `up` alone leaves it exited.
export PB_PORT="$pb_port"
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
if ! podman exec "$pocketbase_container" /usr/local/bin/pocketbase superuser upsert \
  "$email" "$password" --dir=/pb_data >/dev/null 2>&1; then
  echo "could not create the PocketBase superuser from .env; is $pocketbase_container up?" >&2
  exit 1
fi

# `|| true`: without it `set -e` exits on curl's 4xx before the message below can explain it.
response=$(curl -sf -X POST "$pb_url/api/collections/_superusers/auth-with-password" \
  -H 'content-type: application/json' \
  --data-binary "@$token_file" || true)
token=$(printf '%s' "$response" | sed -n 's/.*"token":"\([^"]*\)".*/\1/p')
if [[ -z $token ]]; then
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

start_library_server

if [[ $mode == host ]]; then
  start_preview_server
else
  # The preview app shares the host network (compose network_mode: host) so it can reach both the
  # host-loopback native library server and PocketBase's published port on 127.0.0.1.
  # One prototype home: SPEC/html, written first and read by the preview as-is.
  prototypes="$project_root/SPEC/html"
  mkdir -p "$prototypes"
  # Exported: podman-compose reads these for its substitution/passthrough, not just the script.
  export PREVIEW_PORT="$preview_port"
  export MACHINISTA_SERVE_URL="$serve_url"
  export SPEC_HTML_DIR="/app/${prototypes#"$project_root"/}"
  "${COMPOSE[@]}" up -d --no-build app-preview
  wait_for "$app_url/__health" "preview app" 30

  # Booted with a prototype folder that has since been deleted (the volume is read-only, so the
  # container keeps the old mount): recreate it so the preview serves the folder chosen above.
  inside="/app/${prototypes#"$project_root"/}"
  # `ls dir/*.html` fails when the glob matches nothing, which is also the healthy "no prototypes
  # yet" case; ask for any file in the folder instead.
  if ! podman exec "$preview_container" sh -c "[ -d '$inside' ]" 2>/dev/null; then
    echo "preview app cannot see $inside; recreating it"
    podman rm -f "$preview_container" >/dev/null
    "${COMPOSE[@]}" up -d --no-build app-preview
    wait_for "$app_url/__health" "preview app" 30
  fi
fi

show_stack
echo "project:     $project_name (pod $pod_name)"
echo "review app:  $app_url"
echo "library:     http://127.0.0.1:$library_port (root: $library_root)"
echo "pocketbase:  $pb_url/_/"
echo "stop host processes: kill \$(cat target/machinista-serve.pid target/preview-web.pid 2>/dev/null)"
echo "container preview: ./scripts/dev-stack.sh --container (rebuild: --build)"

if [[ $watch == true ]]; then
  source_digest() {
    {
      find "$project_root/crates/web/src" "$project_root/crates/shared/src" -type f -print0
      printf '%s\0' "$project_root/crates/web/tailwind.css" "$project_root/crates/web/Cargo.toml" \
        "$project_root/crates/web/build.rs"
    } | sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1
  }
  echo "watching crates/web and crates/shared (Ctrl-C stops the watcher; services stay up)"
  previous=$(source_digest)
  while true; do
    sleep 2
    current=$(source_digest)
    if [[ $current != "$previous" ]]; then
      previous=$current
      echo "change detected: rebuilding host preview"
      start_preview_server
    fi
  done
fi
