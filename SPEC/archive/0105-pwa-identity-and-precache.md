# 0105 - PWA identity and precache

Status: done
Phase: implement
Blocked by: 0099
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
ADR: 0006 (content registry), 0009 (boundary)

## Scope

The installed app must carry the current application's name, not the demo's. The worker must
precache only files that exist and belong to the current app.

- Add the PWA identity to the application-owned module from 0099: `PWA_NAME`, `PWA_SHORT_NAME`,
  `PWA_DESCRIPTION`, `THEME_COLOR` (and the existing description if it is renamed). The
  manifest's `name`, `short_name`, `description` and `theme_color` are generated from or tested
  against those constants.
- Rewrite `SPEC/assets/manifest.webmanifest` for the current app (Soultek) so an install shows
  the right name; no "Robert Banziziki" or "documentary filmmaker" string remains.
- Remove `hero-dust-road.png` from the service worker and `crates/web/src/pwa.rs`; delete the
  file (0107 removes the remaining unreferenced extracted assets). Bump the worker cache name so
  existing installs drop the old entry.
- Remove the unused `unpkg.com`/`jsdelivr.net` origins from the worker's static list unless a
  current page uses them; keep the Google Fonts origins.
- Make the precache test two-way: every Rust entry is in `sw.js` and every `sw.js` static entry
  is in the Rust list; add a test that the manifest JSON matches the application constants.
- Add a reference check for the files in the precache list (they exist under `SPEC/assets`), so a
  renamed asset cannot leave a 404 in a service-worker install.

## Acceptance tests

- `manifest.webmanifest` parses as JSON and its `name`, `short_name`, `description` and
  `theme_color` equal the application constants; no demo identity string is present.
- `sw.js` and `pwa.rs` list exactly the same precache entries, all of which exist; the old
  `hero-dust-road.png` entry and file are gone.
- A build without `preview` still registers the worker; a preview build never does.
- `/static/manifest.webmanifest` answers 200 with `application/manifest+json` in both modes; the
  prod smoke and the manifest test agree.
- `npm run css:check` and the existing PWA tests stay green.

## Outcome

Implemented 2026-11-25. `SPEC/assets/manifest.webmanifest` now carries the Soultek name, short name,
description, theme and icon set from the application identity. The PWA constants live in
`shared::site` (`PWA_NAME`, `PWA_SHORT_NAME`, `PWA_DESCRIPTION`, `THEME_COLOR`).

`sw.js` (cache `web-app-v3`) and `pwa.rs` precache the same seven files, including the wordmark;
`hero-dust-road.png`, its asset and the unused unpkg/jsdelivr origins are gone. The precache test is
two-way, every precached file is checked on disk, and the manifest is compared to the application
constants.

Verified: `cargo test -p web --all-features pwa::tests` (3 tests), `npm run css:check` clean.
