# Plan 0112 - Element backgrounds and the shader library

Status: done (2026-11-29); tickets 0110, 0113, 0114, 0116-0118, 0120 archived
Date: 2026-11-28
Source: the developer's request of 2026-11-28 (tech tickets for adding shaders and backgrounds, and
an Inspect control that chooses an element's background), review comment `2j6or3fuxbolea6`
(`home-hero`) and its ticket 0110.
ADRs: 0003 (prototype is the visual source), 0004 (Dioxus), 0006 (content rows, not columns),
0009 (the application owns its registry). No new ADR: this is a new field kind over the existing
`page_content` rows, not a new storage model.

## Goal

An element's background becomes content, chosen like any other field: **none**, one of the
DESIGN.md colour tokens, an uploaded image, or a shader from a small library. The developer picks it
in Inspect (and `/manage` edits the same value); the prototype and the app render the same GLSL
through the same renderer, so the two cannot drift.

The hero's desert-sand background from the review comment is the first configured element, not a
special case in the code.

## Decisions

1. **Only registered anchors.** A background is an ordinary content field
   (`hero.background`, `footer.background`, ...) whose `FieldKind` is `Background`. It shows in
   `/manage` like every other field and in Inspect on the anchors that own one. A new element
   opts in with one registry row; arbitrary picked nodes do not get a background store of their own.
2. **One value, four modes.** The stored text is `none`, `color:<token>`, `shader:<key>` or
   `image`; an `image` row keeps its upload in the existing `asset` column. No PocketBase migration:
   `page_content.value` and `page_content.asset` already exist, and the read layer resolves the
   row to a mode plus, for an image, its versioned `/content/media/...` URL.
3. **The app owns the options.** The allowed colours (the DESIGN.md tokens that read as a
   background) and the shader keys live in the application registry, never in the template
   modules. Validation refuses a token or shader that is not on those lists, in `/manage` and in
   the preview save path alike.
4. **One shader home.** GLSL lives in `SPEC/assets/shaders/<key>.glsl` (served at
   `/static/shaders/...`), listed in `SPEC/assets/shaders/manifest.json` with its key, label and
   file. `shaders/sand.glsl` moves there once it has content. Adding a shader is a file plus one
   manifest row; no Rust or JS change. A test keeps the Rust list and the manifest in step.
5. **Same behaviour everywhere.** Self-hosted only: no Shadertoy iframe or runtime third-party
   request. `prefers-reduced-motion` draws one still frame; no WebGL leaves the band on
   `brut-canvas`; the renderer stops while the video frame covers the hero and while the tab is
   hidden; device pixel ratio is capped for phones.
6. **0111 is absorbed.** The hero's app port is not a ticket of its own; it is the first field value
   the generic rendering in 0113 has to support. 0111 stays in history as cancelled.

## Tickets

| Id | Phase | What |
| --- | --- | --- |
| 0110 | prototype | Review `2j6or3fuxbolea6`: the shader library's renderer and the hero's full-bleed sand background, title outline and scrim. |
| 0113 | implement | The `Background` field kind, its four modes, `/manage`'s control, the app's rendering (absorbing 0111) and `hero.background` = `shader:sand`. |
| 0114 | implement | The Inspect picker: choose none, a colour, an image or a shader for the picked anchor and save it live. |
| 0116 | prototype | Review `k8pwra654yroeor`: no title band, a slight blur on the ground, and a slower camera drift (refines 0110). |
| 0117 | prototype | Review `zqg5br1nd8ir8xe`: an anti-aliased title stroke instead of the hard shadows, and the drift slowed again to 0.3x (refines 0116). |
| 0118 | prototype | Review `6gt36ovnk82mguw`: a light dark filter over the whole shader ground so the card's tan hover glow reads. |

0113 is blocked by 0110 because the renderer and the shader files are the prototype's output;
0114 is blocked by 0113 because it consumes the field's options and payload.

## Adding a shader

1. Put the GLSL in `SPEC/assets/shaders/<key>.glsl`, with the author's attribution and licence in a
   comment at the top.
2. Add `{"key": "<key>", "label": "<Label>", "file": "<key>.glsl"}` to
   `SPEC/assets/shaders/manifest.json`.
3. It appears in `/manage` and in Inspect; the Rust registry reads the same manifest.

## Risks and open items

- **Source missing.** `shaders/sand.glsl` arrived empty (0 bytes) on 2026-11-28; 0110 cannot start
  until the GLSL is written there or pasted. Every ticket in this plan inherits that block.
- **Licence.** Shadertoy's default is CC BY-NC-SA 3.0. *Desert Sand* is Shane's; attribution and
  share-alike apply, and commercial use should be confirmed before prod. Recorded in 0110.
- **Design-skill conflict.** The vendored design skill treats shader grounds as a tech-page device
  and this is a `place` page. The developer asked for it explicitly; the prototype review records
  the waiver with comment `2j6or3fuxbolea6` as the reason, and DESIGN.md is amended deliberately
  (rule 7) rather than silently.

## Outcome

Closed 2026-11-29. The shader library is one GLSL file, a manifest row and a registry row; one
WebGL2 renderer (`SPEC/assets/shaders.js`) paints the prototype and the app, draws a still frame for
reduced motion and for software renderers, and pauses while the card's frame covers it. The hero's
ground is a `Background` content field (`hero.background`, default `shader:sand`) with four modes -
none, a palette colour, an uploaded image, or a shader - chosen in `/manage` and in Inspect. The
card's corners round to 12px and its opening runs turn -> darken/fade -> expand -> content.

Evidence: `commit-gate.sh --full` exit 0; 80 preview and 63 prod tests, clippy and fmt clean;
`npm run check` 12/12 + 35/35; `npm run card-video` ok; `npm run css:check` and `check-skills.sh`
clean. The validated comments were archived and the review run rotated to `r004`.
