# 0081 - Inspect lets controls through

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: none (review-tooling defect found in live mode)
Applies: review round 13, comment `lhl8erx363moill` (`#manage-setup`, `manage.setup`)

## Scope

In the app display with Inspect open, the picker swallows every click, so the page cannot be used
while reviewing (the setup form, a save, a toggle). The reviewer wants the page to stay usable.

- `crates/web/src/preview/picker.js` (and what `inspect.js` tells it): with Inspect active in the
  app display, a click on an interactive control reaches the page — links, buttons, inputs,
  `select`, `textarea`, `label`, `summary`, `[contenteditable]`, and anything inside them. Any other
  element still picks the nearest `data-proto` element for a comment, exactly as today.
- The exception: a component that is itself a control (the tarot card is a `<button
  data-proto="home.card">`) is still picked; otherwise its content could not be edited from Inspect.
  A control *inside* a component (the frame's Close, a link in a section) passes through.
- The picker must not break activation semantics: a click on a link navigates, a submit button
  submits, a field focuses and accepts typing; hover still highlights what a click would pick; a
  second click on a control never opens the comment box.
- The prototype display is unchanged (it is for inspecting, not using).
- Preview-only: the `preview` feature is compile-time, so prod is unaffected.
- `npm run check` stays green; its shell checks count their own records, so update the expected
  count if the new checks change it.

## Acceptance tests

- App display, Inspect open: clicking a text field focuses it and typing changes its value; clicking
  a button performs its action; clicking a link navigates. None of these opens the comment box.
- App display, Inspect open: clicking a non-control element (`#manage-title`, a field label excepted
  as it forwards to its control, a section wrapper) still opens the comment box for its
  `data-proto` element.
- With Inspect closed, nothing changes; the prototype display still picks on click.
- `npm run check` green and prod still serves no `/__preview/*`; screenshots or a recorded run in the
  Outcome.

## Outcome

Done (2026-11-19). `crates/web/src/preview/picker.js` no longer turns every click into a pick:

- A click on a control (links, buttons, inputs, `select`, `textarea`, `label`, `summary`,
  `[contenteditable]`, ARIA button/link/tab/checkbox/switch/combobox/menuitem, and anything inside
  them) reaches the page; the picker does not `preventDefault`, so focus, typing, navigation and
  submission behave normally.
- Any other element still picks its nearest `data-proto` component (the pair picker's rule is the
  same), so the sidebar and the comment flow are unchanged.
- Exception, found by `npm run content-editing`: a component that *is* a control stays pickable —
  the tarot card is a `<button data-proto="home.card">` — while a control inside a component (the
  frame's Close, a link in a section) passes through. Without this the card's three fields could
  not be edited from Inspect any more.

Evidence: `npm run prototype` 33/33 with "Inspect leaves form controls usable and unpicked"
(clicking the setup email field focuses it, typing lands, the sidebar stays on "Click an element…")
and "Inspect still picks a non-control element" (`#manage-setup`), plus the unchanged comment save
and archive records; `npm run content-editing` ok including "inspect: the picked card lists its 3
fields"; `npm run check` 12/12 + 33/33; `npm run card-video` ok; `npm run css:check` 0.
