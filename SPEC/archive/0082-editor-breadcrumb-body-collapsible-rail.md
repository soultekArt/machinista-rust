# 0082 - Editor chrome: breadcrumb in the body, collapsible page rail

Status: done
Phase: prototype
Blocked by: none
Blocks: 0077
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 13, comment `opncxxm459qrjt7` (`#app-header`, `layout.header`)

## Scope

The breadcrumb 0076 put inside the site header belongs to the body, and the page editor gets its
page menu back as a slim, collapsible rail.

- **Breadcrumb in the body.** `#manage-breadcrumb` leaves `<header>` and becomes a `<nav>` inside
  `main`, just below the header, above the editor: `Soultek / Manage / Home`, its current page being
  the editor's one `h1` (as now). It grows with sub-pages when the registry has them. Editor state
  only; the login and setup cards keep neither breadcrumb nor rail.
- **Slim collapsible rail.** On the editor's left, a page menu (`#manage-pages`,
  `data-proto="manage.pages"`) listing the registered pages (`#manage-page-home`,
  `aria-current="page"`), which expands to show a page's sub-pages when any exist (none today: the
  rail shows Home). A toggle button (`#manage-pages-toggle`, `aria-expanded`, `aria-controls`) folds
  it to a narrow strip and back; the collapsed state is the rail's own (no memory needed beyond the
  session). At ≥768 it is a column beside the content; below 768 it is a row above the content and
  the toggle collapses it to just its header.
- Everything else from 0076 stays: the registry's four collapsible groups (`#manage-section-*`), no
  display type on `/manage`, the header's "Get in touch" becoming Sign out while signed in, the
  in-flow `#manage-actions` panel, and the field ids.
- DESIGN section 3: move the `manage-breadcrumb` row to "inside `manage.page` (body, editor state)";
  re-add `manage-pages`, `manage-page-home` and add `manage-pages-toggle`; update the signed-in CMS
  paragraph (breadcrumb in the body, slim rail with a toggle, sub-pages as rows).

## Acceptance tests

- At 375/768/1280: the breadcrumb is inside `main` (not inside `header`), directly below the header,
  and shows `Soultek / Manage / Home` with one `h1` carrying `#manage-title`.
- The rail is a column at ≥768 and a row below it; the toggle collapses/expands it
  (`aria-expanded` follows), the content takes the space the rail frees (no gap, no overlap), and
  nothing overflows horizontally at 320-1280.
- The rail lists exactly the registered pages (Home) with `aria-current="page"`, and expands to
  sub-pages if the registry has any (none today).
- Login and setup states show no breadcrumb, rail or toggle.
- Screenshots at 375/768/1280 (rail open and collapsed) in the Outcome; `npm run prototype`,
  `npm run shots` and `npm run css:check` green; DESIGN section 3 updated.

## Outcome

Done (2026-11-19). `SPEC/html/manage.html`:
- `#manage-breadcrumb` left `<header>` and is now the first nav inside `main`, directly below the
  header (`Soultek / Manage / Home`, its page the editor's one `h1`); hidden on the login and setup
  cards, and it grows with sub-pages.
- The slim page rail is back: `#manage-pages` (`data-proto="manage.pages"`) with the registered pages
  as rows (`#manage-page-home`, `aria-current="page"`), a column at >=768 that stretches to the
  content height (its divider spans the content) and a row on phones; `#manage-pages-toggle`
  (`aria-expanded`, `aria-controls`) folds it to a 64px strip on desktop and to its header row on
  phones. A sub-pages slot is left in the list (Home has none today).
- Everything else from 0076 stands: the four collapsible registry groups, plain type, header Sign
  out and the in-flow actions panel.

Measured: breadcrumb inside `main` and not in `header` at all three widths (y=77, directly under
the header); rail 224px column at 768/1280 and full-width row at 375; collapsed rail 64px/row header
with the list hidden and `aria-expanded=false`; no horizontal scroll anywhere; the content grows into
the freed space (form x 360 -> 200 at 1280, 296 -> 136 at 768). DESIGN section 3 has the
`manage-pages` / `manage-page-home` / `manage-pages-toggle` rows and the signed-in CMS paragraph
describes the body breadcrumb and the rail.

Checks: `npm run prototype` 33/33, `npm run shots` 12/12, `npm run css:check` 0;
`consistency.mjs --page software` (quick, 390) on the editor: no focus, contrast or heading-order
failures, only the marketing rubric (per-field Reset action-repeat, copy-headline/fact, fold-action,
section-tile, text-only) and the site logo tap-size WARN, all pre-existing/out of this ticket.
Screenshots: `/tmp/opencode/0082-{open,collapsed}-{375,768,1280}.png`.
