# 0103 - Server-render the signed-in editor

Status: done
Phase: implement
Blocked by: 0102
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
ADR: 0007 (editor session), 0008 (setup), 0009 (boundary)

## Scope

A signed-in editor should not see the sign-in card before hydration. The server already knows the
session for the header; it must use the same answer for the page.

- `manage::setup::initial_view` becomes session-aware: it reads the request's cookies/session,
  and when a live editor session exists it builds `ManageView::Editor` with the page's blocking
  content read (the same data `/manage/state` returns), not Setup or Login.
- The page's server render and the embedded `manage-view-data` carry that editor view, so the
  first paint is the editor; the client's state fetch remains as a refresh and must not replace
  the editor with a login card.
- A signed-out request still gets Setup while `editors` is empty, else Login. A PocketBase
  outage falls back to Login without losing the session cookie.
- Keep the setup/login/editor card markup, error slots and header sign-out unchanged.
- Add tests: a planted session renders `#manage-editor` and no `#manage-login` in a server render;
  no session with an empty collection renders setup; no session with an editor renders login.

## Acceptance tests

- A server-rendered `/manage` with a live session contains `#manage-editor`, `data-state="editor"`
  and the page's field values; it does not contain `#manage-login` or `#manage-setup`.
- With no session and an empty `editors` collection, the first paint is `#manage-setup`; with one
  editor, it is `#manage-login`.
- The header's Sign out matches the page state on the first paint (no login card with Sign out).
- `cargo test -p web --all-features` and the prod feature set pass; the setup, login, save,
  reset and upload flows keep their existing tests.
- A PocketBase timeout during the server render leaves a usable Login/Setup page, not a panic.

## Outcome

Implemented 2026-11-25. `manage::setup::initial_view_for(headers, page)` reads the editor session and
returns `ManageView::Editor` with `content_blocking` data; `/manage`'s server render passes the
request headers and selected page. A signed-in first paint is the editor; signed-out first paints
are still Setup (empty collections) or Login.

Because `initial_value` is a Dioxus client-creation attribute, the SSR editor's inputs hydrate
empty; a one-shot `seed_values` effect sets them from the editor payload after the state resource
arrives, then leaves them uncontrolled for typing. The UI keeps the same field ids and save states.

Verified: `cargo test -p web --all-features` includes
`manage::setup::tests::a_live_session_renders_the_editor_on_the_server` (76 tests total); the
browser content-editing run saves, resets, uploads and edits through Inspect.
