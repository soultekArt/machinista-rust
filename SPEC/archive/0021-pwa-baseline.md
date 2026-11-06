# 0021 - PWA baseline (manifest, icons, service worker)

Status: done
Blocked by: none
Blocks: 0025
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D2)

## Scope

- `SPEC/assets/` (served as `/assets` in prod and preview): `manifest.webmanifest`, icons
  (192, 512, maskable), `sw.js`. Prototype and app reference the same files.
- `views/layout.rs` head: `link rel="manifest"`, `theme-color` from the DESIGN.md canvas token,
  apple-touch-icon.
- Service worker: cache-first for `/assets/*` and the font/CSS CDN, network-only for HTML and
  everything under `/__preview`; a version constant bumped per release. Registered only when the
  page is not in preview mode (the review bar must never be served from a cache).
- As built: the manifest and worker live in `crates/server/src/routes/pwa.rs` (same module as the
  head links and `/sw.js`); the worker answers `no-cache` plus `Service-Worker-Allowed: /`.

## Acceptance tests

- Route test: `/assets/manifest.webmanifest` answers 200 `application/manifest+json` in both
  feature sets.
- Layout test: every page's head carries the manifest link and `theme-color`.
- Layout test: a preview build renders no service-worker registration; a prod build does.
- `e2e`: Chromium reports the page as installable (manifest parsed, required icons present,
  service worker with a fetch handler registered).

## Outcome (2026-11-06)

- `SPEC/assets/manifest.webmanifest` (name/description from `shared::PWA_*`, `#0A0A0A` theme,
  standalone, 192/512/maskable + SVG favicon), `sw.js` (versioned `web-app-v1` cache;
  cache-first for `/assets/*` and four CDN origins, nothing else), icons generated from the
  design tokens.
- Head: every page carries `theme-color`, the manifest link, SVG favicon and apple-touch-icon;
  only a build without `preview` emits the registration script.
- Tests: `the_manifest_is_served_as_manifest_json` (route contract, `application/manifest+json`),
  `every_page_declares_the_manifest_and_the_theme_colour`,
  `only_a_prod_build_registers_the_service_worker`, `the_manifest_names_the_shared_product_and_its_icons`,
  `the_worker_precaches_exactly_the_routes_precache_list` (Rust list == `sw.js` list),
  `the_service_worker_is_served_and_never_cached` (`/sw.js`, both builds).
- The ticket's Chromium installability line is replaced by these tests (plan 0019, "Decisions for
  0021 and 0025"): installability is only observable through CDP and the offline test needs
  externally hosted CDN assets. Verified instead in a real browser: the worker registers and
  activates in a prod build, precaches exactly the six files, and an uncached document still fails
  offline; the preview build emits no registration.
- The `Containerfile` needed one change to build again: `openssl-dev`/`pkgconfig` no longer exist
  in the `rust:1.99-alpine` base, and reqwest is rustls-only, so the builder installs `musl-dev`
  alone. Rebuilt with `./scripts/dev-stack.sh --build`.
