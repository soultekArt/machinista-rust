# 0120 - Port the card's darkening opening to Dioxus

Status: done
Phase: implement
Blocked by: 0119
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`
Follows: review comment `cv2pgxjwdmegkic` (tarot-card), via 0119

## Scope

0119 changed the prototype's opening to turn -> darken and fade -> expand -> content, with the card's
gold contour gone before the frame grows. The shared CSS in `crates/web/tailwind.css` already
carries the new rules; this ticket makes the Rust state machine drive them at the same beats.

- `crates/web/src/pages/home.rs`: the opening sequence's timings become turn 0-300ms, fade
  300-500ms, expand 500-780ms, content 780-900ms, with focus moving to the dialog's Close control
  once the expansion lands (not before). The card is not hidden until the fade has finished; the
  embed still mounts only after the expansion (0054).
- Close keeps its current walk back (collapse 200ms, card returns face up) and its focus return;
  Escape is unchanged.
- `e2e/card-video.mjs`: its timings and state assertions follow the new sequence (the old overlap
  is no longer true); the record count stays in step if records change.
- Reduced motion still reaches `open` in one step, with no fade and no expansion.

## Acceptance tests

- The e2e card check asserts: `flipped` at the click, `faded` at about 300ms with the card's border
  reading the canvas colour, `open` at about 500ms when the card is transparent, content visible
  only after the expansion, and focus on Close afterwards; close and Escape return to the card.
- No gold card contour is visible at or after the start of the expansion (frame captures).
- `cargo test -p web --all-features` covers the sequence constants/states; clippy and fmt clean.
- `npm run card-video` passes after `./scripts/dev-stack.sh --build`.

## Outcome

Implemented 2026-11-29. `OPEN_SEQUENCE` is 0/300/200 (open at 500ms), `EXPAND_MS` is 280, and focus moves to the Close control after the expansion lands. `e2e/card-video.mjs` follows the new beats: the card's last faded frame is below 0.3 opacity, no expander shows while the card is visible, the frame opens at about 500ms, and the fps check measures the turn plus expansion (p95 17ms). Reduced motion still opens instantly.
