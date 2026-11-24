# 0023 - Comment status and ticket link from the review UI

Status: review
Blocked by: none (0020 done)
Blocks: none
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D4); re-scoped to the Dioxus shell by
`SPEC/plans/0029-dioxus-migration-and-skill-set.md` phase B

## Scope

- `crates/web/src/preview/comments.rs` and `preview/mod.rs`: `PATCH /__preview/comments/:id`
  accepting a partial `status` and/or `ticket`. A status must be one of `shared::COMMENT_STATUSES`
  and never `archived` (that is the archive route's job); an unknown status → 422. A ticket is
  empty or exactly four digits → 422 otherwise. A malformed id → 400. The admin token stays
  server-side and never reaches the browser; without it the route answers 503.
- No PocketBase migration: `ticket` exists on `prototype_comments` since
  `1750000000_init_review_collections.js`, so existing comments keep it.
- `crates/web/src/preview/inspect.js`: each comment row gets a status select (the flow statuses,
  not `archived`) and a four-digit ticket input, both saving through the PATCH; `shell.css` styles
  them like the sidebar's other controls.
- `.agents/skills/apply-comments/SKILL.md`: update flow statuses through the same route, so the UI
  and the agent share one state machine; record the mapping ticket `in-progress` ↔ comment
  `in_progress`.
- `SPEC/WORKFLOW.md` "Statuses": both write the same field through the route.
- The prototype files do not change: the sidebar is shell chrome, not part of the reviewed page.

## Acceptance tests

- Route tests (router-level, mock PocketBase): valid status/ticket → 200 and PocketBase receives
  them; unknown status → 422; `archived` through the PATCH → 422; bad ticket id → 422; empty
  patch → 422; no token → 503; token never echoed.
- The live collection still carries `ticket` and every existing comment keeps its value (checked
  live, not wiped).
- `e2e`: change a comment's status and ticket in the sidebar, reload, both are shown.

## Outcome (2026-11-24)

- Route: `PATCH /__preview/comments/:id` (`comments::update_comment`), wired in `preview/mod.rs`.
  `router_with(PreviewConfig)` is the seam the route tests use to hand it a mock PocketBase.
  A partial `{status, ticket}` is validated: known flow statuses only (`archived` is refused; the
  archive route owns it), ticket empty or four digits, an empty patch refused, an unsafe id
  refused. The admin token stays server-side and never reaches the browser.
- No migration: `ticket` has existed on `prototype_comments` since
  `1750000000_init_review_collections.js`; the live collection still carries it and every existing
  comment kept its value (nothing wiped).
- Sidebar: each comment row has a flow-status select and a ticket input; both write through the
  same route the `apply-comments` skill uses. `shell.css` styles them like the sidebar's other
  controls.
- Docs: `apply-comments` "Status writes" and `WORKFLOW` "Statuses" name the route and the
  ticket `in-progress` ↔ comment `in_progress` mapping.
- The sidebar's run line read `run r003 · undefined · ...`: `/__preview/run` returned only
  `{"run":...}` while `inspect.js` destructures `{run, label}`. The route now returns both, pinned by
  `the_run_endpoint_names_the_run`.
- Evidence:
  - `cargo test -p web --all-features`: 69 passed, including 8 new patch-route tests (status, ticket,
    unknown status, archived, empty patch, malformed ticket, no token 503, unsafe id) and the
    run-label test.
  - `cargo test -p web --no-default-features --features server`: 54 passed.
  - `cargo clippy --all-targets --all-features -- -D warnings` and `cargo fmt --check`: clean.
  - `./scripts/commit-gate.sh --full`: `commit gate: ok`, exit 0; prototype suite 35/35, including
    "a comment's status and ticket survive a reload".
  - e2e 0081 now reads whichever `/manage` form is live (first-run setup vs sign-in) because an
    editor account exists in the dev database; every assertion is unchanged.
- Confirmed by the developer (close-run invoked) and archived to `SPEC/archive/`.
