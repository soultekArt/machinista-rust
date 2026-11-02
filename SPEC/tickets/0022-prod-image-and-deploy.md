# 0022 - Prod image built, run and documented

Status: todo
Blocked by: 0020
Blocks: 0024, 0025
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D3)

## Scope

- `podman-compose --profile prod build app` succeeds; the image runs with `APP_MODE=prod`.
- Prove the split: `/`, `/assets/*` answer 200; `/__preview/*` answers 404; no `preview-bar` in
  any response; no "inspect" or "PocketBase" strings in the binary (`strings`).
- `scripts/dev-stack.sh`: `--prod` builds and starts the prod service, `--status` reports it.
- `HANDOVER.md` / `CONTEXT.md`: the deploy story (env vars: `PORT`, `POCKETBASE_URL`,
  PocketBase superuser on first boot; assets and prototype dirs are cwd-relative, so the container
  working directory is the deploy root), plus what a host must mount or bake in.

## Acceptance tests

- A scripted smoke check (`scripts/prod-smoke.sh`, shellcheck clean) that starts the prod service,
  asserts the four routes above and the five smoke conditions, then stops it. Wired into
  `review-change` as an optional gate.
- `cargo test -p server` (prod feature set) still green: no review route exists.

## Outcome

(pending)
