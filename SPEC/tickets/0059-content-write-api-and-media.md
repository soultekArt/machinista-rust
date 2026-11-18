# 0059 - Content write API, uploads and media route

Status: review
Phase: implement
Blocked by: 0057
Blocks: 0060, 0061, 0062
Plan: `SPEC/plans/0055-content-editing.md`

## Scope

- Authenticated endpoints (server functions or Axum JSON routes; the session cookie decides), all
  same-origin:
  - Save the changed fields of a page (`{page, values}`), validated against the registry: an
    unknown key is 422, each kind enforces its rule (url http(s), email shape, video id
    `[A-Za-z0-9_-]{11}`, text/multiline length and non-empty), and an image key cannot be saved as
    text.
  - Reset one field (deletes its row) so the read service returns the static default.
  - Upload an image for an image field: multipart, png/jpeg/webp by content type and magic bytes,
    at most 5 MB, stored on the row's `asset`, replacing the old file.
- Each write uses the editor's token and then `invalidate(page)`.
- `GET /content/media/<page>/<key>` is public: resolve the row's asset, stream it from PocketBase
  with its content type and `Cache-Control: public, max-age=31536000, immutable`; 404 for an
  unknown field or row. The page never links PocketBase directly.
- Errors are typed and never echo a PocketBase body.
- Tests: the validation matrix per kind; 401 without a session; save → read override; reset →
  default; upload accept/reject; media headers and 404; the cache is invalidated after a write.

## Acceptance tests

- With a session, a text save is visible on the next read; reset returns the static value.
- `image/svg+xml` and a file over 5 MB are refused with 422; a png is served at
  `/content/media/...` with the right type and immutable caching.
- Unauthenticated or cross-origin writes are 401/403; no raw upstream body is returned.
- `cargo test -p web` in both feature sets.

## Outcome

`crates/web/src/manage/content.rs` adds `POST /manage/content` (save the changed fields),
`POST /manage/content/reset` (delete a row → the fallback returns), `POST /manage/media` (png/jpeg/webp
by content type, ≤5 MB, stored on the row's asset) and the public `GET /content/media/{page}/{key}`
(streams the file with its type and immutable caching). Every write needs the editor session and a
same-origin request; values are validated against the registry (unknown key, kind rules, the video
id shape, lengths) and the cache is invalidated after each write. The PocketBase token does the
write; no raw upstream body is returned.

Live smoke (temporary editor, removed afterwards): sign-in 303 + cookie, save 200 (row visible in
PocketBase), upload 200, media 200 `image/png`, reset 200, page_content back to 0 rows. Unit tests
cover the validation matrix and the page key.
