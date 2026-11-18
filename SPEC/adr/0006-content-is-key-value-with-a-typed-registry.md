# 0006 - Editable content is key/value in PocketBase with a typed Rust registry

Status: accepted (2026-11-16)

## Context

The artist must change the home page's copy, artwork, video id and links without a deploy. The
options were typed columns on a page record, one collection per section, or a key/value store.
PocketBase 0.40 cannot add a field to an existing collection, so a typed column per field costs a
copy-and-rename migration for every new field; the page's content is also small, flat and mostly
text.

## Decision

`page_content` holds one row per field: `page`, `key`, `value` (text), `asset` (file, optional),
unique on page+key. The fields that exist, their labels, kinds (text, multiline, url, email, image),
the prototype anchor each one edits, and the static default live in a Rust registry in
`crates/shared`; writes validate against it and an unknown key is refused. The public page reads a
field and falls back to the registry's default when the row or the value is absent.

## Consequences

- Adding a field is a registry entry, a prototype form row and tests — no migration.
- The database is untyped: the registry is the only contract, so it must stay the only write path.
- A static default is always a valid render: the page never depends on PocketBase being up.
- The collection is public-read and editor-write; it holds public content only.
- Reads go through the server with a short cache, so the browser never sees PocketBase.
