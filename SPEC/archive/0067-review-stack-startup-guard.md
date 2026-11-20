# 0067 - Review stack never comes up half-deployed

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: none (defect found while verifying a stack that had only PocketBase running)

## Scope

`scripts/dev-stack.sh` can finish with PocketBase up and no app container, and the two causes are
both invisible to the caller. Observed on 2026-11-18:

- The preview image `web-app-rust_app-preview` was absent (pruned / never built on this machine).
  The script runs `up -d --no-build app-preview`, so podman-compose tries to pull
  `docker.io/library/web-app-rust_app-preview:latest`, gets "requested access to the resource is
  denied", and `set -e` exits the script. The pod keeps the PocketBase container it started first.
- `PREVIEW_PORT` (default 3001) was already held by a non-container process: an orphaned
  `./target/debug/web` (the README's native-run path, `APP_MODE=preview`,
  `POCKETBASE_URL=http://127.0.0.1:8090`). Even with the image present, the `3001:3000` publish
  cannot bind, so the app container still cannot join the pod.

- Before `up`, check that the preview image exists; if it does not, stop with the exact
  `./scripts/dev-stack.sh --build` command instead of letting compose attempt a registry pull.
  Keep the build explicit: a multi-minute container build is not a surprise side effect.
- Before `up`, check the preview port. When something already listens and it is not the compose
  container, stop naming the PID and command (or say "unknown process") so the stale native server
  is obvious; do not leave a half stack or a `wait_for` timing out. `ss` is the Linux default and
  `lsof` is not installed everywhere, so the check cannot be hidden behind `lsof`.
- A fresh `pb_data` volume has no superuser and the PocketBase image does not create one: the admin
  token fetch then answers 400 and `set -e` exits before any explanation (observed on 2026-11-18
  after the repo moved to a new machine). Create/refresh the `.env` superuser before authenticating,
  with an explicit `--dir=/pb_data` (the CLI's default is not the server's directory), and let the
  token failure print its guidance instead of dying in a command substitution.
- Correct the help/README wording that says `--build` is only "after Rust changes": a missing image
  needs it too.
- The success block (both URLs, the stack table) prints only after the app answers on the preview
  port; a failure exits non-zero.

## Acceptance tests

- With the preview image removed, `./scripts/dev-stack.sh` exits non-zero, names `--build`, does
  not attempt a registry pull, and does not print the success block. PocketBase may be left running.
- With a foreign process on `PREVIEW_PORT`, `./scripts/dev-stack.sh --build` exits non-zero naming
  its PID; no conflicting container is created. After killing it, the same command succeeds.
- On a volume whose superuser is missing, the script creates it from `.env` and the run succeeds; a
  token failure prints the PB_ADMIN guidance rather than exiting inside `set -e`.
- From that clean state, `./scripts/dev-stack.sh --build` ends with two containers in
  `pod_web-app-rust` (`pocketbase`, `app-preview`) and `http://127.0.0.1:3001/__health` reporting
  preview mode.
- `./scripts/dev-stack.sh --status` still lists stopped containers and `--prod` is unchanged.

## Outcome

Done (2026-11-18). `scripts/dev-stack.sh` no longer starts half a stack:
- the preview image is checked before anything starts: missing -> exit 1 naming
  `./scripts/dev-stack.sh --build`, no registry pull;
- a foreign listener on `PREVIEW_PORT` stops the run before the build and names PID and command
  (`ss`, with `lsof` as fallback; `lsof` is absent on this machine, where the old guard was inert);
- the `.env` superuser is upserted on every start with an explicit `--dir=/pb_data` — the
  PocketBase image does not create one, and on a fresh volume auth answered 400 and `set -e`
  exited with curl's 22 before any message; the token fetch now reports its guidance instead;
- the preview leg waits on `/__health`, not `/`, and the success block prints only after the app
  answers.

Exercised on 2026-11-18: image removed -> `preview image localhost/web-app-rust_app-preview:latest
is missing; build it first: ./scripts/dev-stack.sh --build` (exit 1, no pull, no success block),
then `--build` restored the stack; `python3 -m http.server 3001` -> `port 3001 is held by another
process (pid, command: 1179111 python3)` (exit 1, no container created), killed it and the same
command succeeded; the superuser upsert fix turned the fresh-volume failure into a normal start
with `{"preview":true,"status":"ok"}`; `--status` lists stopped containers. A rebuild after
`podman rmi` reuses the build cache (3m58s, dominated by the Rust/wasm compile).

Environment note: on this host `:3000` is held by an unrelated docker container, so prod exercises
use `PROD_PORT=3100`.

