# 0119 - The card darkens and fades before the frame expands

Status: done
Phase: prototype
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `cv2pgxjwdmegkic` (tarot-card)
Supersedes: the opening timings of 0079 and the back's contour during the transition (0053)

## Scope

The comment: "When clicked, the countour of the cards are still visible when the card is
transitioning to the video. The expected behaviour, the card turn dark with with a fadout before
expanding to the size of the video frame."

Today the expander starts 40ms into the turn and grows behind the card, so the card's gold border
and gradient edge stay visible while it happens. Change the sequence to read as:

1. **Turn** (0-300ms): the front turns once to the black back, as now.
2. **Darken and fade** (300-500ms): the card's contour goes with it - the gold border and the
   gradient edge fade to the canvas black as the card's opacity falls to 0. The hover glow fades
   too. Nothing gold is left around the card.
3. **Expand** (500-800ms): `#card-expander` grows from the card's rectangle to the 16:9 frame, its
   own gold edge appearing as it becomes the frame (0053's frame edge stays).
4. **Content** (800-950ms): the frame's content fades in and focus moves, as now.

- The prototype's inline state machine and the shared rules in `crates/web/tailwind.css` carry the
  new timings; `data-state`/`data-dir` keep their four states and their names, with `faded` now
  meaning "dark card, contour gone, fading out".
- Reduced motion stays instant (no turn, no fade, no expansion). Close keeps its current walk back
  and focus return; Escape still closes.
- `SPEC/DESIGN.md` section 3's opening rule is rewritten: it currently records the one overlapping
  330ms move (0079) and the back as the frame's field; the new sequence replaces the overlap with
  turn -> fade -> expand and records the total. The app port updates the Rust sequence and
  `npm run card-video`, whose timings assert the old overlap (implement).

## Acceptance tests

- Frame-by-frame captures at 60fps (or the prototype's step timings) show no gold card contour at
  any point after the turn starts; the card is black and fades out before the expander begins.
- The expander starts from the card's rectangle only after the card is fully transparent; the frame
  keeps its gold edge and 6px inset once expanded.
- Total opening about 950ms; the card's box, hover and the closed state are unchanged. At 375 and
  1440 there is no layout shift, no horizontal scroll and no flash of the page between fade and
  expand.
- Reduced motion: one step to the open frame. Close: unchanged, no flip, focus returns to the card.
- `npm run prototype` and `npm run shots` keep their counts; DESIGN.md section 3 records the new
  sequence and what it supersedes.

## Outcome

Built: turn 0-300ms, card contour to canvas and fade 300-500ms, expander fades in as it grows 500-780ms, content 780-900ms. Measured states: faded at 301ms, open at 505ms from the card's 371px rectangle; no card contour in the expansion. App port: 0120.
