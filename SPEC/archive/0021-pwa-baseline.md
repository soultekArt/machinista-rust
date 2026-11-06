# 0021 - PWA baseline (manifest, icons, service worker)

Status: todo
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

## Acceptance tests

- Route test: `/assets/manifest.webmanifest` answers 200 `application/manifest+json` in both
  feature sets.
- Layout test: every page's head carries the manifest link and `theme-color`.
- Layout test: a preview build renders no service-worker registration; a prod build does.
- `e2e`: Chromium reports the page as installable (manifest parsed, required icons present,
  service worker with a fetch handler registered).

## Outcome

(pending)
