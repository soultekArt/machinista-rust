# 0111 - Port the hero shader to Dioxus

Status: cancelled - absorbed by 0113 (plan 0112): the background becomes a content field, so the
hero's app port is part of that ticket, not a one-off
Phase: implement
Blocked by: 0110
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`
Superseded by: plan `SPEC/plans/0112-element-backgrounds-and-shaders.md` and ticket 0113
Follows: review comment `2j6or3fuxbolea6` (element `home-hero`), via 0110

## Scope

Translate the prototype approved by 0110 into the app. The prototype is the visual source
(ADR 0003); this ticket adds no new visual decision.

- `crates/web/src/pages/home.rs`: a canvas behind `#home-hero` rendering the same GLSL, mounted with
  the home page. The hero section gets the full-bleed treatment and the title outline/scrim exactly
  as the prototype has them.
- The shader runs in the wasm client: initialise a WebGL1 (or WebGL2 with a WebGL1 fallback)
  context, cap device pixel ratio (2 at most, lower on narrow viewports), and size the drawing
  buffer to the canvas's CSS box.
- **Stop drawing when it is not seen.** Pause the frame loop while the card's video frame is open
  (the modal covers the hero) and while the document is hidden; resume when it closes or becomes
  visible again. No timer or RAF continues after the canvas is removed.
- **Same fallbacks as the prototype.** `prefers-reduced-motion: reduce` renders one still frame and
  stops; a missing WebGL context leaves the black band and logs nothing to the console as an error.
- The GLSL source stays identical to `shaders/sand.glsl`; if the prototype inlined a /static script,
  serve the same file so app and prototype cannot drift.
- Update DESIGN.md only if the port reveals a fact the prototype did not record (it should not).

## Acceptance tests

- `npm run check` passes with the shader's frozen frame identical between app and prototype at the
  measured sizes; the existing card and shell checks keep their counts.
- With the video frame open, the shader's frame counter stops advancing; it advances again on close.
- With `prefers-reduced-motion: reduce` the app draws one frame only; with WebGL disabled no canvas
  exists and the hero is `brut-canvas`.
- `cargo test -p web --all-features` covers the rendered hero markup (canvas present, aria-hidden,
  no text content) and passes; clippy and fmt are clean.
