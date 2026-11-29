# 0113 - Background field and app rendering

Status: done
Phase: implement
Blocked by: 0110
Blocks: 0114
Plan: `SPEC/plans/0112-element-backgrounds-and-shaders.md`
Follows: review comment `2j6or3fuxbolea6` (element `home-hero`), via 0110
Absorbs: 0111 (the hero's app port)

## Scope

A background is a content field of a new kind, so the hero's shader is a value rather than a
special case, and any registered anchor can opt in with one registry row.

- **The kind.** `FieldKind::Background` in the template's content vocabulary. The application
  registry owns the options: the DESIGN.md colour tokens that may be used as a ground, and the
  shader keys from `SPEC/assets/shaders/manifest.json`. The field stays `Copy`; the option list is a
  static slice on the registry row.
- **The value.** Stored in `page_content.value` as `none`, `color:<token>`, `shader:<key>` or
  `image`; an image row's upload stays in the existing `asset` column. The read layer resolves a
  row into a mode plus, for `image`, its versioned `/content/media/<page>/<key>?v=...` URL. No
  migration: the columns already exist.
- **Validation.** Both write paths (`/manage` and `/__preview/content`) refuse a mode, token or
  shader that is not on the registry's lists, and refuse `image` when the row has no upload. The
  template validator gets no key-specific branch; the rule is "an option of this field".
- **The first field.** `hero.background` on `Page::Home`, anchor `home-hero`, default
  `shader:sand`, section Hero. Its `/manage` control is a select of the modes/options plus an
  upload for `image` and a Reset, following the existing field block and its ids
  (`manage-field-hero-background`, `manage-reset-hero-background`).
- **The app.** `crates/web/src/pages/home.rs` renders the hero from the resolved value:
  `shader` mounts the shared renderer from 0110 on a canvas behind the section; `color` paints the
  band with the token's CSS variable; `image` paints it with the media URL; `none` leaves the
  current canvas. The full-bleed band, title outline, scrim, reduced-motion still and no-WebGL
  black band are exactly the prototype's. The renderer pauses while the video frame is open and
  while the document is hidden, and caps device pixel ratio.
- **The shader home.** Move the GLSL to `SPEC/assets/shaders/<key>.glsl` and list it in
  `SPEC/assets/shaders/manifest.json` (`key`, `label`, `file`); the preview build serves it at
  `/static/shaders/...`. A test asserts the manifest's keys, files and labels match the registry
  and that every file exists. Adding a shader needs no Rust or JS change.
- **DESIGN.md.** Section 3 records the background field's modes and the first field; section 2's
  amended anti-pattern (from 0110) points at this rule.
- **The card's corners.** 0115 rounds the tarot card to 12px (frame, glow, face and back); copy that
  class into `home.rs` while touching the page, so the approved prototype and the app stay equal.

## Acceptance tests

- Registry test: every background field's default parses to a mode on its option list; option keys
  are unique and every shader option exists in the manifest; every manifest file exists.
- Merge test: each of the four values resolves correctly; an `image` row without an asset falls
  back to the default; an unknown option in the database is ignored like an unknown key.
- Validation test: `none`, each colour, each shader and `image` (with an asset) are accepted;
  an unknown mode, unknown token, unknown shader and `image` without an asset are refused with 422.
- Render test: the app's hero carries the canvas only for `shader`; a `color`/`image` value paints
  the band and leaves no canvas; `none` renders the current markup.
- `/manage` route test: each mode saves and reloads as itself; Reset returns the field to
  `shader:sand`.
- Browser: `npm run check` passes with app and prototype sharing the frozen shader frame; with
  reduced motion no second frame is drawn; with WebGL unavailable the band is `brut-canvas`.

## Outcome

Implemented 2026-11-29. `FieldKind::Background` carries the registry's options (`none`, four palette grounds, `shader:sand`, `image`); `hero.background` defaults to `shader:sand`. The read path resolves an `image` row to its versioned media URL and ignores a value that is no longer an option; write validation accepts only the list. The app renders the four modes, `/manage` edits them, and the card's 12px radius from 0115 is ported. An `image` without an upload falls back to the default instead of answering 422: the asset is checked at read, so picking Image before uploading is not an error. Tests: 80 preview / 63 prod; clippy and fmt clean; `npm run check` 12/12 + 35/35; `npm run card-video` ok.
