# 0048 - Card flips, fades, expands into the video

Status: done
Phase: prototype
Blocked by: 0047
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `3dc573xv6dmub8w` (card-video), `h2r1x2met3y2b9d` (tarot-card), `qrltqqrqp3lcyso` (tarot-card)

## Scope

One transition, stated as a sequence, replacing today's "card stays visible under an absolute panel":

1. **Flip.** The card turns on its Y axis to its black back — the gold inner border and the gradient
   edge stay with it throughout.
2. **Fade.** The back fades to black; only the borders remain.
3. **Expand.** That black frame grows to 16:9 and takes the header's content width — the same left
   and right edges as the wordmark and "Get in touch" (`max-w-6xl` inner width), grown downward from
   the card's position.
4. **Play.** The video appears inside the frame once the expansion ends, then plays.

Rules:

- **The card is not visible while the video is open** (currently it shows behind the panel). It is
  hidden for the open state and returns, face up, when the video closes.
- **The title does not move**: it stays where it is and returns to the same place (it never shifts
  during the sequence).
- Closing reverses the sequence: video unmounts (playback stops), frame shrinks to the card, card
  flips back face up; focus returns to the card.
- `prefers-reduced-motion`: flip and expansion become instant (no 3D, no scaling), the card is still
  hidden while open.
- The prototype shows the four states as `data-state` values with the CSS for each; the timed
  animation is implement-phase work.

## Acceptance tests

- Open state: card not visible; frame is 16:9 and its left/right edges equal the header content
  edges at 1280 and 390.
- Title's bounding box is identical before and during the open state.
- Four states exist in the markup (`rest`, `flipped`, `faded`, `open`), each with its CSS.
- Reduced-motion variant documented and no animation runs under it.
- `npm run prototype` stays 27/27.

## Outcome

Four states implemented in the prototype (`rest`, `flipped`, `faded`, `open`) with the card hidden in
`open` and the frame in the flow. Measured: frame edges equal the header content edges exactly
(96/1088 at 1280, 32/704 at 768, 16/358 at 390), the frame fits the viewport at all three, the title's
box is unchanged, and `prefers-reduced-motion` reaches `open`/`rest` instantly. Prototype suite 27/27.

## Note

While translating the state machine into the app (ticket 0034), the browser check showed the open
frame did not take the header's content width: as a flex item, `w-[calc(100%+2rem)]` shrank to its
content (400px). `shrink-0` is now on `#card-video` in `SPEC/html/index.html`; the frame measures
96..1184 at 1280, the same edges as the wordmark and "Get in touch". The four states and their
timings are unchanged.
