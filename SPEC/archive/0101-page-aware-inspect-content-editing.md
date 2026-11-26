# 0101 - Page-aware Inspect content editing

Status: done
Phase: implement
Blocked by: 0099, 0100
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
ADR: 0006 (key/value content with a typed registry), 0009 (boundary)

## Scope

A picked element on any reviewed page edits that page's fields. Today Inspect always reads and
writes the home page, so a second page would show the wrong fields and write them under `home`.

- `preview::edit::payload` and `fields_for_anchor` take a page key; only fields whose page matches
  are returned. The page comes from the requested page, not from a field key guess.
- `GET /__preview/content` accepts the page (from the frame's `data-page`) and returns it in the
  payload, including each field's current value and default state for that page.
- `POST /__preview/content`, `/__preview/content/reset` and `/__preview/media` write the page they
  were given. Add the page to the JSON body and the multipart form.
- `inspect.js` passes `frame.dataset.page` to all four calls; no `"home"` literal remains in the
  content editor. A page with no content fields still shows no Content panel.
- The preview admin-token path stays server-side; no page key is trusted without validation
  against the application registry.
- Add tests: the same anchor on two pages lists only its page's fields; a save/reset/upload for
  one page does not create a row under the other; an unknown page is 422/404.

## Acceptance tests

- On a second-page fixture, picking an element lists exactly that page's fields; the value shown
  is that page's saved value or default, not the home page's.
- Saving a field on the second page stores `page = <second page>` in `page_content`; resetting it
  removes that row; an upload carries the second page in the form.
- A request with an unknown page is refused before PocketBase is called.
- The existing home-page Inspect flow still saves and reloads; `npm run content-editing` still
  passes.
- No `page: "home"` literal is present in `inspect.js`, and no template content function defaults
  to the home page except the registry's explicit default page.

## Outcome

Implemented 2026-11-25. Inspect's payload carries `page`; `GET /__preview/content` accepts
`page` + `anchor`; save/reset JSON and the upload multipart carry the page. The server resolves the
page against the application registry, filters `fields_for_anchor` by page and refuses a field whose
registry page differs. `inspect.js` reads `frame.dataset.page` for all four calls; no `"home"`
literal remains in the preview code.

The home pick still lists the card's three fields, save/reset/upload are page-scoped, and an unknown
page is refused before PocketBase.

Verified: `cargo test -p web --all-features` (76 tests), `node --check inspect.js`, `npm run check`
(12/12 + 35/35) and `npm run content-editing` (all records) pass.
