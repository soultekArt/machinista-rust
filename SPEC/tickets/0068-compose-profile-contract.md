# 0068 - Compose profile contract matches the documented start command

Status: todo
Phase: implement
Blocked by: none
Blocks: none
Plan: none (defect found while verifying a stack that had only PocketBase running)

## Scope

`compose.yaml` says above `app-preview` that `profiles: ["preview", "default"]` makes plain
`podman-compose up -d` start "PocketBase + the review instance". That is false with podman-compose
1.6 (verified on 2026-11-18): with no profile, `podman-compose config --services` returns
`pocketbase` only, because a profile literally named `default` is not auto-enabled. `pocketbase` is
the only service without a profile, so the documented command produces exactly the one-container
pod this ticket's sibling came from.

- Pick one contract and make the file, its comment and `README.md` (single home for commands) state
  the same thing:
  - the review app is reached through `--profile preview` (what `dev-stack.sh` and the README quick
    start already use), and the comment says so; or
  - the bare `up` really starts PocketBase plus the review app, without `--profile prod up` also
    dragging it in.
- `--profile preview` keeps resolving to `pocketbase, app-preview`; `--profile prod` to
  `pocketbase, app`. The prod image is still built with `PREVIEW=false` and serves no review routes.
- If the comment is the only thing that changes, it must not promise a start command that does not
  produce the app; a reader should be able to reach the live review shell from the file alone.

## Acceptance tests

- `podman-compose config --services` with no profile, `--profile preview` and `--profile prod`
  each match the wording in `compose.yaml` and `README.md`.
- A bare `podman-compose up -d` either starts the review app on `PREVIEW_PORT` or the compose file
  no longer claims it does.
- `./scripts/dev-stack.sh --prod` still ends with `/__health` reporting `preview:false` and every
  `/__preview/*` path answering 404.

## Outcome

(pending)
