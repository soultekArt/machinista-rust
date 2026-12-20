# 0164 - Shared app nav in Dioxus, `/probe` route and updated probe links

Status: done
Phase: implement
Blocked by: 0163
Blocks: 0166
Plan: `SPEC/plans/0162-app-navigation-and-library-pages.md`
Prototype: `SPEC/html/home.html`, `SPEC/html/manage.html`
Comments: none

## Scope

Translate the shared top menu into the Dioxus review app and expose the probe page.

- `shared::site`: one registry for the four preview menu entries (label, href, active label) so
  Dioxus and injected server chrome cannot drift; update the manifest/registry tests.
- `crates/web/src/layout.rs`: render the shared `app-nav` (`id="app-nav"`, `data-proto="layout.nav"`)
  in the header on Home and Manage in preview mode; mark the current entry with
  `aria-current="page"`; keep sign-out in the editor state and the home "Open the probe" action
  pointing at `/probe`. Keep the prod header to the existing routes (no dead preview links).
- Home view: all "Open the probe" links target `/probe`; footer/section anchors stay.
- `crates/web` preview server: add `GET /probe` (preview feature only) serving
  `SPEC/html/probe.html` with the shared app header in place of the prototype's own header;
  `/__preview/prototype/probe` stays raw. Unknown `/probe` content falls back cleanly (404) and
  prod has no `/probe` route.
- Add render/route tests: header nav labels/hrefs/current state on Home and Manage, preview-only
  `/probe` response contains the shared bar and probe content, prod router answers 404 for
  `/probe` and keeps existing `/` and `/manage`.

## Acceptance tests

- `cargo test -p web --all-features` pins the shared nav, active states, `/probe` content and
  raw prototype route; `cargo test -p web --no-default-features --features server` pins prod
  absence of `/probe` and `/library`.
- `cargo clippy --all-targets --all-features -- -D warnings` and `cargo fmt --check` pass.
- Browser check shows the shared top menu on `/` and `/manage`; clicking Probe reaches `/probe`
  with the same bar and no nested shell inside the preview frame; all "Open the probe" actions
  reach `/probe`.
- No native crate dependency is added to `crates/web`/`crates/shared`; the boundary test stays
  green.

## Outcome

`shared::site` now owns `APP_NAV` (label, key, href for Dashboard/Manage/Library/Probe) plus
`PROBE_PATH`/`LIBRARY_PATH`; `crates/web/src/layout.rs` renders `#app-nav` (`layout.nav`) with the
active entry (`aria-current="page"`) on Home and Manage in preview, keeps the sign-out form for a
signed-in editor and points the probe action at `/probe`; prod renders only the first two entries.
`header_html()` server-renders the same component for injected pages. The preview router adds
`GET/HEAD /probe`, serving `SPEC/html/probe.html` with the shared bar replacing the prototype's own
header; `/__preview/prototype/probe` stays raw. Home view and layout footer probe links target
`/probe`. The prod router test now also pins `/probe`, `/library` and `/api/list` as 404.

Evidence: `cargo test -p web --all-features` 64/64 and `--no-default-features --features server`
42/42; `cargo clippy --workspace --all-targets --all-features -- -D warnings` and `cargo fmt --check`
clean; local browser run (`npm run navigation`, 17/17) shows the shared bar and active states on
Dashboard/Manage and `/probe` rendering `#probe-mk2`, `#probe-mk3`, `#probe-help` with no nested
shell; boundary test unchanged and green.
