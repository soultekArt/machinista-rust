# 0049 - One flip, then the black back expands into the frame

Status: done
Phase: prototype
Blocked by: none
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `3ah8kfr1cq349gh` (tarot-card)

## Scope

The reported defect is a state bug: `rotateY(180deg)` is declared for `flipped` and `open` but not
`faded`, so when the state advances the card rotates **back** to 0° during the fade (measured
158° → 100° → 64° → 38°), then disappears. The card must turn exactly once.

The transition becomes:

1. **Flip, once.** The card turns on its Y axis to its black back; the gold inner border and the
   gradient edge stay with it. The rotation is held through `flipped`, `faded` and `open` — no
   reverse turn at any point.
2. **Expand, from the back.** The black back stays visible and grows from the card's rectangle
   (827:1470, 371×660 at 1280×900) to the 16:9 frame at the header's content width (96..1184 at
   1280). No rotation during this phase. Only the black field with its gold border and gradient
   edge is visible while growing.
3. **Fade in.** Once the frame has landed, its title bar and the video area fade in (the embed is
   created at that point). The video does not play before the frame is in place.
4. **Close** reverses it: content fades out, the frame shrinks back to the card's rectangle, the
   card turns face up, and focus returns to it.
5. `prefers-reduced-motion`: every state is reached instantly, with no turn and no growth.

`SPEC/DESIGN.md` section 3 ("Activating the card runs one transition…") is updated to state the
one-turn rule and that the expansion grows the back into the frame, and keeps "the title never
moves". The prototype's script in `SPEC/html/index.html` and the shared state CSS in
`crates/web/tailwind.css` change together (one stylesheet for both).

## Acceptance tests

- Instrument the card at 60fps: the computed `rotateY` goes 0 → 180 once and never decreases; the
  card is `display:none`/absent only once the frame is at full width.
- The frame's box before the fade-in has the card's width and horizontal centre; after it, its
  left/right edges equal the header's content edges, and it is 16:9.
- The frame's title bar and video area are opacity 0 until the expansion ends, then 1.
- `#hero-title`'s bounding box is unchanged for the whole sequence.
- Close and Escape reverse it, and the card's face is visible again at rest.
- No horizontal scroll at 375; reduced motion reaches `open` in the same frame as the activation.
- `e2e/card-video.mjs` extended to assert the single turn and the two expansion boxes; `npm run
  check` stays green.

## Outcome

The prototype runs the sequence in `SPEC/html/index.html` with the state CSS in
`crates/web/tailwind.css` (shared, so the app follows in 0034):

- **One turn.** `rotateY(180deg)` is now declared for `flipped`, `faded` and `open`. Sampled at
  60fps, the angle goes 0 -> -180 once and stays; it never returns (the old reverse turn came from
  `faded` matching no rotate rule).
- **The back is black.** The flip never showed the back: `overflow-hidden` on `.card-inner` forces
  `transform-style: flat`, so `backface-visibility` did nothing and the front artwork showed
  mirrored. Removing the overflow (the faces are absolutely positioned and rounded themselves)
  gives a real black back with the gold border and gradient edge.
- **Expansion.** A decorative `#card-expander` (the back, `aria-hidden`) starts exactly on the
  card's rectangle and grows, centred, to the frame's box: measured start `454,211,371x660` (the
  card) and end `98,215,1084x651` (the frame) at 1280; `32,204,311x572` -> `18,374,339x232` at 375;
  `32,201,256x460` -> `18,330,284x201` at 320. The frame's own border stays transparent until the
  back lands (`card-frame-edge`), and its title bar and video fade in from opacity 0 at 400ms.
- **Direction.** `data-dir` on `#home-hero` (`open`/`close`) selects the collapse: on close the
  frame's field, border and content step aside and the back shrinks to the card's box in 200ms,
  then the card returns black-side up and flips face up at rest.
- **Reduced motion.** The expander is `display:none`, the frame content has no delay, and the card
  reaches `open` in the same frame (verified with `reducedMotion: "reduce"`).

Evidence: `npm run prototype` 28/28. `npm run shots` 10/12 - the two failures are the app's h1 in
ticket 0050 (expected until `implement`); nothing else drifts. Motion, close and reduced motion
checked frame by frame in the browser; screenshots `e2e/screenshots/transition-*.png`.

The app still uses the old scale-in and the mirrored flip; 0034 ports this (expander markup,
`data-dir`, `container-type`, the `.card-inner` overflow fix and the h1 class).
