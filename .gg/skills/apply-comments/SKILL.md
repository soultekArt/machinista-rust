---
name: apply-comments
description: Process review comments stored in PocketBase (prototype_comments) for the running preview, prototype first then Rust, keeping comment and ticket statuses in sync. Use when review comments are waiting or the user asks to apply them.
---

# apply-comments

Two words carry the whole workflow, keep them apart:

- a **review ticket** is a file, `SPEC/tickets/NNNN-<slug>.md` (four digits, `SPEC/NUMBERING.md`);
- a comment's `ticket` field is that file's bare four-digit id, e.g. `"0026"`.

Reads the review comments left in the live preview on http://127.0.0.1:3001 and walks them through
`SPEC/WORKFLOW.md` rules 2-6: prototype first, then Rust, then the browser checks. Nothing changes a
comment's status before the evidence exists: the checks run at step 6, the status writes start at
step 7.

## Status writes: two explicit routes

- **`POST /__preview/comments/:id/archive`** is the only status write the preview app serves today.
  It sets `status = "archived"`; use it for "handled", never a PATCH.
- **A PATCH to `status`** on `http://127.0.0.1:8090/api/collections/prototype_comments/records/<id>`
  with the admin token moves a comment through the flow (`in_progress`, `prototype_ready`,
  `implemented`, `validated`, `wontfix`). Ticket 0023 adds a preview route and sidebar control for
  it; until then this PATCH is how an agent moves a status. Archiving always goes through the
  endpoint above.

## Steps

0. Prerequisites: `./scripts/check-toolchain.sh` exits 0 and `./scripts/dev-stack.sh` has the stack up.
1. **Read the queue from PocketBase.**
   ```
   curl -s -H "authorization: $(cat .pb_admin_token)" \
     "http://127.0.0.1:8090/api/collections/prototype_comments/records?filter=status%3D%22open%22&perPage=200"
   ```
   Drop the filter for history. The sidebar's default view is the same queue (`active`); handled
   comments sit behind All. Tokens stay in the shell; never print `.pb_admin_token`.
2. **Triage.** Skip `wontfix`, and skip agent-generated rows: bodies starting `e2e ` or `verify `
   are browser-check artefacts, not review - archive them (step 7's endpoint), never process them.
   Status keys have no dashes (`in_progress`, `prototype_ready`). Group the rest by `element_id`.
3. **Map every comment.** Find `element_id` in `SPEC/html/*.html`, then its `data-proto` and Rust
   location in `SPEC/DESIGN.md` section 3. No mapping means stop and report it, do not guess.
4. **Give each comment a review ticket.** Reuse an open ticket whose scope already covers the
   comment, or write `SPEC/tickets/NNNN-<slug>.md` with the next id (`SPEC/NUMBERING.md`),
   blocked-by/blocks, scope and acceptance tests, and add it to the plan's ticket table. One review
   ticket may cover several comments; one comment belongs to exactly one review ticket.
5. **Link the comment to that review ticket and start it.** Set the comment `in_progress` and its
   `ticket` field to the bare id:
   ```
   curl -s -X PATCH -H "authorization: $(cat .pb_admin_token)" -H 'content-type: application/json' \
     -d '{"status":"in_progress","ticket":"0026"}' \
     "http://127.0.0.1:8090/api/collections/prototype_comments/records/<id>"
   ```
6. **Prototype first, then Rust, then checks.** Update the prototype, PATCH `prototype_ready`;
   implement in Rust at the listed location with identical classes and `data-proto`, test first,
   PATCH `implemented`. Then run the host gate, each command on its own:
   `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`,
   `cargo test -p server`, `cargo test -p server --features preview`, `./scripts/dev-stack.sh --build`,
   `npm run check`, and inspect `e2e/screenshots/prototype-view.png`. A failure blocks `validated`.
7. **Validated needs the human.** PATCH `validated` only after a person confirms in the preview.
   With the evidence from step 6 and that confirmation, archive the review ticket, note the comment
   record ids in it, and add a `CONTEXT.md` changelog line.
8. **Retire the run when a review pass ends.** This is a procedure, in this order:

   1. **Open the new run.** Append to `REVIEW_RUNS` in `crates/shared/src/lib.rs`:
      `("r002", "Second run")`. `current_run()` returns the last entry, so every new comment is
      created with the new key (`record_payload` reads it) and the sidebar's `run = "..."` filter
      switches to it.
   2. **Archive the old run's comments** - those whose `run` is the previous key - one by one through
      the endpoint, never a PATCH:
      ```
      curl -s -X POST -H "authorization: $(cat .pb_admin_token)" \
        "http://127.0.0.1:3001/__preview/comments/<id>/archive"
      ```
   3. **Prove it live** before moving on:
      ```
      curl -s "http://127.0.0.1:3001/__preview/comments?view=index&scope=all"
      curl -s "http://127.0.0.1:3001/__preview/run"
      ```
      The first must return no comment of the old run (archived ones are filtered out of `active`
      and `all`) and still return the new run's comments once they exist; the second must report
      the new key. The records stay in PocketBase with `run = "r001"` and are read back with the
      filter `run = "r001"`; they no longer appear in the preview.

## Rules

- The order is fixed: evidence before status. Never write `validated` before step 6 has passed, and
  never `implemented` before the Rust side exists.
- Archiving is the endpoint; a PATCH to `status` never writes `archived`.
- A comment with no review ticket is not work: step 4 first, and the id goes into the comment's
  `ticket`.
- Prototype first, always; a backend comment needs a prototype update too.
- Statuses change only with evidence: test output, `npm run check` summary, screenshot.
- Never delete a comment; `wontfix` for rejected, `archived` once handled. Test rows are archived,
  not deleted.
