# 0118 - Dim the shader ground so the card's glow reads

Status: done
Phase: prototype
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0112-element-backgrounds-and-shaders.md`
Comments: `6gt36ovnk82mguw` (home-hero)

## Scope

The comment: "Add a light dark filter on the shaders background, so the hue around the card is more
visible when hovered". The card's tan glow currently sits on a bright dune field and disappears.

- Add one light darkening layer over the shader ground: a canvas-coloured overlay at about 15%
  (`rgb(10 10 10 / 0.15)`) between the canvas and the content, or the equivalent brightness filter
  on the canvas. It covers the whole band evenly - this is not the band behind the title that 0116
  removed, and the title keeps its stroke-only treatment.
- The blur (2px, 1.03 overscale), the 0.3x drift, the reduced-motion still and the no-WebGL black
  band all stay as 0116/0117 left them.
- The effect is that hovering the card shows the gold glow more clearly against a slightly deeper
  ground. Verify by eye at 1440 and 390 (hover the card in the prototype) and keep the title's
  `contrast` passing.
- `SPEC/DESIGN.md` section 3 records the overlay value and its purpose.

## Acceptance tests

- The whole hero band renders at the same light dimming; there is no band or edge behind the title.
- Hovering the card, the tan glow is visibly more present than in the 0117 prototype, and the card's
  artwork is unchanged.
- The title, card and footer keep their contrast; the consistency run's `contrast` still passes and
  no new FAIL appears.
- `npm run prototype` and `npm run shots` keep their counts; `css:check` is clean.

## Outcome

Built: `rgb(10 10 10 / 0.15)` over the whole hero band via `.hero-ground::after`; the card's tan hover glow reads against the dunes. Evidence: `npm run prototype` 35/35, `npm run shots` 12/12, consistency `contrast` passes.
