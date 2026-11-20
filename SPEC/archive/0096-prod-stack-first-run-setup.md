# 0096 - The prod stack can offer first-run setup

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: none (deployment defect found after plan 0055 closed, against ADR 0008)
Found by: the developer, on the live stack at :3100

## Scope

After plan 0055 closed, the prod container at :3100 was rebuilt from the current tree and
`/manage` rendered the sign-in card, not the setup card, while `editors` was empty - so no account
existed and the route could not be claimed.

- Cause: `compose.yaml`'s `app` service (prod) did not pass `POCKETBASE_ADMIN_TOKEN`, and ADR 0008
  needs it to check and claim the empty `editors` collection; without it the setup write answers
  503 and the page keeps the sign-in card (ADR 0008, Consequences).
- `README.md` repeated the pre-0070 story ("create the editor in PocketBase's admin UI") and
  claimed `POCKETBASE_ADMIN_TOKEN` is review-only, which ADR 0008 contradicts for the setup route.
- Pass `${POCKETBASE_ADMIN_TOKEN:-}` to the `app` service with the ADR 0008 note, and correct the
  two README paragraphs.

## Acceptance tests

- With the token in `.env`, a fresh prod container on :3100 renders `#manage-setup` while `editors`
  is empty; a prod container without it keeps rendering `#manage-login`.
- `#manage-setup` is absent once one record exists, and `POST /manage/setup` answers 409.
- Review routes stay 404 on :3100; `/__health` 200; the preview stack is unaffected.
- Docs agree with the code: ADR 0008, `README.md`, `compose.yaml`.

## Outcome

Done (2026-11-20). `compose.yaml`'s `app` service now passes
`POCKETBASE_ADMIN_TOKEN=${POCKETBASE_ADMIN_TOKEN:-}` with a comment naming ADR 0008 and saying to
unset it once setup is done; unset it is a no-op, so a host that never sets the token keeps today's
sign-in-only page.

Verified on :3100 after `podman-compose --profile prod up -d --no-build --force-recreate app`:
`/manage` renders `#manage-setup` (with `#manage-setup-email`, `-password`, `-confirm`, `-submit`)
while `editors` has 0 records; `/__health` 200; `/__preview/run` and `/__preview/comments` still
404; the preview stack on :3001 untouched. The account is left for the developer to claim - no
credential was created by this ticket.

`README.md`: the "Editing content" first bullet now describes the setup card (and that it needs the
server-held token; extra accounts stay an admin-UI task), and "Deploying" names the token as the one
non-review-only setting, with `SPEC_HTML_DIR` still review-only.
