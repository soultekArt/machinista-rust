# 0094 - Editor refinements wired

Status: done
Phase: implement
Blocked by: 0093, 0095
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0093 (comments `kfap2snmcpkytd7`, `hgzgqzaiemx28wo`, `lhuxvq0b17bjk3k`, `9xa5mazj35memet`)
and 0095 (comment `f3bqwut47iph0it`)

## Scope

- `crates/web/src/pages/manage.rs`: the editor matches 0093 and 0095 — the rail pane is `md:w-28`
  open / `md:w-16` collapsed; the content column keeps its 40px right inset on the sections' contents
  and on `#manage-actions` so each `details`' `border-t` reaches the right rule (not `md:pr-10` on the
  form), a successful save sets only the button state (no toast), and `#manage-error-line` renders red
  danger text without a border and hides after ~800ms (same timer as the green), while the button
  stays dirty.
- The render test pins the new classes (right padding, rail widths); the save test asserts no toast on
  success (the hidden toast element stays hidden) and that reset still toasts.
- Two drifts the new live layout check found, fixed in Rust because the prototype is the source:
  the registry in `shared` now carries each field's prototype slug and its column span, so
  `hero.title` and `header.contact_email` take both columns as the prototype draws them, and the site
  group's ids are the prototype's `manage-field-contact-email` / `manage-field-newsletter-body` (the
  port had derived `header-`/`footer-` slugs the prototype never used).
- No change to the closed panel's height, the breadcrumb or the closed rail's behaviour.

## Acceptance tests

- Render tests: the right inset on the section contents and the actions panel with no `md:pr-10` on
  the form; rail pane classes `md:w-28` / `md:w-16`; the error line has
  `text-brut-danger`, no `border-` class, and the fade class/timer; the saved path does not set a
  toast.
- Live at 375/768/1280: the right inset is visible, the rail is ~112px, saving shows no toast and the
  green fades after ~800ms, the error text fades after ~800ms (screenshots in the Outcome).
- `npm run check`, `npm run content-editing`, `npm run card-video`, `npm run css:check`, fmt, clippy and
  both test sets green.

## Outcome

Done (2026-11-19). Rust:
- `crates/shared/src/content.rs`: `Field` gains `slug` (the prototype's `manage-field-<slug>` id) and
  `wide` (the prototype's `md:col-span-2`), set for all eleven fields.
- `crates/web/src/pages/manage.rs`: the rail is `md:w-28` open / `md:w-16` folded; the sections'
  `summary` and grid carry `md:pr-10` and `#manage-actions` `md:mr-10` (no `md:pr-10` on the form);
  a successful save sets only the button state (the toast call is gone, reset and upload keep theirs);
  `#manage-error-line` is `w-full text-sm text-brut-danger transition-opacity duration-150 …`, set
  through `show_error_line`, which waits 800ms, adds `opacity-0`, waits 150ms and clears the signal —
  all three failure paths (save, reset, upload) go through it.
- The new render test `the_editor_rail_and_the_closed_rules_match_the_prototype` pins the rail width,
  the inset's location, the eight `md:pr-10`, the five `md:col-span-2`, the actions' `md:mr-10`, the
  error line's classes and the site group's ids.

Evidence (real exit codes): `cargo fmt --check` 0, `cargo clippy --all-targets --all-features --
-D warnings` 0, `cargo test -p web --all-features` 60 passed / 0 failed, `cargo test -p web
--no-default-features --features server` 54 passed / 0 failed, `npm run css:check` 0, `npm run check`
12/12 + 34/34, `npm run card-video` ok, `npm run content-editing` ok with three new legs:
- `layout: the rail is 112px and the rules close on the right rule` — `{"paneWidth":112,
  "formRight":1184,"ruleRight":1183,"fieldGap":41,"actionsGap":41,"rulesFullWidth":true}`;
- `layout: the folded rail is 64px` — 64px;
- `reset: the toast confirms it` — "Reset. The page shows the default.";
- `save: the saved state shows the button and no toast` — `{"state":"saved","toastHidden":true}`;
- `save: a refused save is red text without a box` — `{"text":"Not saved: save refused (422)",
  "color":"rgb(220, 38, 38)","border":"0px","save":"dirty","toastHidden":true}`;
- `save: the error fades and empties, the button stays dirty` — `{"hidden":true,"text":"",
  "save":"dirty"}`.

The failed save is triggered with an `ftp://` value, which passes the browser's `type=url` check and
is refused by the registry (422), so the check writes nothing. Screenshots from `npm run check`:
`e2e/screenshots/{app,proto}-*.png`. DESIGN section 3 records the registry carrying the ids and spans.
Open drift: none known on `/manage`; every remaining checker FAIL is in DESIGN section 8.
