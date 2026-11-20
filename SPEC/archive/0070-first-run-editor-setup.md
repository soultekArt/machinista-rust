# 0070 - First-run editor setup end to end

Status: done
Phase: implement
Blocked by: 0069, 0071
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0069 (comments `b189yyy9s3ew24u`, `2nmvmyo42k6i8e7`), 0071 (comments `bq7zr5uhnpodily`, `58l0a2wrwaqz6s1`); ADR 0008

## Scope

- **Empty check.** The server asks PocketBase whether `editors` has any record (admin token, server
  side). Empty -> `/manage` renders 0069's setup state; not empty -> the normal sign-in card. The
  server-rendered state and the client's `/manage/state` check agree, so hydration never flashes the
  wrong card. Without `POCKETBASE_ADMIN_TOKEN` the check cannot run: render the sign-in card and
  refuse setup with 503 (never leak the token or PocketBase errors).
- **Create.** `POST /manage/setup` (same-origin guard like sign-in) takes email, password and
  confirm, validates them, **re-checks emptiness at write time**, creates the one `editors` record
  through PocketBase with the admin token, signs the editor in through the existing session, and
  redirects 303 to `/manage` (the editor form). A second attempt, or a lost race, is 409 and creates
  nothing. Bad email, short password or mismatched confirm redirects to `/manage?error=setup` (the
  0058 sign-in pattern) and re-renders the setup card with
  `#manage-setup-error`. The password is never echoed or logged.
- **Once set up, closed.** With an account present, the setup state is not rendered and
  `POST /manage/setup` is refused. There is no other signup route.
- **Login copy.** The sign-in card loses its subtitle in Rust, matching 0069.
- **Error slot.** Both cards reserve the error line in Rust (0071), so a failed sign-in or setup
  does not resize the card or move the submit; the error keeps `role="alert"` and stays out of the
  accessibility tree when absent.
- **Docs.** README's configuration section says `POCKETBASE_ADMIN_TOKEN` is needed until the first
  editor is created, and why; CONTEXT.md's changelog entry lands with the run's commit.

## Acceptance tests

- Route tests (mock PocketBase, the auth tests' seam): empty -> setup renders, create succeeds and
  sets the session cookie, redirect is 303; account present -> 409, no create call; invalid input ->
  303 to `/manage?error=setup` with the error marker, no create call; cross-origin -> 403; missing
  token -> 503. A render
  test pins the setup card's ids and the login card's missing subtitle.
- DOM: `/manage?__preview_frame=1` on an empty collection has `#manage-setup` (one `h1` with
  `#manage-title`) and no `#manage-login`; with an account it has `#manage-login`, no setup ids, and
  no subtitle text. With the error shown, each card's box and the submit's position are unchanged
  (the 0071 slot).
- Live: on an empty `editors` collection, creating the account lands on `#manage-editor` signed in;
  reloading `/manage` shows the login for a stranger; a second setup POST is refused. The e2e check
  asserts the refusal with its temporary editor present.
- `cargo fmt --check`, clippy `-D warnings`, both test sets, `npm run css:check`, `npm run check`,
  `npm run content-editing` all green; app matches 0069 in preview at 375/768/1280.

## Outcome

Done (2026-11-18). `crates/web/src/manage/setup.rs`: the empty check (admin token, server side;
`Err` never reads as empty), `POST /manage/setup` with the sign-in same-origin guard, re-check at
write time, 409 for a second attempt or lost race, 503 without a token, and the existing session
signing the new editor in (opaque cookie, 303 to `/manage`). The server render and the client agree
through the embedded `#manage-view-data`, so hydration never flashes the wrong card. Invalid input
redirects to `/manage?error=setup` (the 0058 sign-in pattern; the ticket's first "422" wording was
corrected to match it) and re-renders the setup card with `#manage-setup-error`; nothing is echoed
or logged. The login card lost its subtitle (0069) and both cards reserve the error line (0071).

Evidence: 9 route tests in `setup.rs` (create + cookie, second attempt 409 with no create call,
short password / mismatched confirm / bad email with no create call, cross-origin 403, no token
503); render tests for the setup card ids, the single `h1#manage-title`, the login card's removed
subtitle and both error slots. `cargo test -p web --all-features` 54 passed, prod-mode 48 passed.
Live: `npm run content-editing` 15/15 - the setup card on an empty `editors`, the form creating the
one editor, 409 while one exists, no second record; cleanup deletes the created editor so the first
run stays available. Card and submit geometry match the 0069 prototype at 375/768/1280 (card
343x596 / 448x540, submit at the same offset). README's `POCKETBASE_ADMIN_TOKEN` row and `.env.example`
now say the first-run setup needs the token. A fresh `pb_data` no longer blocks the stack: `dev-stack.sh`
upserts the superuser from `.env` (it needs `--dir=/pb_data`; the image does not create one).

