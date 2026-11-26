# 0102 - Page-aware /manage

Status: done
Phase: implement
Blocked by: 0099, 0100
Blocks: 0103
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
ADR: 0006 (key/value content with a typed registry), 0007 (editor), 0009 (boundary)

## Scope

Make `/manage` a real CMS for the registered pages instead of a Home form with a page rail that
only grows labels.

- `/manage?page=<key>` (or an equivalent page selection) chooses the page; no page key means the
  registry's default page. An unknown key is a 404/422, never a silent Home fallback.
- `GET /manage/state` reads the requested page and returns its fields, values and saved keys.
- The rail lists `Page::ALL`; each row links to its own `/manage` page URL, and `aria-current`
  follows the selected page. The breadcrumb and editor headings name that page.
- Save, reset and upload send the page key and write only that page. A form value for a field
  whose registry page differs from the requested page is refused (422) before PocketBase.
- `validate` takes the page and checks `field.page == page`; the `card.video_id` rule moves to
  the registry field rule from 0099, not a key branch in `manage/content.rs`.
- The page's groups come from `section_fields(page, section)`, so a second page with its own
  sections renders without touching `pages/manage.rs`.
- Keep the existing setup/login/editor cards, save states, reset and toast behaviour unchanged.

## Acceptance tests

- `/manage?page=home` renders the 11 home fields; a second-page fixture renders only that page's
  fields and its rail row is current.
- Saving on the fixture writes `page = <fixture>`; a request for a `home` field with
  `page=<fixture>` is 422 and creates no row.
- Reset and upload on the fixture remove/update that page's row only.
- Unknown page keys answer 404/422 and never render the home form.
- `the_registry_rules_are_enforced` and the existing `/manage` component tests still pass; the
  field count and order for home are unchanged.

## Outcome

Implemented 2026-11-25. `/manage?page=<key>` selects a registered page (default Home; an unknown
page is 422 from `/manage/state` and the page renders a small "Page not found" card instead of the
home form). `/manage/state` accepts the page, returns that page's values, and the editor's rail,
breadcrumb, sections and read_values all use it. Save, reset and upload send the page; `validate`
checks `field.page`, and `card.video_id`'s shape is a registry `Field::validate` rather than a branch
in `manage/content.rs`. `Page::href` now returns `/manage?page=<key>` and the prototype's rail row
matches.

The hydration problem exposed by 0103 (SSR editor inputs with `initial_value` not populated) is
handled in 0103's `seed_values` effect.

Verified: `cargo test -p web --all-features` (76 tests), `npm run check` (12/12 + 35/35), and
`npm run content-editing` (save, reset, upload, refused save, Inspect editing) pass.
