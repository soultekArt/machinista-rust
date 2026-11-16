# 0022 - Prod image built, run and documented

Status: done
Blocked by: 0020 (done)
Blocks: 0024 (0025 is archived done)
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D3)

## Scope

- `podman-compose --profile prod build app` succeeds; the image runs with `APP_MODE=prod`.
- Prove the split: `/`, `/assets/*` answer 200; `/__preview/*` answers 404; no `preview-bar` in
  any response; no "inspect" or "PocketBase" strings in the binary (`strings`).
- `scripts/dev-stack.sh`: `--prod` builds and starts the prod service, `--status` reports it.
- `HANDOVER.md` / `CONTEXT.md`: the deploy story (env vars: `PORT`, `POCKETBASE_URL`,
  PocketBase superuser on first boot; assets and prototype dirs are cwd-relative, so the container
  working directory is the deploy root), plus what a host must mount or bake in. The commands live
  in `README.md` "Deploying" (the single home), `HANDOVER.md` 3.6 points there.

## Acceptance tests

- A scripted smoke check (`scripts/prod-smoke.sh`, shellcheck clean) that starts the prod service,
  asserts the four routes above and the five smoke conditions, then stops it. Wired into
  `review-change` as an optional gate.
- `cargo test -p server` (prod feature set) still green: no review route exists.

## Outcome (2026-11-16)

- `podman-compose --profile prod build app` succeeds from the current `Containerfile`; the image runs
  with `APP_MODE=prod` and `/__health` answers `{"preview":false,"status":"ok"}`.
- `scripts/prod-smoke.sh` (shellcheck + shfmt clean, ~26 assertions): builds the prod image,
  force-recreates the service (a stale stopped container had passed a check against the previous
  binary once), asserts `/`, `/about`, one `/assets/*` file and `/sw.js` answer 200; all four
  `/__preview/*` paths answer 404; `/` and `/about` carry no `preview-bar`,
  `preview-prototype-panel`, `inspect.js` or `__preview`; `/sw.js` is served from the binary and
  free of `__preview`; the binary lifted with `podman cp` is non-empty and free of `preview-bar`,
  `__preview`, `inspect.js` and `pocketbase_comments`; then it stops the service. `--keep` leaves it
  up; `--expect-fail` is the self-test.
- **The smoke check found a real defect:** the prod binary carried `__preview`, from a comment in
  `SPEC/assets/sw.js` (`include_str!`d into every build). The comment now says "every review route",
  `pwa.rs` and the `FRAME_PARAM` docs record the rule (review-only route names stay out of
  `include_str!`d files), and the self-test was demonstrated: appending `/__preview` to `sw.js`
  makes both the served-worker and binary assertions fail.
- `dev-stack.sh --prod` builds and starts the prod service on `PROD_PORT` (default 3000);
  `--status` lists containers with `-a` so a stopped prod image is visible. Verified live: home 200,
  `/__preview/comments` 404, health `preview:false`; the prod service was stopped afterwards.
- Deploy story in `README.md` "Deploying" (single home): cwd is the deploy root, `PORT`,
  `POCKETBASE_URL`, `APP_MODE`, review-only vars ignored, assets baked or mounted, PocketBase
  reachable and superuser out of band, reverse proxy and caching. `HANDOVER.md` 3.6 points there.
- `review-change` gained the optional gate (prod build / `Containerfile` / assets / preview-gated
  code → run `prod-smoke.sh`), mirrored in `.gg`.
- Gates: `check-toolchain` 0, `npm run lint` 0, `commit-gate` 0 (`commit gate: ok`), prod-smoke 0,
  `cargo test -p server` 31 passed, `--features preview` 56 passed (both sets, after the sw.js
  change), `dev-stack --build` 0, `npm run check` 12/12 + 27/27.
- Follow-up not filed: the smoke script depends on `strings` on the host (macOS `strings` ships
  with Xcode CLT) — noted here rather than a ticket, since `--expect-fail` covers regressions.
