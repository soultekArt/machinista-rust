# 0004 - Inspect sidebar and comments API

Status: done
Blocked by: 0003, 0005
Blocks: 0006

## Scope

- `/__preview/inspect.js`: element picker (nearest `[id]`), comment form, list of comments for the current view.
- `POST /__preview/comments`, `GET /__preview/comments?view=`, server-proxied to PocketBase with `POCKETBASE_ADMIN_TOKEN`.

## Acceptance

- Handler tests with a mocked PocketBase endpoint: create stores the element id; token never returned to the client; 404 outside preview.

## Outcome (2026-11-02)

- `inspect.js`: element picker (nearest `[id]`/`[data-proto]`), comment list, create form with status messages.
- `GET /__preview/comments?view=` and `POST /__preview/comments` proxy to PocketBase with the server-side admin token; the token is asserted absent from responses in tests.
- Validation: view/element id required (≤120), body 1-4000 chars after trim → 422 before any outbound call; missing token → 503 with a clear message.
- Tests: create forwards `element_id`, trims body, defaults status `open`; filter escaping.
- Browser check (Playwright, fake PocketBase): Prototype button loads the HTML prototype in the iframe; Inspect button selects `#latest-films-heading`, saves, and the comment appears as `open`. Screenshot: `.gg/screenshots/preview-inspect.png`.
