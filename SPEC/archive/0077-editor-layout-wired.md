# 0077 - Editor breadcrumb, collapsible groups and header sign-out wired

Status: done
Phase: implement
Blocked by: 0082
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0076 (comments `sfjgwdqfk8pgdl8`, `ugksoqsiyr0jc98`, `hwbjkidgn1vyb06`, `5ly91rzaj0h5uxf`)
and 0082 (comment `opncxxm459qrjt7`: breadcrumb in the body, collapsible page rail)

## Scope

- The Rust `/manage` editor renders 0082's layout verbatim: the breadcrumb as a body nav below the
  header (not inside it), the slim collapsible page rail with its toggle, the registry's four groups
  as collapsible sections (`#manage-section-<key>` kept), plain type on every `/manage` surface, and
  the in-flow `#manage-actions` panel.
- **One source stays the registry.** `shared::content` keeps `SECTIONS` and `Field::section`; the
  breadcrumb is built from `Page::ALL`, `Page::label()` and `Page::href()`. No second hand-written
  list; `Page::ALL` growing must grow the breadcrumb.
- The groups are native disclosure (e.g. `<details><summary>`), so collapsing needs no client state
  and the form still submits every field; the default-open group is the one 0076 records. An open
  group's fields keep their `#manage-field-*` ids and the reset/save/upload handlers.
- The signed-in header shows the **sign-out** action (the existing `POST /manage/sign-out` form) in
  place of "Get in touch"; the login and setup states keep the public link. This lives where the
  header is composed, so preview and prod agree and the shell is untouched.
- 0073's rail: its render tests are replaced by 0076's breadcrumb/no-rail assertions; nothing else
  from 0073 (sections from the registry, in-flow actions, field ids) may regress.
- No behaviour change to saving, resetting, image upload, setup or sign-out.

## Acceptance tests

- Render tests: the breadcrumb is a nav inside `main` with the registered page; the rail renders
  `#manage-pages` / `manage.pages` / `#manage-page-home` with `aria-current="page"` and a
  `#manage-pages-toggle` carrying `aria-expanded`; no `#manage-intro`; four `<details>` groups in
  `SECTIONS` order with their headings and every field exactly once; the first group open;
  `#manage-actions`, `#manage-save`, `#manage-status` and all `#manage-field-*` ids present.
- Render tests: the editor state carries the sign-out form in the header; the login/setup states carry
  "Get in touch" and no sign-out.
- No display-font class remains on `/manage` (grep the rendered markup for `font-display`), while the
  home page keeps its display type.
- Browser at 375/768/1280: the rail collapses and expands (content edge steady, no horizontal
  scroll), groups collapse and expand, values survive, save panel stays in flow;
  `npm run content-editing` stays green, including the header sign-out; app matches the prototype
  (screenshots in the Outcome).
- `cargo fmt --check`, clippy `-D warnings`, both test sets, `npm run css:check` and `npm run check`
  green.

## Outcome

Done (2026-11-19). The Rust `/manage` renders 0082's chrome:

- **Breadcrumb in the body**: the Manage component returns the breadcrumb `<nav>` (inside the
  layout's `main`, before the page section) only in the editor state, its page being the editor's one
  `h1`; the login/setup cards keep neither breadcrumb nor rail.
- **Slim rail with a toggle**: `#manage-pages` (`data-proto="manage.pages"`) with the registry's
  pages (`Page::ALL`, `#manage-page-home`, `aria-current="page"`); `#manage-pages-toggle`
  (`aria-expanded`, `aria-controls`) drives a `collapsed` signal that folds the pane to `md:w-16`,
  hides `#manage-pages-list` and turns the chevron. Column at >=768 (stretching to the content
  height), row on phones.
- **Collapsible registry groups**: the four sections are native `<details>`/`<summary>` (first open),
  labels and hints in mono/body faces, no display type anywhere on `/manage` (card h1s included).
- **Header sign-out**: `Header` takes `manage` and `signed_in`; for a signed-in editor it renders the
  sign-out form (`#manage-signout`, `POST /manage/sign-out`) instead of the public link. The server
  decides from the request's session; on the client the page publishes its state (embedded view on a
  direct load, a global signal after a route change) so the header follows. `PageChrome` passes both
  props.
- 0073's rail tests were replaced by the new chrome assertions (not weakened): render tests cover the
  body breadcrumb before the section, one `h1`, the rail/toggle/list, four `<details>` with one open
  and every field once, no `font-display`, and the login/setup states having none of it. A header test
  covers sign-out only for a signed-in editor.

Live: anonymous `/manage` shows the setup card with "Get in touch" and no rail; after signing in the
header shows Sign out, the breadcrumb reads `SOULTEK / MANAGE / HOME` inside `main`, one `h1`, the
rail lists Home, the four groups render with only Hero open, 0 elements compute a Cinzel family, the
toggle collapses (`aria-expanded=false`, list hidden), and Sign out returns to the login. Found and
fixed while verifying: the embed's document steals focus on load, so `CardVideo` returns focus to the
Close control once (and re-asserts after mount) — `card-video` is green again.

Gates: `cargo fmt --check` 0, clippy `-D warnings` 0, `cargo test -p web --no-default-features
--features server` 51 passed, `--all-features` 57 passed, `npm run check` 12/12 + 33/33,
`npm run content-editing` ok, `npm run card-video` ok, `npm run css:check` 0. Screenshots:
`/tmp/opencode/0077-signed-1280.png`, `/tmp/opencode/0077-collapsed-1280.png`.
