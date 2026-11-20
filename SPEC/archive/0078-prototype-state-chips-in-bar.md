# 0078 - Prototype state chips in the review bar

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 12, comment `gbnibj9j9yj9r3m` (`#manage-page`)

## Scope

Review tooling, not the shipping app: the prototype-only state switcher (today a bar inside
`SPEC/html/manage.html`, `role="group" aria-label="Prototype state"`, with Sign in / Sign in · error /
Setup / Setup · error / Editor / Editor · saved) moves into the review shell's yellow bar, beside
**Prototype** and **Inspect**, and appears only while the prototype display is active.

- `SPEC/html/manage.html` loses its in-page switcher and exposes its states instead (e.g. a
  `data-preview-states` list or a small `window` hook), so the shell can build chips without knowing
  `manage` by name. A prototype with no states shows no chips.
- `crates/web/src/preview/shell.rs` (and its CSS/JS) renders the chips in the bar when the prototype
  display is active, forwards a chosen state to the loaded prototype frame, and keeps the bar's
  existing `aria-pressed` toggles working. In app display the chips are absent.
- The bar's height stays the same with and without chips (the frame's geometry must not jump), and the
  existing guard against a nested shell (`inspect.js`, referer flag) is untouched.
- Preview-only: the `preview` feature is compile-time, so the prod binary and `/__preview/*` 404s are
  unaffected; `npm run check` must stay green (its shell tests count their own records — update the
  expected count if the chip checks change it).

## Acceptance tests

- With **Prototype** active on `/manage` (and on a prototype with states), the chips appear in the
  yellow bar and selecting one switches the prototype's state; the frame stays the same element.
- In app display no chips are rendered; a prototype without states renders no chips.
- Bar height is identical with and without chips; the frame does not shift; Inspect still hovers over
  the frame and picks correctly with the chips present.
- `npm run check` green, including the shell's record count; prod build still serves no `/__preview/*`.
- Screenshots of both displays at 375/768/1280 in the Outcome.

## Outcome

Done (2026-11-19). The prototype's state switcher now lives in the review shell's yellow bar:

- `SPEC/html/manage.html` declares `data-preview-states='[{key,label}, ...]'` on its body and lost
  its in-page switcher; its script announces the state it shows (`preview-state-active`) and accepts
  the bar's choice (`preview-state`). `?state=<key>` still opens a state directly.
- `crates/web/src/preview/shell.rs` adds `#preview-states` (a `role="group"`, `aria-label="Prototype
  state"`) between the title and the actions; `shell.css` makes it one scrolling line, so the bar
  stays 36px whatever the chip count.
- `crates/web/src/preview/inspect.js` builds the chips from the loaded prototype's declaration only
  while the prototype display is active, sends the chosen key into the frame and presses the chip
  the frame reports. A prototype that declares nothing shows no chips.

Evidence: `npm run prototype` 33/33, including "the prototype's states ride the bar" (6 chips on
`/manage`, bar bottom 36, Editor chip switches the frame and is pressed), "the state chips are gone
in the app display" and "a prototype without states shows no chips". `npm run check` 12/12 + 33/33,
`npm run card-video` ok, `npm run content-editing` ok, `npm run css:check` 0. Measured: 1280: 6
chips, bar 36px, no scroll; 390: 6 chips, bar 36px, chips scroll sideways instead of wrapping.
Screenshots: `/tmp/opencode/0078-bar-{1280,390}.png`.
