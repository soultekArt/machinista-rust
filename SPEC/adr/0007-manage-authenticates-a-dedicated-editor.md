# 0007 - /manage authenticates a dedicated editor account, server-side

Status: accepted (2026-11-16); superseded in part by 0008 (the first account can be created at `/manage` while `editors` is empty)

## Context

`/manage` is for the artist, not the public. The options were the PocketBase superuser the review
tooling already uses, a shared password in the server environment, or a dedicated auth collection.
The superuser administers PocketBase itself and the review comments; a shared password has no
account, no password change and no per-write identity.

## Decision

A PocketBase auth collection `editors` with one account. The Dioxus server calls
`auth-with-password`, keeps the returned token in an in-memory session keyed by a random id, and
sets that id in an HttpOnly, SameSite=Strict cookie scoped to `/manage` (Secure in prod). Writes go
through the server with the editor's token, so `page_content` needs no admin token and the browser
never sees a credential. Preview's Inspect keeps the existing preview-only admin-token path.

## Consequences

- One identity to create and reset, through PocketBase's admin UI; no self-service reset.
- A server restart signs the editor out; acceptable for a one-editor site.
- The session cookie is scoped to `/manage`; the public page carries no auth.
- CSRF is covered by SameSite=Strict plus a same-origin check on writes.
- Prod no longer needs `POCKETBASE_ADMIN_TOKEN` for content; the review tooling still does.
