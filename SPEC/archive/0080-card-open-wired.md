# 0080 - Card open sequence wired into Dioxus

Status: done
Phase: implement
Blocked by: 0079
Blocks: none
Plan: none (follows 0079)
Applies: 0079 (comment `mp3re66y1s3ivao`)

## Scope

- `crates/web/src/pages/home.rs` writes the same states at the same times as 0079's prototype
  script, so the Dioxus app and the prototype open the card identically (the stylesheet and its
  keyframes are shared already).
- The embed is still created when the expansion lands, the title never moves, and closing and
  reduced motion behave as 0079 leaves them.
- `e2e/card-video.mjs` gains the overlap assertion 0079 defines (expander starts while turning,
  whole open about 350ms), so a future timing drift fails the suite instead of passing silently.
  Its own record count moves with it.

## Acceptance tests

- The app and the prototype produce the same timeline: same states, same total duration, expander
  moving during the turn (measured in the browser).
- `npm run card-video` green with the new record; `npm run check` green.
- `cargo fmt --check`, clippy `-D warnings` and both test sets green.

## Outcome

Done (2026-11-19). The app opens the card the way 0079's prototype does: `OPEN_SEQUENCE` is
0 / 150 / 180ms (open at 330ms), `EXPAND_MS` is 0 (the expansion has landed by open), the frame is
mounted from `flipped` (`frame_mounted`), and `#card-video` is the same absolute overlay with the
frame under the card (`z-index: 10` vs 20) until `open` takes it to 40. `card-inner` turns in
300ms. The stylesheet's expand/contract step is contracted: the 0054 `:not(.card-overlay)` rules and
the marker class are gone, one set of rules serves prototype and app.

Test-first: new assertions failed first — `the_open_sequence_overlaps_the_turn_and_the_expansion`
(app steps 330ms, CSS `card-back-expand 280ms 40ms`, `card-content-in 120ms`, prototype script
150/330 and `duration-[300ms]` as one timeline) and `frame_mounted` from `flipped`;
`the_open_frame_has_no_title_and_one_edge` now pins the overlay classes.

Live (`npm run card-video`, all records ok): the expansion starts at 61ms while the card is at -79°
(expander 414px vs card 371px), the whole open is 344ms, the embed is absent in all 20 pre-open
frames and mounts at open, and is requested 340ms after activation; p95 frame time 23ms; close still
never turns back and focus returns. `npm run check` 12/12 + 33/33, `npm run css:check` 0, fmt 0,
clippy 0, tests 50/56.
