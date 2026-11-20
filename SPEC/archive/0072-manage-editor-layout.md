# 0072 - /manage editor layout: page rail, grouped form, sticky save

Status: done
Phase: prototype
Blocked by: none
Blocks: 0073
Plan: `SPEC/plans/0055-content-editing.md`
Comments: `mxcybv14670cd8b` (manage-page, left page menu), `oeljub23f4kh2cc` (manage-page, CMS layout)

## Scope

The signed-in editor state is laid out like a small CMS; every other `/manage` state is unchanged.
Two comments, one layout: the page menu they asked for and the "optimal CMS editor" shape (a rail,
named sections, one action bar).

- **Editor state only.** Everything here is inside `#manage-editor`; the setup and login cards never
  show a rail, a section heading or a second column.
- **Page rail.** A "Pages" rail with its own marker `data-proto="manage.pages"`, `id="manage-pages"`,
  a mono label and one row per registered page — Home today — linking to that page's editor
  (`/manage` for Home), the current page marked `aria-current="page"` in the tan interaction colour.
  Rows are 44px. No "View site", no Sign out: those stay where they are. Desktop (>=768) it is a
  ~12rem left column separated by `border-r border-brut-border`; below 768 it becomes a horizontal
  row above the editor header. New ids: `manage-pages`, `manage-page-home`.
- **Grouped form.** The flat 11-field grid becomes four named sections, in reading order, each an
  `h3` with a short hint where the labels need one, separated by the design's rules (square edges,
  `brut-*` tokens):
  1. **Hero** — hero title (`manage-field-hero-title`).
  2. **Tarot card** — card artwork, alt text, accessible name, video id (the four `card.*` fields).
  3. **Listening links** — Spotify, YouTube Music, Apple Music, Instagram.
  4. **Site details** — contact email, newsletter text.

  Fields keep their current ids, labels, kinds and reset buttons; short pairs may sit in a two-column
  grid inside a section, full-width fields (artwork, alt, newsletter) span it. New section ids:
  `manage-section-hero`, `manage-section-card`, `manage-section-listen`, `manage-section-site`.
- **Closing action panel.** Save and the status line sit in one panel at the end of the form — a
  `bg-brut-surface` block with a 2px border, the status at the left and the primary
  **Save changes** (`#manage-save`) at the right (full width below 768). It is in flow, not fixed:
  the design-taste checker's keyboard pass showed a sticky bar covering the focused field, so the
  panel closes the form instead of hovering over it. `#manage-status` stays the `role="status"`
  live line.
- **No new behaviour/reordering rails:** the editor header (Home page, signed-in line, Sign out)
  keeps its place above the form; no field is added or removed.
- DESIGN.md section 3 rows `manage-pages`, `manage-page-home` and the four section ids; section 7's
  `/manage` rule describes the rail and the grouped form. The prototype stays static.

## Acceptance tests

- Signed-in state at 375/768/1280: the rail shows exactly "Home" with `aria-current="page"` and a
  44px row; at 1280 it is a left column with the form beside it, below 768 a row above the header;
  the four sections appear in order with their headings, every one of the 11 fields exactly once.
- The Save/status panel closes the form after the last section; Save and the status are visible at
  the end of the editor, and no fixed or sticky element covers a keyboard-focused control.
- No horizontal scroll at 320; no other state (setup, login) gains a rail or section head.
- Every existing id and `data-proto` marker is unchanged; the new ids exist once; DESIGN.md section
  3 updated and in step.
- `npm run prototype` and `npm run shots` stay green; editor screenshots at the three widths
  reviewed. The design-taste-frontend checker runs and its FAIL/WARN are recorded against section
  8's `/manage` deviations.

## Outcome

(pending)

## Outcome

The signed-in state is the CMS layout: the editor header (Home page content, signed-in line, Sign
out) above a two-column body. Left is the **Pages** rail (`#manage-pages`, `manage.pages`): a mono
label and `#manage-page-home`, 44px, `aria-current="page"`, the current row underlined in tan; a
12rem column with `border-r` at >=768, a horizontal row above the form below. Right is the form,
now four sections — **Hero**, **Tarot card**, **Listening**, **Contact and newsletter**, each an
`h3` + one-line hint with the fields unchanged (ids, labels, resets, `md:col-span-2` spans) inside
each section's own two-column grid. The closing panel (`#manage-actions`) is a `bg-brut-surface`
bordered block with the `role="status"` line and the full-width-below-768 **Save changes**.

One design change from the approved shape, forced by the checker: the panel is **not sticky**. A
bottom-sticky bar made `focus-hidden` FAIL — a focused field or Reset sat wholly under it, so a
keyboard user could not see where they were. The panel closes the form in flow instead; Save is one
scroll away and nothing covers a focused control. The ticket, plan and DESIGN.md section 7 carry the
reason.

Evidence: all states walked in the browser at 375/768/1280 (and 320 for overflow): the rail exists
only in the editor state, exactly one Home row with `aria-current`, all four section ids in order,
11 fields exactly once, no horizontal scroll; at 1280 the rail is 192px left of an 856px form, at
375 it is a 343px row above it. `npm run prototype` 28/28 and `npm run shots` 12/12. The checker
ran on the editor (and the login): after fixing `cut-text` (surface panel), `off-grid` (rail link on
the column edge), `copy-headings` (headings renamed) and `focus-hidden` (panel in flow), every
remaining FAIL is one of the `/manage` deviations recorded in DESIGN.md section 8
(`container-edges`, `hero-screen`, `one-heading`, `one-section`, `section-height`, `copy-headline`,
`no-visual`, `fold-action`, `row-lines`, `action-repeat`, `forms`); the WARNs (`body-size`, `hole`,
`stranded-action`, `fold-cut`, `copy-headings`, `off-grid`, `form-fields`) are recorded there with
their reasons. Screenshots `e2e/screenshots/proto-manage-editor-{375,768,1280}.png` and
`proto-manage-editor-bottom-*.png`.
