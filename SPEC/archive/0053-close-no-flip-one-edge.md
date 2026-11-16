# 0053 - Close without a flip, and the frame keeps the expanded card's edge

Status: done
Phase: prototype
Blocked by: 0049
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `jywzgrc358gzvw1` (tarot-card)

## Scope

Two changes to the transition built in 0049.

**1. Cancel the flip on close.** Opening still turns the card once. Closing must not turn it back:
after the back has collapsed to the card's rectangle, the card appears **face up** in one step. The
close sequence becomes `faded` (collapse, 200ms) → `rest` (face up); the `flipped` stop and the
500ms turn-back are gone. Focus returns to the card as before.

**2. One edge, not two.** While the back grows, the frame must not draw a border of its own: the
expanded card's gradient edge + gold inner border *is* the frame's edge. That means:

- `#card-video` has no `border-2` and no field of its own when the expander is present
  (`:has(#card-expander)`); the expander supplies the black field and the edge.
- The expander no longer dissolves at the end of the growth: it stays as the frame's edge and
  field. The frame's content (top bar + video) fades in **above** it, inset by the edge thickness
  (6px = 4px gradient + 2px inner border), so the final frame looks exactly like the expanded card.
- The delayed frame border (`card-frame-edge`) goes away with the border.
- Closing hides the content and collapses the back (200ms) into the card; the card then appears
  face up. Nothing stays at full width, and no second edge appears at any point.

The app follows in `implement` (0034): it must keep the frame mounted through the close's `faded`
step, and its close sequence loses the `flipped` step.

## Acceptance tests

- Sampling `#tarot-card .card-inner`'s rotation over a full open/close: 0 → 180 exactly once, and on
  close the card reappears at 0° without any intermediate angle.
- On close the card's content is the artwork (not the black back) from its first visible frame.
- Across the open sequence, the frame has exactly one visible edge: `#card-video`'s computed
  `border-width` is 0 while the expander is present, and the expander's box reaches the frame's box.
- The frame's content sits 6px inside the expander's outer edge, and its opacity is 0 until the
  expansion lands, then 1.
- Close and Escape still return focus to the card; reduced motion remains instant.
- `npm run card-video` (extended in `implement`) covers the single turn and the close without a flip.

## Outcome

Both changes are in the prototype and the shared `crates/web/tailwind.css`:

- **Close.** The script's close is `faded` -> `rest` at 200ms; the `flipped` stop and the 500ms
  turn-back are gone. Sampled at 60fps, the card is hidden from the first close frame and reappears
  at 0 degrees in one step (angles seen while visible on close: only 0).
- **One edge.** `#card-video` has no `border-2` and no field of its own (`p-[6px]` only). The
  expander no longer dissolves: `card-back-expand` holds it at the frame's box (`100%`), and the
  content (Close bar + 16:9 video) fades in above it at z-30, inset by 6px = 4px gradient + 2px
  inner border. The `card-frame-edge` keyframes and the close-time transparent-field override are
  deleted.
- **Reduced motion.** The expander is no longer `display:none` (it is the frame's edge); it is
  placed at the frame's box with no animation, and the content is visible at once.

Evidence: expander and frame boxes equal at 1280 (96..1184, h 651) and 375 (16..359); the content
rect is exactly 6px inside the expander on all four sides; first `open` frame content opacity 0,
final 1; frame `border-width` 0px; Escape and Close return focus to the card; no horizontal scroll
at 1280 and 375. Screenshots `e2e/screenshots/0053-open-{1280,375}.png`.
