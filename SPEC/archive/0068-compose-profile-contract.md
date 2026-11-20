# 0068 - Compose profile contract matches the documented start command

Status: done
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
- `PROD_PORT` is promised as the prod port override by `dev-stack.sh --prod`, `README.md` and
  `prod-smoke.sh`, but the `app` service published a literal `3000:3000`, so the override did
  nothing and a host whose :3000 is taken could not run the prod check (observed 2026-11-18: an
  unrelated docker container held :3000). The mapping is `${PROD_PORT:-3000}:3000`; the container
  still listens on `PORT=3000`.
- If the comment is the only thing that changes, it must not promise a start command that does not
  produce the app; a reader should be able to reach the live review shell from the file alone.

## Acceptance tests

- `podman-compose config --services` with no profile, `--profile preview` and `--profile prod`
  each match the wording in `compose.yaml` and `README.md`.
- A bare `podman-compose up -d` either starts the review app on `PREVIEW_PORT` or the compose file
  no longer claims it does.
- `PROD_PORT=3100 podman-compose --profile prod config` publishes `3100:3000`; a prod smoke on that
  port passes.
- `./scripts/dev-stack.sh --prod` still ends with `/__health` reporting `preview:false` and every
  `/__preview/*` path answering 404.

## Outcome

Done (2026-11-18). `compose.yaml` states one contract and matches it: `app-preview` carries
`profiles: ["preview"]` and its comment says to start it with `podman-compose --profile preview up
-d`, while a bare `up` starts PocketBase only. Verified with `podman-compose config --services`:
no profile -> `pocketbase`; `--profile preview` -> `pocketbase, app-preview`; `--profile prod` ->
`pocketbase, app`. README already used `--profile preview` for up/down and needed no change.

Found while verifying: `PROD_PORT` was documented as the prod port override (`dev-stack.sh --prod`
help, README, `prod-smoke.sh`) but the `app` service published a literal `3000:3000`, so a host
whose :3000 is taken (this one runs an unrelated docker container there) could not start the prod
check; `PROD_PORT=3100` only moved the URL, not the publish. The mapping is now
`${PROD_PORT:-3000}:3000`; the container still listens on `PORT=3000`.

Verified end to end: `PROD_PORT=3100 ./scripts/dev-stack.sh --prod` starts `pocketbase, app` on
3100, `/__health` answers `{"preview":false,"status":"ok"}`, `/` and `/static/manifest.webmanifest`
are 200, and `/__preview/comments`, `/__preview/prototype/index` are 404; `--status` still lists
stopped containers (`web-app-rust_app_1 Exited` after the prod stop).

Drift found, out of this ticket (needs its own ticket): `scripts/prod-smoke.sh` asserts three
things the Soultek run removed — `/about` 200 (the site is one page now), `/assets/hero-dust-road.png`
(the demo asset was removed; assets live under `/static/*`), and `/assets/manifest.webmanifest`
inside `sw.js` (it precaches `/static/manifest.webmanifest`). It reports 3 failures on a correct
prod build; every other prod assertion passes, including the review-route 404s and
`preview:false`.

