# 0009 - Template machinery and application code have one boundary

Status: accepted (2026-11-25)

## Context

The template's review and editor tooling (the preview shell, Inspect, the comment routes, `/manage`
and its setup/login/session lifecycle) must work for whatever application the developer builds next.
In the Soultek run it worked only because the application happened to have one page whose fields were
registered on `Page::Home`; the preview shell guessed prototypes from a hardcoded path match, Inspect
read and wrote the home page, and `/manage` rendered the home form. A new page would have received the
home prototype, the home comments view and the home content fields.

## Decision

The application and the template have one seam:

- **Template-owned:** `crates/web/src/preview/`, `crates/web/src/manage/`, `crates/web/src/serve.rs`,
  `crates/web/src/pwa.rs` and the shared review vocabulary (`AppMode`, `COMMENT_STATUSES`,
  `REVIEW_RUNS`, `current_run`). These modules may name a page only through the application
  registry, never a specific page, field, route or asset.
- **Application-owned:** one registry module in `crates/shared` holding the pages, sections, fields,
  static defaults, anchors, per-field rules and the application identity (names, contact, nav,
  listening links, PWA copy, wordmark, OG image, copyright); the app's routes and page shell
  (`crates/web/src/app.rs`, `layout.rs`, `pages/`); its assets, manifest and measured browser-check
  ids. A new project replaces these; the shell reads identity through the registry rather than new
  literals.
- A page declares its route path and prototype name in the registry. The review shell resolves the
  frame's page from that declaration; Inspect and `/manage` carry the page key with every read and
  write, and writes are refused when the field does not belong to the requested page.
- `SPEC/templates/app-reset.md` lists the application-owned files. `init-app` replaces them; a
  feature that adds a page registers it in the same module.

## Consequences

- A new page gets the preview bar, its own prototype toggle, page-scoped Inspect and a `/manage` form
  by registering one page, without editing `preview/` or `manage/`.
- `Page::Home` and Soultek strings are not part of the template machinery; a grep of those modules is
  a code-review check.
- The registry is the only write contract: a field key, its page and its rule are validated together.
- Historical app data is not deleted from git; the current example stays as the worked case until a
  project replaces it.
- The application boundary is testable: a second-page fixture must get its own view, fields and
  editor page with no template changes.
