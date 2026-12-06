# 0116 - Softer, slower hero shader without the title band

Status: done
Phase: prototype
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0112-element-backgrounds-and-shaders.md`
Comments: `k8pwra654yroeor` (home-hero)
Refines: 0110

## Scope

Three changes to the approved hero ground, from one comment: "Remove the dark band behind the
title, add slightly blurring effect on the shaders, slow the shaders scrolling too".

- **No band.** Delete `.hero-scrim` (the element and its rule). The title keeps `.text-outline`;
  strengthen the outline if the shader's brightest dune still swallows it (a wider edge and a
  short dark falloff), since the band was the contrast cover.
- **Slight blur.** Blur the canvas only, not the title or the card: a small blur (about 2px) on
  `.hero-ground canvas`, with a 1-2% overscale so the blurred edge never shows the page behind it.
  The still frame under reduced motion is blurred the same way.
- **Slower drift.** The camera advances with `iTime` in the GLSL; do not edit the artist's code.
  Scale the uniform in `SPEC/assets/shaders.js` (`TIME_SCALE`, about 0.4) so the flight slows by
  roughly 2.5x, and use the same scale for the still frame so app and prototype stay identical.
- `SPEC/DESIGN.md` section 3 loses the scrim sentence and records the blur and the time scale.
  Section 8 keeps the `effects-fit`/`gl-fallback` rows; if removing the band drops the checker's
  title contrast below 3:1, add a row there with this comment as the reason.

## Acceptance tests

- No `.hero-scrim` element or rule remains; the title reads clearly over the brightest frame at
  1440, 1024, 768 and 390 (visually and, if the checker can measure it, at least 3:1 with the
  outline).
- The canvas is visibly softened, the title and card are not; no soft, transparent edge at the
  band's sides.
- Over 10 seconds the dunes advance noticeably less than before (the factor is recorded); reduced
  motion still draws one frame, now blurred, and no second frame.
- `npm run prototype` and `npm run shots` keep their counts; `shader-lint`, `empty-visual` and
  `webgl` still pass; the consistency run's remaining findings are the recorded deviations.
- DESIGN.md sections 3 and 8 record the change.

## Outcome

Built: `.hero-scrim` removed, the title carries the stroke only; canvas blurred 2px at 1.03 scale; `TIME_SCALE` 0.4. Evidence: `npm run prototype` 35/35, `npm run shots` 12/12, consistency `contrast` passes.
