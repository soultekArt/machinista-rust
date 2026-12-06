# 0110 - Hero desert-sand shader background

Status: done
Phase: prototype
Blocked by: none
Blocks: 0113
Plan: `SPEC/plans/0030-soultek-home.md`
Found by: review comment `2j6or3fuxbolea6` (run r003, view `index`, element `home-hero`)
Source material: *Desert Sand* by Shane, https://www.shadertoy.com/view/ld3BzM. The GLSL goes to
`SPEC/assets/shaders/sand.glsl` (served at `/static/shaders/sand.glsl`) and is listed in
`SPEC/assets/shaders/manifest.json`; the upload at `shaders/sand.glsl` is moved there.
Licence note: Shadertoy's default is CC BY-NC-SA 3.0; attribution is required and the port's colour
work stays share-alike. Confirm the terms with the author before promoting to prod if in doubt.

## Scope

The comment: change the hero background to the linked shader, give the title a dark outline so it
stays legible, and make the background take the whole width of the screen. The decisions below were
taken with the developer on 2026-11-28.

- `SPEC/html/index.html`: a WebGL canvas sits behind `#home-hero` and paints the supplied GLSL.
  It is full-bleed horizontally (the hero breaks out of `main`'s `max-w-6xl` column for the
  background layer only) and runs from just under the header rule to the fold, so the hero band
  alone is shader - the header and footer stay on the canvas.
- **Self-hosted, no third party.** The GLSL is served from `SPEC/assets/shaders/sand.glsl`
  (`/static/shaders/sand.glsl`), registered in `SPEC/assets/shaders/manifest.json`, and painted by
  one shared renderer (`/static/shaders.js`) that the app reuses in 0113; no Shadertoy iframe, no
  runtime request to shadertoy.com. The uploaded shader is the source; it must not be invented,
  regenerated or approximated. Keep the author's attribution in a comment beside the code.
- **Title legibility.** `#hero-title` gets a dark outline sized to the display face, plus a soft
  dark scrim behind the title band only. No overlay on the rest of the shader; the tarot card keeps
  its own black frame and gold border.
- **Motion and fallback.** `prefers-reduced-motion: reduce` draws one still frame and stops.
  Without WebGL the canvas is not created and the band stays `brut-canvas`; layout is unchanged.
- **Checks stay comparable.** The shader exposes a deterministic still (one frame at a fixed time
  and size), used under reduced motion, so the app-vs-prototype comparison does not diff noise.
- **DESIGN.md, deliberately (rule 7).** Section 2's anti-patterns currently forbid gradients as
  decoration and shadows on text; record this exception with its reason and the comment id. Add
  the hero band's shader rule to section 3 next to `home.hero`, including the scrim and outline.

## Acceptance tests

- At 320, 375, 768 and 1440 the shader spans the full viewport width with no horizontal scroll, and
  the hero content column, title and card keep their current geometry.
- The shader band starts below the header rule and ends at the fold; header and footer are not
  covered.
- The title is legible against the shader's brightest frame: measured contrast of the text (with
  its outline and scrim) against the pixels immediately behind it meets WCAG AA large-text (3:1).
- With `prefers-reduced-motion: reduce` exactly one frame is drawn and no further frames are
  requested; with WebGL unavailable no canvas is created and no console error is raised.
- `npm run prototype` and `npm run check` pass; the frozen frame is identical between app and
  prototype once 0113 lands.
- DESIGN.md section 2 and 3 record the exception and the hero rule.

## Outcome

Built 2026-11-28: `SPEC/assets/shaders/sand.glsl` (moved from the upload), `manifest.json` and one shared WebGL2 renderer; the hero band is full-bleed with the title stroke. Visually refined by 0116-0118. Evidence: `npm run prototype` 35/35, `npm run shots` 12/12.
