# 0023 - Comment status and ticket link from the review UI

Status: todo
Blocked by: 0020
Blocks: none
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D4)

## Scope

- Prototype first: extend `SPEC/html/<view>.html` review affordances only where needed (status
  chip, ticket field in the sidebar's markup, not in the page).
- `preview/mod.rs`: `PATCH /__preview/comments/:id` accepting `status` and `ticket`, validated
  against `shared::COMMENT_STATUSES` (unknown status → 422) and the ticket id shape `\d{4}`.
  Token stays server-side.
- PocketBase migration: add `ticket` field (additive; the comment collection cannot take a new
  field directly at 0.40, so follow the copy-and-rename pattern of `1750000201`).
- `inspect.js`: each comment row gets a status select and a ticket input, saving through the PATCH.
- `apply-comments` skill: update statuses through the same route, so UI and agent share one
  state machine; note the mapping ticket `in-progress` ↔ comment `in_progress`.
- `SPEC/WORKFLOW.md` "Statuses": the two stay in sync because both write the same field.

## Acceptance tests

- Route tests: valid status/ticket → 200 and PocketBase receives them; unknown status → 422;
  bad ticket id → 422; no token → 503; token never echoed.
- Migration `up` on a copy of the dev database keeps every existing comment (checked live, not
  wiped).
- `e2e`: change a comment's status in the sidebar, reload, the new status is shown.

## Outcome

(pending)
