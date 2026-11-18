# 0058 - Editor sign-in, session and sign-out

Status: review
Phase: implement
Blocked by: 0057
Blocks: 0060
Plan: `SPEC/plans/0055-content-editing.md`
ADR: `SPEC/adr/0007-manage-authenticates-a-dedicated-editor.md`

## Scope

- In-memory session store: a random 32-byte id (hex) → the PocketBase token and an expiry; 8 hours,
  capped by the token's own expiry; bounded (one editor). A restart signs the editor out.
- `POST /manage/sign-in` (urlencoded email + password) calls PocketBase `auth-with-password`, then
  sets `manage_session=<id>; HttpOnly; SameSite=Strict; Path=/manage; Max-Age=28800` (`Secure` in
  prod) and redirects 303 to `/manage`. A wrong password redirects to `/manage?error=credentials`;
  PocketBase unavailable to `?error=unavailable`. Raw PocketBase bodies are never echoed.
- `POST /manage/sign-out` deletes the session, clears the cookie and redirects 303 to `/manage`.
- A same-origin guard (Origin/Referer) on both routes and on the write API; a cross-origin POST is
  403.
- A session accessor used by the /manage view and the write routes: no cookie, expired or unknown
  id → no editor.
- Configuration (PocketBase URL, editor collection) from the environment like the preview config;
  no token in the repo.

## Acceptance tests

- Wrong password: 303 with `error=credentials` and no cookie. Correct: the cookie is HttpOnly,
  SameSite=Strict and Path=/manage, and its value is not the PocketBase token. Sign-out clears it.
- The PocketBase token never appears in a body or a non-cookie header.
- Route tests with a mocked auth endpoint (success, 400, 503); expiry and restart behaviour.
- An unauthenticated write is refused with 401.

## Outcome

`crates/web/src/manage/session.rs` keeps id → PocketBase token in memory (8h, lazily dropped on
expiry) behind `manage_session` (HttpOnly, SameSite=Strict, Path=/manage, Secure in a prod build).
`manage/auth.rs` adds `POST /manage/sign-in` and `/manage/sign-out`: a same-origin guard, PocketBase
`auth-with-password`, a 303 back to `/manage` with the cookie on success and
`?error=credentials`/`?error=unavailable` otherwise; sign-out removes the session and clears the
cookie. The token is never in the cookie or a body. Tests: 4 session/cookie/origin and 3 route tests
against a mock PocketBase (wrong password, success with an opaque cookie, cross-origin 403).
