# 0008 - First-run setup claims the empty editors collection

Status: accepted (2026-11-18)

## Context

ADR 0007 makes the one `editors` account a PocketBase superuser task: the collection has no public
signup (`createRule: null`) and no self-service reset. The artist asked, in review comment
`2nmvmyo42k6i8e7`, for `/manage` to offer a sign-up form when no editor exists yet, so the first
deployment does not need the PocketBase admin UI.

The choice is security-relevant: whoever reaches the page before the account exists can create it.

## Decision

When the `editors` collection has **no records**, `/manage` shows a setup card (email, password,
confirm) instead of the sign-in card. `POST /manage/setup` is server-side: it re-checks that the
collection is still empty at write time, creates the single account through PocketBase with the
server-held admin token, signs the editor in with the normal session, and redirects to the editor.
Once one record exists, the setup state is not rendered and the write route is refused (409). There
is no other public signup; additional accounts and password resets stay a superuser task.

## Consequences

- The first visitor to `/manage` after the first deploy owns the site. Deployments must open
  `/manage` and finish setup immediately; the review stack's database already has an editor, so the
  state only appears on a genuinely empty collection.
- The prod server now needs `POCKETBASE_ADMIN_TOKEN` until setup is complete (the create is an
  auth-collection write no editor can perform). Without it the server cannot check emptiness and
  refuses setup with 503; the sign-in card still renders.
- ADR 0007's "create through PocketBase's admin UI" now applies to the first account only until
  setup runs; the rest of it (server-side session, HttpOnly cookie, editor writes) is unchanged.
- The race is closed by re-checking emptiness on the write, not by trusting the rendered state.
