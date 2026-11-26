# 0109 - In-frame navigation keeps the preview page context

Status: done
Phase: implement
Blocked by: 0100, 0101
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
Found by: the 0097 boundary review (the shell set `data-page`/`data-view` only at iframe load)

## Scope

The shell sets the frame's page/view once when the iframe loads. A Dioxus client-side navigation
inside the frame does not reload it, so Inspect would keep reading the previous page's content
fields and comments view after a new page is opened from a link.

- The app's `PageChrome` publishes the current page key and prototype view on the page's `main`
  element (`data-page`, `data-view`); it derives them from the route's registered page (none for
  `/manage`).
- `inspect.js` reads those attributes from the live frame document on every content lookup,
  comment save/list and panel render, falling back to the shell's frame `data-*` for a prototype.
  The iframe's own `data-page`/`data-view` stay as the initial values.
- A client-side navigation to a registered page updates the attributes as the route renders; a
  comment saved after that uses the new view, and Inspect lists the new page's fields.
- Keep the current single-page behaviour and the `/manage` view name unchanged.

## Acceptance tests

- On the home app frame, `main` carries `data-page="home"` and `data-view="index"`.
- On `/manage`, the page carries no content page and `data-view="manage"`.
- A client-side navigation to a second registered page (the 0100 fixture is acceptable in a unit
  test) updates the attributes; Inspect's next save uses the new view and its field lookup the new
  page.
- A full frame load and the prototype display still read the shell's `data-*` fallback; the
  existing browser suite (35/35) and content-editing pass.
EOF
## Outcome

Implemented 2026-11-25. The app's `PageChrome` publishes `data-page` and `data-view` on
`#main-content`, derived from the registered page (home -> `home`/`index`; `/manage` -> empty/
`manage`). `inspect.js` reads those attributes from the live frame document on every content
lookup, comment list/save and panel render, falling back to the shell's frame `data-*` for a raw
prototype. The iframe's own attributes remain the load-time values.

A client-side route change now updates the page context without a reload; Inspect follows the new
page and comments use the new view. Switching to the prototype also records the live page path and
view first, so returning from it reloads the page the reviewer was actually on. The test suite pins
the home and manage attributes.

Verified: `cargo test -p web --all-features` (76 tests), `npm run check` (12/12 + 35/35) and
`npm run content-editing` pass after rebuilding the preview.
