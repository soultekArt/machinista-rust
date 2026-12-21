# Application reset

The template machinery is separate from the application (ADR 0009). When this repository starts a
new application, replace the files below; do not edit `crates/web/src/preview/`,
`crates/web/src/manage/`, `crates/web/src/serve.rs` or `crates/shared/src/content.rs` to fit the new
app. Those are the review shell, the editor lifecycle and the content vocabulary.

## What the new application owns

| Area | Files / values |
| --- | --- |
| Registry and identity | `crates/shared/src/site.rs`: pages, sections, fields, static defaults, anchors, per-field rules, names, contact, PWA copy, wordmark, OG image, theme colour, nav, listen links. A second page is a `Page` variant, a row in `Page::ALL`, a `from_path` arm and a `prototype` name. |
| Routes and shell | `crates/web/src/app.rs` (`Route`), `crates/web/src/layout.rs` (the app's header/footer design; it reads `site::*`), `crates/web/src/pages/*` (one module per view). |
| Visual source | `SPEC/html/<view>.html` for every page and the `/manage` prototype, `SPEC/DESIGN.md` sections 1-3, `SPEC/assets/*` (images, icons, wordmark), `SPEC/assets/manifest.webmanifest`. |
| PWA | `crates/shared/src/site.rs`'s PWA constants, `SPEC/assets/sw.js` and `crates/web/src/pwa.rs` (the precache lists must match). |
| Checks | `e2e/checks.json`, the app-specific browser scripts (`card-video.mjs`, `content-editing.mjs`), and the measured ids in `SPEC/DESIGN.md` section 3. |
| History | `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`, `SPEC/archive/features/`, `SPEC/runbooks/`, `SPEC/mockups/`; the previous example's plans and assets stay in `SPEC/archive/`/git, not in the new app's source. Each run leaves its developer validation in `SPEC/runbooks/NNNN-<slug>.md`. |

## Reset checklist

1. **Identity.** Replace the constants in `site.rs` (names, tagline, contact, PWA name/description,
   wordmark/OG paths, theme colour, nav, listen/social links). `app.rs` and `layout.rs` must render
   those constants, not new literals.
2. **Registry.** Replace `Page`, `Page::ALL`/`DEFAULT_PAGE`, `from_path`, `prototype`, `SECTIONS` and
   `FIELDS`. Every field names its page with `Page::key()`, its prototype anchor and a static
   fallback. Put a per-field rule in `Field.validate`, not in `manage/content.rs`.
3. **Views.** Write the prototypes in `SPEC/html/`, translate them in `crates/web/src/pages/`, and
   add each route to `app.rs`. A route and its page/prototype pair must be in the registry mapping.
4. **Assets.** Replace the example images with the new ones in `SPEC/assets/`; keep only files the
   prototype, app, manifest or worker reference. Update `manifest.webmanifest`, `sw.js` and
   `pwa.rs` together.
5. **Manage and Inspect.** The editor and the picker are template code. The new fields appear in
   `/manage` and Inspect because they are in `site.rs`; update the `SPEC/html/manage.html`
   prototype's field rows to the new registry for review, but do not edit `preview/` or `manage/`.
6. **Checks.** Point `e2e/checks.json` at the new ids; update the app-specific browser scripts or
   replace them with the new app's flows. Do not leave a check measured against the previous app.
7. **Verify.** `./scripts/check-toolchain.sh`, `./scripts/check-skills.sh`, both `cargo test -p web`
   sets, `npm run css:check`, `npm run check` and (for a release) `./scripts/prod-smoke.sh`.
   Add a second-page check before declaring the template usable: the new page must get its own
   prototype toggle, comments view, Inspect fields and `/manage` form with no template edits.

## What stays template-owned

`crates/web/src/preview/` (shell, picker, Inspect, comments), `crates/web/src/manage/` (setup, login,
session, content write API), `crates/web/src/serve.rs`, the `AppMode`/comment/run vocabulary in
`crates/shared`, `SPEC/WORKFLOW.md`, the skills, `scripts/`, and the six history folders. These are
copied from the template and upgraded with it, not rewritten per application.
