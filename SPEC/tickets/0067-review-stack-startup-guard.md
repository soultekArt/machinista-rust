# 0067 - Review stack never comes up half-deployed

Status: todo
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
  is obvious; do not leave a half stack or a `wait_for` timing out.
- Correct the help/README wording that says `--build` is only "after Rust changes": a missing image
  needs it too.
- The success block (both URLs, the stack table) prints only after the app answers on the preview
  port; a failure exits non-zero.

## Acceptance tests

- With the preview image removed, `./scripts/dev-stack.sh` exits non-zero, names `--build`, does
  not attempt a registry pull, and does not print the success block. PocketBase may be left running.
- With a foreign process on `PREVIEW_PORT`, `./scripts/dev-stack.sh --build` exits non-zero naming
  its PID; no conflicting container is created. After killing it, the same command succeeds.
- From that clean state, `./scripts/dev-stack.sh --build` ends with two containers in
  `pod_web-app-rust` (`pocketbase`, `app-preview`) and `http://127.0.0.1:3001/__health` reporting
  preview mode.
- `./scripts/dev-stack.sh --status` still lists stopped containers and `--prod` is unchanged.

## Outcome

(pending)
