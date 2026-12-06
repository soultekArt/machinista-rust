# 0117 - Clean title outline, slower drift

Status: done
Phase: prototype
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0112-element-backgrounds-and-shaders.md`
Comments: `zqg5br1nd8ir8xe` (home-hero)
Refines: 0116

## Scope

The comment: "Fix the aliasing issue on the title and make the characters clearer and slow the
shader a bit". The title sits directly on the shader since 0116 removed the band.

- **A clean outline.** The eight hard `text-shadow` copies produce staircase edges around the
  display face at 64px and a muddy look on phones. Replace them with an anti-aliased stroke that
  paints behind the fill: `-webkit-text-stroke` at the canvas colour plus `paint-order: stroke fill`
  (2px below 768, 3px at 768 and up, matching the current edge weight). Keep one soft, blurred
  shadow for the falloff, not the hard copies. The glyph counters stay open and the letters keep
  their width; the title still reads as Cinzel Decorative.
- **Slower drift.** `TIME_SCALE` in `SPEC/assets/shaders.js` drops from 0.4 to 0.3 (about a third
  slower again). The artist's GLSL stays untouched; the still frame is unaffected.
- **No band returns.** The title stays on the shader with the outline alone; no scrim.
- `SPEC/DESIGN.md` section 3 records the stroke technique and the new time scale.

## Acceptance tests

- At 1440 and 390 a zoomed screenshot shows smooth letter edges: no stair-stepping on the outline,
  no filled-in counters, no thicker-than-asked stroke. The title is as legible as the 0116 version
  over the brightest dune, and the checker's `contrast` still passes (or the recorded deviation
  covers it).
- The stroke is behind the fill in the browsers the site supports; a browser without
  `paint-order` support still renders the title readably (the fallback is the fill plus the soft
  shadow).
- Over 10 seconds the dunes advance slower than 0116's 0.4x; reduced motion still draws one frame
  and no second frame.
- `npm run prototype` and `npm run shots` keep their counts; `css:check` is clean.

## Outcome

Built: `-webkit-text-stroke` + `paint-order: stroke fill` (3px phones, 6px from 768) with one soft shadow; `TIME_SCALE` 0.3. Verified paint order in the browser; counters stay open at 390. Evidence: `npm run prototype` 35/35, `npm run shots` 12/12.
