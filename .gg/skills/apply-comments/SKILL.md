---
name: apply-comments
description: Process review comments stored in PocketBase (prototype_comments) for the running preview, prototype first then Rust, keeping comment and ticket statuses in sync. Use when review comments are waiting or the user asks to apply them.
---

# apply-comments

Reads the review comments left in the live preview on http://127.0.0.1:3001 and walks them through
`SPEC/WORKFLOW.md` rules 2-6: prototype first, then Rust, then the browser checks.

## Steps

0. Prerequisites: `./scripts/check-toolchain.sh` exits 0 and `./scripts/dev-stack.sh` has the stack up.
1. Read the comments: `curl -s -H "authorization: $(cat .pb_admin_token)" "http://127.0.0.1:8090/api/collections/prototype_comments/records?filter=status%3D%22open%22"` for the queue, or the full record list without the filter for history. In the sidebar the same queue is the default view; handled comments sit behind the All filter. Tokens stay in the shell; never print `.pb_admin_token`.
2. Drop the noise: skip `wontfix` and the smoke-test record. Status keys have no dashes (`in_progress`, `prototype_ready`). Group the rest by `element_id`.
3. For each comment: find `element_id` in `SPEC/html/*.html` (while validating the template: `SPEC/demo/html/*.html`), then its `data-proto` and Rust location in `SPEC/DESIGN.md` section 3. No mapping means stop and report it, do not guess.
4. Open `SPEC/tickets/NNNN-<slug>.md` (blocked-by/blocks, scope, acceptance) and set the comment to `in_progress` with that `ticket`.
5. Update the prototype first, then set `prototype_ready`.
6. Implement in Rust at the listed location with identical classes and `data-proto`; add or adjust a test first.
7. When the ticket is archived, set the comment to `validated` and then `archived` (older feature run; it leaves the current preview), and note the record id in the archived ticket.
8. Checks, same flags as the host gate: `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo test -p server`, `cargo test -p server --features preview`.
9. `./scripts/dev-stack.sh --build`, then `npm run check`; inspect `e2e/screenshots/compare-prototype.png`. A failure blocks `validated`.
10. Set `implemented`, then `validated` only after the human confirms; archive the ticket (step 7) and add a `CONTEXT.md` changelog line.

## Rules

- Prototype first, always; a backend comment needs a prototype update too.
- Statuses change only with evidence: test output, `npm run check` summary, screenshot.
- Never delete a comment; `wontfix` is a status.
