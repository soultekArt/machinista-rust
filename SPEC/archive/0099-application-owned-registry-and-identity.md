# 0099 - Application-owned registry and identity

Status: done
Phase: implement
Blocked by: 0098
Blocks: 0100, 0101, 0102, 0105, 0107
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
ADR: 0009 (the template/application boundary)

## Scope

Create the seam that lets a new project replace its content, identity and views without editing
the review or editor machinery. This is a wide refactor, so keep the old behaviour as the fixture:
the Soultek home page must render and `/manage` must save exactly as today after the move.

- Split `crates/shared/src/content.rs` into:
  - the **template-owned** content vocabulary: `FieldKind`, `Field`, `Section`, `Content`,
    `Value`, `ManageData`, `ManageView`, and pure helpers. A `Field` names its page by a stable
    string key and may carry an optional validator, so template code does not import an
    application page enum.
  - the **application-owned registry**: pages, sections, fields, static defaults, anchors, slugs
    and widths. Put it in one module (for example `crates/shared/src/site.rs`) that a new project
    replaces, not in the template helpers.
- Move the Soultek identity out of the template surface into the same application-owned module:
  author/product names, tagline, contact, listen links, nav, PWA name/description, wordmark path,
  OG image, copyright and theme colour.
- Change template modules to consume the registry by page key and by constant, never by
  `Page::Home` and never by a Soultek string:
  - `preview/edit.rs`, `manage/content.rs`, `pages/manage.rs`, `layout.rs` and `app.rs` use the
  application module's default page, page list and identity values.
  - `pages/home.rs` may keep Soultek's card behaviour, but any Soultek copy/image/video default it
    reads comes through the registry or the application identity module.
- Keep `AppMode`, `COMMENT_STATUSES`, `REVIEW_RUNS`, `current_run`, `run_label` and
  `comment_status_label` template-owned. Keep `shared` data-only.
- Add `Field::validate` (or an equivalent per-field rule) and move the `card.video_id` rule out of
  `manage/content.rs`; the template validator only checks kind, length and the field's own rule.
- Write `SPEC/templates/app-reset.md`: the complete list of application-owned files and values a
  new project replaces (registry, identity, pages/views, assets, manifest, `e2e/checks.json`,
  DESIGN rows, proto files). Update `.agents/skills/init-app/SKILL.md` step 5/6 to read it and to
  remove the previous example's assets/measured ids; update `add-feature` with the page
  registration steps.
- No page-aware preview/manage behaviour yet: 0100-0102 use this seam. The default page remains
  Home, but via `site::default_page()` rather than a literal.

## Acceptance tests

- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` and both test
  sets pass; the existing component/route tests are unchanged except imports.
- Template modules (`preview/`, `manage/`, `serve.rs`, `pwa.rs`) contain no `Page::Home`, `"home"`
  page literal, Soultek field key, `soultek/` asset path or "Soultek" copy. The application shell
  (`app.rs`, `layout.rs`, `pages/`) renders identity through `site::*` constants and has no new
  literal copy or asset path. A grep pinned by the ticket (or a code-review checklist) records the
  result.
- The Soultek home renders from the application registry; a saved `hero.title` still overrides
  the static fallback, and `/manage` still lists the 11 fields in the same order.
- A field's invalid value is refused by its own registry rule, not by a key check in
  `manage/content.rs`; removing `card.video_id` from the registry has no special branch left.
- `SPEC/templates/app-reset.md` names every application-owned path; `init-app`/`add-feature`
  point at it.
- The page enum, `SECTIONS`, `FIELDS`, identity and PWA constants live in one replaceable module,
  not scattered through `shared/src/lib.rs`.

## Outcome

Implemented 2026-11-25. `crates/shared/src/content.rs` is now template vocabulary only: `Section`,
`FieldKind`, `Field` (with a page key and an optional `FieldValidator`), `Content`, `ManageData`,
`ManageView` and pure filters. `crates/shared/src/site.rs` is the application-owned registry and
identity: `Page`/`Page::ALL`/`DEFAULT_PAGE`, sections, the 11 fields, the video-id rule, the names,
contact, PWA copy, wordmark/OG/listen-icon paths, listen/social links and nav. `Content` carries its
registry defaults, so a first render without PocketBase still has every fallback.

The soultek identity block left `shared/src/lib.rs`; the template keeps `AppMode`, the comment/run
vocabulary and their tests. `PagePath` is gone (it was unused). `app.rs`, `layout.rs` and the pages
are the application shell and read `site::*`; they contain no new literal identity/asset path. The
preview and manage modules no longer name `Page::Home`, a home field key or a soultek asset:
`inspect.js` reads the frame's `data-page`, and 0100 supplies the resolved page. The video rule is
on `Field::validate`, not a key branch in `manage/content.rs`.

`SPEC/templates/app-reset.md` lists every application-owned path and the reset checklist;
`init-app` now adds that reset to its tickets and `add-feature` says a new page is registered in
`site.rs` plus route/view/prototype, not in the template modules.

Verified: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, shared
tests (21), prod web tests (59) and preview web tests (76) pass; `node --check inspect.js` passes.
