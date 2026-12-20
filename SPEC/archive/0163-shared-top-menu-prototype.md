# 0163 - Shared top-menu prototype on the dashboard and manage pages

Status: done
Phase: prototype
Blocked by: none
Blocks: 0164
Plan: `SPEC/plans/0162-app-navigation-and-library-pages.md`
Prototype: `SPEC/html/home.html`, `SPEC/html/manage.html`
Comments: none

## Scope

Put the shared page navigation into the two Dioxus-owned prototypes.

- `SPEC/html/home.html`: replace the header's section anchors with a shared `app-nav`
  (`data-proto="layout.nav"`) linking Dashboard (`/`), Manage (`/manage`), Library (`/library`)
  and Probe (`/probe`). Dashboard is current (`aria-current="page"`, active styling). Keep the
  in-page section anchors in the page/footer. Point every "Open the probe" link at `/probe`.
- `SPEC/html/manage.html`: use the same shared header/menu with Manage current, keeping the
  existing sign-out control hidden until the editor state. The editor/forms and state-switch
  script keep working.
- `SPEC/DESIGN.md` sections 3, 4 and 6: record `app-nav`/`layout.nav`, the preview-only `/probe`
  and `/library` app routes, and that the review app injects the shared bar around the raw probe
  and native library content (prototypes stay the raw visual spec).
- Do not add backend behaviour or touch Rust in this ticket.

## Acceptance tests

- `SPEC/html/home.html` and `SPEC/html/manage.html` carry `#app-nav` once with links to `/`,
  `/manage`, `/library`, `/probe`; the current page has `aria-current="page"`.
- The home/checklist/footer "Open the probe" links target `/probe`; home section anchors still
  work.
- The manage prototype's sign-in/setup/editor state switch still works and keeps one visible
  `#manage-title`; sign-out shows only in editor state.
- `npm run prototype`, `npm run shots` and the design-taste consistency checker pass/find no
  actionable UI FAIL at the preview URL; screenshots reviewed at 375/768/1280.
- `SPEC/DESIGN.md` records `app-nav`/`layout.nav` and the new routes; no Rust files change.

## Outcome

Updated `SPEC/html/home.html` and `SPEC/html/manage.html`: the header now carries `#app-nav`
(`data-proto="layout.nav"`) with Dashboard `/`, Manage `/manage`, Library `/library`, Probe `/probe`;
the current page has `aria-current="page"` plus active text/line styling; every "Open the probe"
link targets `/probe`; home section anchors stay in the page and footer. The manage prototype keeps
its sign-out form (editor state only) and its state-switch script; its header now matches the app's
fixed 72px shared header. `SPEC/DESIGN.md` sections 1, 3, 4, 6 and 8/10 record the nav, the
preview-only routes and the injected-chrome rule. No Rust changed in this ticket.

Evidence: `npm run shots` 12/12; raw-prototype Playwright pass at 375/768/1280 confirms the four
links, active states and no horizontal overflow (screenshots
`e2e/screenshots/proto-home-nav-*.png`, `proto-manage-editor-nav-*.png`); the design-taste
consistency checker on `/__preview/prototype/home` reports only the pre-existing accepted
dashboard deviations (section 8) — `nav-current` PASS, no new FAIL category from the nav.
