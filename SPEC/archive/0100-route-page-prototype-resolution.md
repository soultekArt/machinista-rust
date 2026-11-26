# 0100 - Route -> page -> prototype resolution

Status: done
Phase: implement
Blocked by: 0099
Blocks: 0101, 0102
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
ADR: 0003 (prototype is the single visual source), 0009 (boundary)

## Scope

Stop guessing a view from a hardcoded path match. The application registry owns the mapping from
a route path to its page and prototype name; the review shell reads that mapping.

- Replace `preview::shell::view_for` and its `"/about"`, `"/manage"`, default `"index"` match with
  a registry lookup. A page supplies its prototype name (home -> `index`; a new work page ->
  `work`) and `/manage` stays the template-owned management view.
- Add the route-path mapping to the application registry (one list, e.g. `/` -> home page and
  `index` prototype, `/manage` -> manage). `app.rs` routes and this list are checked against each
  other so a new route cannot silently fall back to the home prototype.
- Put the resolved page key on the frame (`data-page`) as well as the existing `data-view`, so
  0101 and 0102 can address the right content. A manage frame carries no content page.
- `has_prototype` checks the mapped prototype, not the fallback; the Prototype button remains
  absent when the mapped file does not exist.
- Add a test that every live route maps to a page/prototype pair and every mapped prototype file
  exists (or is on an explicit no-prototype list). Add a second-page fixture (a test-only mapping
  or a temporary prototype file in the test temp dir) proving a non-home path gets its own view
  and not `index`.
- Remove the `/about` special case entirely; the route answers 404.

## Acceptance tests

- A request to `/work` (fixture) with a `SPEC/html/work.html` fixture shows `view = "work"` and the
  raw `work` prototype; with no file, the shell shows no Prototype button, not the home one.
- A request to `/manage` still maps to the manage prototype and not to the home one.
- The frame carries `data-page` for a content route and no content page for `/manage`.
- The route/prototype guard fails when a route is added without a mapping or a mapping points at
  a missing file; it passes for the current `/` and `/manage`.
- Comments created from the fixture are stored with `view = "work"`, and the sidebar lists that
  view.

## Outcome

Implemented 2026-11-25. `shared::site` now owns the route -> page -> prototype mapping:
`Page::path`/`prototype`/`from_path`, `MANAGE_PATH`/`MANAGE_PROTOTYPE`, `ResolvedView` and
`view_for_path`. The review shell uses it instead of the `/about`/`manage`/`index` match; the frame
carries the resolved `data-page` and `data-view` (empty for an unknown route), and `has_prototype`
checks the mapped file. `/about` no longer appears in the shell at all.

The site tests check every registered page's path/prototype file, the `/manage` mapping and the
`/about` absence, plus a test-only `Page::Fixture` proving a non-home page gets its own prototype
rather than `index`.

Verified: `cargo test -p shared` (21 tests) and the browser suite (`npm run check`, 12/12 app +
35/35 shell) pass; the `/manage` data-page is empty and the home frame carries `home`.
