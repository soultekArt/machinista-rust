# 0167 - Browser check `npm run navigation` and updated e2e expectations

Status: done
Phase: implement
Blocked by: 0164, 0166
Blocks: 0168
Plan: `SPEC/plans/0162-app-navigation-and-library-pages.md`
Prototype: `SPEC/html/home.html`, `SPEC/html/manage.html`, `SPEC/html/library.html`
Comments: none

## Scope

Prove the new navigation and functional pages in a real browser, and update existing expectations.

- Add `e2e/navigation.mjs` + `npm run navigation`: against the preview app and live host
  `machinista serve` fixture, check the shared top bar on `/`, `/manage`, `/library` and `/probe`;
  verify Dashboard/Manage/Library/Probe labels, hrefs, active `aria-current`, clicking each link
  from each page reaches a working page (single shell/frame, no nested preview bar), and that
  Manage still exposes its sign-in/setup flow.
- Verify `/library` with real fixture data through the proxy: Samples shows the Drums folder and
  the WAV/MP3 rows after opening it, audio preview sets the `/api/file` source, Projects lists
  `current.json`, Presets lists the Sound and Group fixtures, and downloads/preview respond
  through same-origin `/api/*`.
- Verify `/probe` shows the probe sections and shared bar; update `e2e/prototype.mjs` for the
  new four-entry top nav (including replacing the old "three section anchors" single-page
  assertion with the new page-nav assertion) while keeping the home prototype/panel checks
  green.
- Wire `npm run navigation` into `scripts/commit-gate.sh --full`/docs so the full gate covers it;
  update expected counts only when a check is genuinely added, and record screenshots under
  `e2e/screenshots/`.
- Ensure tests can start/reuse the library server as needed (skip clearly only with the stack
  env), with real exit codes.

## Acceptance tests

- `npm run check`, `npm run navigation` and `npm run lint` exit 0; every page route returns 200
  and every top-nav link reaches the expected page.
- The navigation check asserts active state, round-trip links, library populated tabs/preview,
  probe content, shared bar consistency and no horizontal scroll at 375/768/1280.
- Existing `npm run prototype` still passes after the nav expectation update; no test is
  weakened or deleted to pass.
- Screenshots are captured for all four pages at the review widths; `scripts/commit-gate.sh
  --full` includes the new check and passes.

## Outcome

Added `e2e/navigation.mjs` + `npm run navigation` (17 checks): shared bar and active state on
Dashboard inside the single preview shell; click-through Library → Probe → Manage → Dashboard with
no nested shell; fixture Samples folder/files, audio preview/download and Range 206 through the
proxy; Projects and Presets tabs with download links; Probe sections; Manage lifecycle content;
all four hrefs answer 200; all four direct pages show the shared bar with no horizontal scroll at
375/768/1280 (screenshots `e2e/screenshots/navigation-<page>-<width>.png`).
`e2e/lib.mjs` gained `ensureLibraryServer()` (reuses the dev-stack native server or starts
`target/debug/machinista serve` with `fixtures/library`) and now discards child stdout so an
unread pipe can never block the spawned servers (a real hang found and fixed during this ticket).
`e2e/prototype.mjs`'s single-page assertion now expects the four shared page links; `package.json`
adds `navigation` and lints it; `scripts/commit-gate.sh --full` runs it after `npm run check`.

Evidence: local `npm run navigation` 17/17 and `npm run check` 12/12 + 35/35 against a locally
spawned preview build; `npm run lint` clean. Full-gate run on the redeployed stack is recorded in
ticket 0168.
