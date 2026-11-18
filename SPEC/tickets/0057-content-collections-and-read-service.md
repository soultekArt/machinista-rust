# 0057 - Content collections, registry and read service

Status: review
Phase: implement
Blocked by: none
Blocks: 0058, 0059, 0061, 0062
Plan: `SPEC/plans/0055-content-editing.md`
ADR: `SPEC/adr/0006-content-is-key-value-with-a-typed-registry.md`

## Scope

- Migration `pocketbase/pb_migrations/1750000400_page_content.js`, additive only:
  - `editors`: an auth collection (email/password) with signup closed; the operator creates the one
    account in PocketBase's admin UI. No credential in code or in the migration.
  - `page_content`: `page` (text), `key` (text), `value` (text), `asset` (file, single, max 5 MB,
    png/jpeg/webp); unique index on (page, key); API rules public list/view, editor-only
    create/update/delete (`@request.auth.collectionName = "editors"`; verify the 0.40 rule syntax,
    fall back to `@request.auth.id != ""`).
- `crates/shared/src/content.rs`: `Page`, `FieldKind` (text, multiline, url, email, image), `Field`
  (key, page, label, kind, anchor, default, max length) and `FIELDS` with the 11 fields of the
  plan's table; lookup by key and listing by page.
- `crates/web/src/content.rs` (server feature): read the page's rows from PocketBase, `merge` them
  with the registry, and keep a 30s cache with `invalidate(page)`. `merge` is pure so it is
  testable without PocketBase: absent or empty row → the default, an unknown key is ignored, an
  image row yields the media URL.
- The media URL builder `/content/media/<page>/<key>?v=<updated>` (the route itself is 0059).

## Acceptance tests

- The migration applies to the existing database with the comment and newsletter counts unchanged
  (checked live; never wipe `pb_data`).
- An unauthenticated create on `page_content` is refused; the public read works.
- Tests: registry keys unique; every `anchor` present in `SPEC/html/index.html` (include_str); merge
  fallback, override, empty, unknown and image; cache hit, TTL and invalidate.
- `cargo test -p web` in both feature sets.

## Outcome

`pocketbase/pb_migrations/1750000400_page_content.js` (additive) creates the `editors` auth
collection (signup closed; the account is made in PocketBase's admin UI) and `page_content`
(page/key/value/asset, unique page+key, public read, editor-only writes via
`@request.auth.collectionName = "editors"`). Applied live on the existing database: comments 135 and
newsletter 20 before and after; an unauthenticated create is refused; a temporary editor could
create and delete a row (probe removed).

`crates/shared/src/content.rs` holds the registry (11 fields: key, page, label, kind, anchor,
static default, max) and the lookup helpers; `crates/web/src/content.rs` merges PocketBase rows with
the registry (defaults for absent/blank rows, media URLs for images, unknown keys ignored) behind a
30-second per-page cache with `invalidate`. Tests: 4 registry (every anchor present in
`SPEC/html/index.html`) and 5 merge/cache, green in both feature sets.
