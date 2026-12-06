# 0114 - Inspect chooses an element's background

Status: done
Phase: implement
Blocked by: 0113
Blocks: none
Plan: `SPEC/plans/0112-element-backgrounds-and-shaders.md`
Follows: review comment `2j6or3fuxbolea6` (element `home-hero`)

## Scope

The Inspect sidebar learns one control: the picked element's background, when that anchor owns a
Background field.

- `crates/web/src/preview/edit.rs`: the content payload for a field carries its options (mode,
  token or shader key, and label) in addition to kind and value, so the sidebar never keeps its own
  copy of the lists.
- `crates/web/src/preview/inspect.js`: a Background field renders as a select of **None**, the
  colour tokens and the shaders, plus an **Image** choice with a file input that posts to the
  existing `/__preview/media` route (extended in 0113 to accept Background fields). Save uses the
  existing `/__preview/content` route and reloads the frame, like every other field. Reset uses
  `/__preview/content/reset`. The status line reports not-saved and not-uploaded as it does today.
- Anchors without a Background field see no change; no new route, no new storage.
- The picker is preview-only by construction (the preview feature), like the rest of Inspect.

## Acceptance tests

- Payload test: a Background field's JSON carries `kind: "background"` and its options; a text field
  carries no options.
- Route test: each mode saved from the preview path round-trips through PocketBase, and an option
  not on the list answers 422 (shared with 0113's validation).
- Manual/browser: pick `home-hero`, choose each mode, save, see the frame reload with it; upload an
  image and see it as the ground; Reset returns the sand shader.
- `npm run check` and the shell/Inspect checks keep their counts; the panel renders for an anchor
  with and without a background field.

## Outcome

Implemented 2026-11-29. The preview content payload carries a background field's `options`; Inspect renders a select plus the upload that saves the `image` mode in one step. Verified against the live stack: picking `home-hero` listed the seven options, saving `color:surface` repainted the app's hero as `.hero-colour`, and Reset returned the sand canvas. Text fields keep their control and carry no options.
