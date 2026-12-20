# 0149 - Read-only library page prototype (`SPEC/html/library.html`)

Status: done
Phase: prototype
Blocked by: none
Blocks: 0159
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: `SPEC/html/library.html`
Comments: none

## Scope

Write the visual spec for the native binary's read-only browser library as one standalone HTML
page, using the dark studio web tokens in `SPEC/DESIGN.md` section 2 and the shared
`/static/tailwind.css` + `/static/motion.css` stylesheets. It is static: sample data only, no
backend and no network calls.

- **Root (`library`)** with header (`library-header`), a single `h1` (`library-title`),
  `READ-ONLY LIBRARY` status/label (`library-status`), tab strip (`library-tabs`: Samples,
  Projects, Presets), main content and footer (`library-footer`).
- **Samples (`library-samples`)**: source selector (SD CARD read-only), parent button, refresh,
  breadcrumbs, file table with folders and `.wav`/`.mp3` rows (name, size, actions), audio preview
  player, download link, item count, and the empty/loading/error states. No upload dropzone, new
  folder, move or delete controls.
- **Projects (`library-projects`)**: refresh, saved-project table (name, current marker/id, saved
  time, size), JSON download link, and the read-only explanation; no upload, delete or edit.
- **Presets (`library-presets`)**: kind filter (All / Sounds / Groups), refresh, preset list
  (kind, name, location, size), JSON download link; no upload/edit/delete.
- **States**: populated, empty, loading and error (message slot with `role="status"`/`alert`) are
  represented and labelled; sample rows are marked as sample data.
- **Accessibility and layout**: landmarks, one `h1`, keyboard reachable controls with visible focus,
  controls at least 42px high, AA contrast, readable and without horizontal scroll at 375, 768 and
  1280.
- **Ids**: every commentable element uses the stable ids in DESIGN.md section 3
  (`library`, `library-header`, `library-title`, `library-status`, `library-tabs`,
  `library-samples`, `library-projects`, `library-presets`, `library-footer`).

The native server implementation in 0159 translates this page; there is no second HTML copy.

## Acceptance tests

- `SPEC/html/library.html` opens at `/__preview/prototype/library` and is styled by
  `/static/tailwind.css`; no network font, CDN or backend request.
- Every id in DESIGN.md section 3 exists exactly once in the file; one `h1`; no horizontal scroll
  at 375, 768 and 1280.
- No upload, drag-and-drop upload, folder create, move, delete, LV2, synth, stems, chords or
  other write/mutating control appears.
- Samples, Projects and Presets each show populated and empty states; error/loading slots exist.
- Role colours are paired with text labels; no colour-only status; no marketing hero or
  fake product UI.
- The design review records screenshots and any accepted deviations in `SPEC/DESIGN.md` section 8.

## Outcome

Implemented `SPEC/html/library.html` as the standalone read-only library visual spec. It has the
header/title/status/tab strip, Samples/Projects/Presets panels with populated, empty, loading and
error states, sample preview/download rows, project and preset JSON lists, and a 270px library
details sidebar; tabs and states work with the preview bar's state chips and `?tab&state` query
links, with no backend calls. All nine DESIGN.md section 3 ids (plus the shared `main-content`
landmark) exist exactly once.

Evidence: `npm run prototype` passed 35/35, `npm run check` passed (shots 12/12 and prototype
35/35), `npm run css` / `npm run css:check` passed, custom Playwright checks confirmed no
horizontal overflow at 375/768/1280, all 12 tab/state combinations show the right panel and
state, and screenshots were captured at `e2e/screenshots/library-{1280,768,375}.png`, plus
`library-projects-1280.png`, `library-presets-empty-1280.png` and
`library-samples-loading-375.png`. The design-taste consistency checker was run against
`/__preview/prototype/library` (71 FAIL, 20 WARN); every remaining FAIL/WARN is the app-UI
deviation category recorded in `SPEC/DESIGN.md` section 8 (or a false positive from the product's
"sample" domain word), and the actionable findings (missing visible select labels, audio focus
ring, mobile table overflow, tap sizes, skipped-link/aria text, repeated action wording,
horizontal scrollers) were fixed before handover.
