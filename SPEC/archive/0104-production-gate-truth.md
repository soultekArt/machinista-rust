# 0104 - Production gate truth

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
Found by: `SPEC/archive/0068`, outcome "Drift found, out of this ticket (needs its own ticket)"

## Scope

Make `./scripts/prod-smoke.sh` and its README description assert the routes the app actually
serves. A prod gate that fails for stale reasons cannot certify the split.

- `/about` is 404 in prod (the site is one page); do not assert 200.
- Shared assets are `/static/...`; use `/static/manifest.webmanifest` and an asset that exists
  (for example `/static/soultek/soultek-logo.webp`), not `/assets/hero-dust-road.png`.
- The service worker precaches `/static/manifest.webmanifest`; do not grep for
  `/assets/manifest.webmanifest`.
- The review collection is `prototype_comments`, not `pocketbase_comments`; the binary strings
  check must look for the real name.
- Update `README.md`'s "What a host must provide" and "Deploying" lines to the same facts. The
  command list stays in `README.md`.
- Add a fast prod-only router test (behind `#[cfg(not(feature = "preview"))]` or in the server
  test set) that `/about` and every `/__preview/*` path answer 404 while `/`, `/static/*`,
  `/sw.js` and `/__health` answer. This gives the prod path a unit guard, since `cargo clippy
  --all-features` cannot see it.
- The `--expect-fail` self-test must still fail when a review route leaks; keep the existing
  assertions that the binary is non-empty and free of review chrome.

## Acceptance tests

- `./scripts/prod-smoke.sh` exits 0 for a current prod image; `--expect-fail` still exits 0 only
  when a planted failure is present.
- The prod-only router test passes in `cargo test -p web --no-default-features --features
  server` and is absent from the preview build.
- `/about` is 404 in the smoke, `/static/manifest.webmanifest` is 200, and the worker/binary
  checks name `prototype_comments` and `/static/manifest.webmanifest`.
- `README.md` no longer claims `/about` 200 or `/assets/*`; its route list matches the smoke.

## Outcome

Implemented 2026-11-25. `scripts/prod-smoke.sh` now asserts `/`, `/manage`, `/static/manifest.webmanifest`,
`/static/soultek/soultek-logo.webp` and `/sw.js` as 200; `/about` and the four `/__preview/*`
paths as 404; checks `/` and `/manage` for review chrome; reads `/static/manifest.webmanifest` in
the worker; and looks for `prototype_comments` in the binary. The stale `/assets/hero-dust-road.png`
and `/assets/manifest.webmanifest` checks are gone. `README.md`'s route sentence and PocketBase
paragraph match the app.

A prod-only router test (`serve::tests::the_prod_router_has_no_review_routes`) asserts `/about` and
the review routes are 404 and `/__health` is 200 in a build without `preview`. The test creates a
minimal Dioxus public directory so the server router can initialise without a built client.

Verified: `cargo test -p web --no-default-features --features server serve::tests` passes
(`1 passed`), `cargo fmt --check` clean, `npm run lint:shell` clean, and
`PROD_PORT=3100 ./scripts/prod-smoke.sh` exits 0 against the prod image (the host's :3000 is held
by an unrelated process; the override is the documented one).
