# 0062 - Inspect edits content in the preview build

Status: review
Phase: implement
Blocked by: 0057, 0059
Blocks: 0063
Plan: `SPEC/plans/0055-content-editing.md`
ADR: `SPEC/adr/0006-content-is-key-value-with-a-typed-registry.md`, `SPEC/adr/0001-preview-is-a-compile-time-feature.md`

## Scope

- In the preview sidebar, a picked element whose id matches a registry `anchor` lists that
  element's fields (label, current value, kind, reset) with a Save. The fields come from `shared`,
  so Inspect and /manage cannot disagree.
- A preview-only route (e.g. `POST /__preview/content`) validates and writes through the same server
  content service with the preview admin token, like the comment routes. It disappears from a prod
  build; the existing compile-time guard and prod smoke test keep covering that.
- The sidebar states that a save is immediate and that preview and prod may share a database.
- `inspect.js`, the shell markup and the shell CSS change together; the shell stays outside the
  page's prototype.
- Tests: anchor → fields resolution; the route validates and refuses; no route without the
  `preview` feature; the prod smoke test still passes.

## Acceptance tests

- Picking `#hero-title` or `#tarot-card` in the shell lists exactly the fields anchored there.
- A save updates the app frame; reset returns the default; the comment flow still works.
- A prod build has no `/__preview/content` route.

## Progress

The preview-only routes are in (`preview/edit.rs`): `GET /__preview/content?anchor=<id>` lists that
anchor's fields with current values and saved/default flags; `POST /__preview/content` validates and
writes with the preview admin token (503 without one); `POST /__preview/content/reset` clears a
field; every write invalidates the read cache. Unit tests cover the payload (a card anchor's three
fields, values and defaults) and an unknown anchor. Remaining: the sidebar panel in `shell.rs` +
`inspect.js` (a pick renders the fields with Save/Reset and reloads the frame) and its check.

## Outcome

The sidebar panel is in `inspect.js`: a pick fetches `GET /__preview/content?anchor=<id>` and renders
that anchor's text fields with the current values, a Reset per field and Save content; a save posts
to `/__preview/content` (preview admin token), a reset to `/__preview/content/reset`, and the frame
reloads 500 ms later. Image fields show "edited in /manage"; the panel says "Preview only · saving
is live". The routes are absent from a prod build (preview feature) and 503 without the admin token.

Verified in the shell (Playwright): Inspect on, click the hero title, the panel lists "Hero title",
save shows "Inspect title" in the frame after the reload, reset returns "ImMoRtAL MemORIES"; no
console errors. Comment save/archive and the prototype suite still pass.

## Image editing (drift fix)

`POST /__preview/media` (multipart, preview admin token) validates page/key/image type and size
(png/jpeg/webp, ≤5 MB) and writes the asset, then invalidates the cache. The Inspect panel now
renders an image field with its current preview, a file input and Reset; an upload reloads the
frame. Verified by picking the card and uploading the PNG: the card's `src` becomes
`/content/media/home/card.image?v=<asset>`, no console errors, row cleaned up after.
