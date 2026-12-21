---
name: apply-comments
description: Turn the review comments left in the live preview (PocketBase prototype_comments) into tickets. Triage, map each comment to its element id, clarify misunderstandings with grill-with-docs, create tickets with to-tickets, link the comments, then automatically continue the affected prototype/implement loop until an updated runbook handoff. Use when feedback comments are waiting during runbook validation or the developer asks to apply them.
---

# apply-comments

Two words, kept apart:

- a **review ticket** is a file, `SPEC/tickets/NNNN-<slug>.md` (`SPEC/NUMBERING.md`);
- a comment's `ticket` field is that file's bare four-digit id, e.g. `"0026"`.

This skill turns comments into tickets and then continues the run's automated loop for the affected
phase(s). Implementation is `implement`, prototype changes are `prototype`; the loop ends at the
updated validation runbook handoff, not at a ticket handover.

## Status writes

- **Archive:** `POST /__preview/comments/:id/archive` sets `status = "archived"`. Use it for "handled";
  never a PATCH.
- **Flow statuses** (`in_progress`, `prototype_ready`, `implemented`, `validated`, `wontfix`) and the
  ticket link: `PATCH http://127.0.0.1:3001/__preview/comments/<id>` with a JSON body such as
  `{"status":"in_progress","ticket":"0023"}` (either field alone is fine, `ticket` empty unlinks).
  The route holds the admin token server-side and validates both; it never writes `archived`. The
  sidebar's status select and ticket input call the same route, so the UI and the agent share one
  state machine.
- **Ticket mapping.** A ticket's status uses a dash (`in-progress`, `SPEC/NUMBERING.md`); a comment's
  key cannot (`in_progress`, PocketBase 0.40). They name the same state.

## Steps

0. **Gate.** `./scripts/check-toolchain.sh` exits 0; `./scripts/dev-stack.sh` is up.
1. **Read the queue.**
   ```
   curl -s -H "authorization: $(cat .pb_admin_token)" \
     "http://127.0.0.1:8090/api/collections/prototype_comments/records?filter=status%3D%22open%22&perPage=200"
   ```
   Never print `.pb_admin_token`.
2. **Triage.** Archive browser-check artefacts (bodies starting `e2e ` or `verify `), never process
   them. Group the rest by `element_id`.
3. **Map.** Find each `element_id` in `SPEC/html/*.html`, then its `data-proto` and Rust location in
   `SPEC/DESIGN.md` section 3. No mapping means stop and report it; never guess.
4. **Clarify with `grill-with-docs`.** Read `.agents/skills/mattpocock/grill-with-docs/SKILL.md` and
   `.agents/skills/mattpocock/domain-modeling/SKILL.md`. For any comment whose intent is unclear, ask
   the developer one question at a time, with the comment text and the element in front of you.
   A comment that is a misunderstanding gets a short written answer back to the developer and is
   set to `wontfix` only after they agree.
5. **Create tickets with `to-tickets`.** Read `.agents/skills/mattpocock/to-tickets/SKILL.md`. Reuse an
   open ticket whose scope already covers the comment, otherwise write a new one with the next free
   id. Each ticket has `Phase: prototype` (visual change) or `Phase: implement` (behaviour), scope and
   acceptance tests. One comment belongs to exactly one ticket; one ticket may cover several comments.
   Add new tickets to the plan's ticket table.
6. **Link and mark.** For each comment, PATCH the preview route above with
   `{"status":"in_progress","ticket":"<id>"}`. The comment stays `in_progress` until `prototype`
   moves a visual comment to `prototype_ready` or `implement` moves it to `implemented`.
7. **Continue the loop.** Do not stop at a ticket handover. After linking the comments:
   - pending `Phase: prototype` tickets -> read `.agents/skills/prototype/SKILL.md` and execute it
     now; it runs the pending prototype tickets, the automated review, then calls `implement`.
   - only `Phase: implement` tickets pending -> read `.agents/skills/implement/SKILL.md` and execute
     it now (every prototype ticket must be `review` or `done`).
   - The loop runs the full automated review, updates `SPEC/runbooks/NNNN-<slug>.md` for the new
     work and stops at the updated runbook handoff (or a `Status: blocked` runbook). Do not run
     `close-run`: the developer must re-validate the updated runbook first.

## Rules

- Evidence before status: no comment moves past `in_progress` from this skill.
- Archiving is the endpoint; a PATCH never writes `archived`.
- A comment with no ticket is not work: step 5 comes first.
- A ticket handover is not a stop: after creating and linking tickets, continue the affected loop
  until the runbook is updated.
- A backend comment still needs its prototype update before Rust; the ticket says so.
- Never delete a comment.

## Retiring a run (used by close-run)

When `close-run` finishes a run, this procedure rotates the run key:

1. Append the new run to `REVIEW_RUNS` in `crates/shared/src/lib.rs`, e.g. `("r002", "Second run")`.
   `current_run()` returns the last entry, so new comments take the new key.
2. Archive the old run's comments (`run` = the previous key) one by one, through the archive endpoint:
   `curl -s -X POST -H "authorization: $(cat .pb_admin_token)" "http://127.0.0.1:3001/__preview/comments/<id>/archive"`.
3. Check live: `curl -s "http://127.0.0.1:3001/__preview/comments?view=index&scope=all"` must not list
   old-run comments, and `curl -s "http://127.0.0.1:3001/__preview/run"` must report the new key.
   Archived records stay in PocketBase with their old `run` value.
