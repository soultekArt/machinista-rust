# 0073 - CMS editor layout wired into the app

Status: done
Phase: implement
Blocked by: 0072
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0072 (comments `mxcybv14670cd8b`, `oeljub23f4kh2cc`)

## Scope

- The signed-in `/manage` view renders 0072's layout: the page rail, the four grouped sections and
  the closing Save/status panel, with the prototype's classes and ids verbatim (`#manage-pages`,
  `#manage-page-home`, `#manage-section-*`, `data-proto="manage.pages"`).
- **One source for the grouping:** the field registry in `shared::content` gains a section (label and
  order) per field, and the view renders sections from it — no second hand-written list. The rail is
  built from the registered pages (Home today). A second page or field is data, not layout.
- The rail is in the editor state only; the login and setup views render no rail and no sections.
- No behaviour change to saving, resetting, image upload or the setup flow; the closing panel
  (`#manage-actions`, in flow per plan 0055's review round 11: a sticky bar hid focused fields)
  carries the existing `#manage-save` and `#manage-status`.
- Responsive: left column at >=768, horizontal rail row below, no horizontal scroll at 320-1280.

## Acceptance tests

- Render tests: the four sections render in order with their headings and holding every field
  exactly once; the rail shows exactly one Home row with `aria-current="page"` and the
  `manage.pages` marker; the login render test asserts no `#manage-pages` and no
  `manage-section-*`.
- Browser: after signing in, the layout matches 0072 at 375/768/1280 (rail column at >=768, row
  below, four sections, the closing panel in flow below the fields, never over one); a logged-out
  frame has no rail. `npm run content-editing` stays green (save, reset, upload, sign out).
- App matches the prototype in preview; ids and `data-proto` sequences agree.
- `cargo fmt --check`, clippy `-D warnings`, both test sets, `npm run css:check` and `npm run check`
  green.

## Outcome

Done (2026-11-18). `shared::content` owns the grouping: `Section` (key, label, summary, order),
`SECTIONS`, `Field::section`, `Page::ALL`/`label`/`href` and `section_fields`; the view renders the
rail from `Page::ALL` and the four sections from `SECTIONS`, so a new page or field is data, not
layout. Render tests pin the rail (`manage.pages`, one Home row with `aria-current="page"`), the
four sections in order with their headings, all 11 fields exactly once and `#manage-actions`, and
assert the login and setup states have no rail or sections; registry tests pin one section per
field and consecutive orders.

Evidence: red first (only the new rail/section test failed), then `cargo fmt --check` 0,
`cargo clippy --all-targets --all-features -D warnings` 0, `cargo test -p web
--no-default-features --features server` 48 passed, `--all-features` 54 passed, `cargo test -p
shared --all-features` 6 content tests passed, `npm run css:check` 0, `npm run check` 28/28,
`npm run content-editing` 15/15. Measured against the 0072 prototype at 375/768/1280: rail box
identical (343px row / 192px column), `#manage-actions` `position: static` with the same height,
section ids identical, no horizontal scroll at any width (screenshots: `/tmp/opencode/manage-*.png`
in this session).

Known pre-existing drift, not this ticket: the prototype's per-field hint paragraphs (e.g. "Read by
screen readers; describe the artwork, not the video.") are not rendered by the app.

