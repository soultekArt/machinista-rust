# 0045 - Interaction works inside the review frame

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `76zhuhvyeihol3t` (subscribe-form), `87j57aohzly07ln` (tarot-card)

## Scope

Both comments reported the same defect: in the preview shell nothing interactive worked — the
subscribe checkbox did not toggle and the card did not open the video.

Diagnosis: the picker script was rendered **inside the app's own document** (`script {
dangerous_inner_html }` in `App`'s frame branch). An extra node in the hydrated tree desyncs
Dioxus's hydration indices, so the click handlers were attached to the wrong nodes. Moving the
picker out fixed both symptoms. The same investigation showed Dioxus's router rewrites the URL and
drops `?__preview_frame=1`, which the picker's history guard had been masking.

## Change

- `App` renders only the page in the frame: no picker, no extra node.
- The review shell (`inspect.js`) injects the picker into the frame document (`/__preview/picker.js`)
  and patches `history.pushState`/`replaceState` to keep `?__preview_frame=1`.
- New route `GET /__preview/picker.js` (preview feature only, `no-cache`).
- The raw prototype still gets the picker server-side (`with_picker`), which is safe: it is not a
  hydrated document.

## Acceptance tests

- In the shell: clicking the card opens the 16:9 frame; Escape and Close dismiss it; the consent
  checkbox toggles.
- The frame URL keeps `__preview_frame=1` after Dioxus's first client-side render.
- The app document served at `?__preview_frame=1` contains no picker script.
- `npm run check` 12/12 + 27/27, `npm run subscribe-states` 5/5.

## Outcome

Fixed and verified in the browser inside the shell: with Inspect closed the card opens the video and
closes again, the consent checkbox toggles, and the frame stays at `/?__preview_frame=1`. With
Inspect open, a click picks the element instead (the granular-picking decision), and the picker now
asks the shell for its mode, so a reloaded frame is never stuck off. Suites: 12/12, 27/27, 5/5.

## Note (round 6)

The release client bundle hydrates before the frame's `load` event, so Dioxus's router rewrote the
frame URL (dropping `?__preview_frame=1`) *before* the picker installed its history guard; the guard
only covered later writes. `inspect.js` now re-applies the flag to the current URL on every frame
load, which is what the invariant asks for. A new browser record pins it ("the app frame keeps the
review flag"); `npm run check` is 28/28 shell with a `dx build --web --release` client.
