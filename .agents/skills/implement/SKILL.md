---
name: implement
description: Implement the pending phase-2 issues of the current run (backend features and the end-to-end pass) on one branch, test-first, in the order the blocking edges allow. After all are done, run the automated UI review; any UI change goes back through design-taste-frontend before backend work continues. Ends with a human review handover. Use after the prototype is approved, or to pick up tickets from add-feature or apply-comments.
---

# implement

Inspired by `mattpocock/implement-spec`: it works the ready frontier of pending tickets, not one
ticket at a time. The scope is strictly the pending issues of the run. A ticket that is not in
`SPEC/tickets/` is not work.

## Steps

0. **Toolchain gate.** `./scripts/check-toolchain.sh` exits 0; `./scripts/dev-stack.sh` is up.
1. **Resume the state.** `cat .agents/skills/resume-run/SKILL.md` and follow its state read. Stop if
   the prototype is not approved for the views this ticket touches (a `review` ticket with open
   comments blocks its view).
2. **Pick the frontier.** The pending tickets (`todo`, `in-progress`) with every blocker done. Read
   `.agents/skills/mattpocock/implement-spec/SKILL.md` for the branch and order rules, and follow them
   in this repo's terms: one branch for the run, `SPEC/tickets` is the queue.
3. **Per ticket, test-first.** `cat .agents/skills/mattpocock/tdd/SKILL.md` and follow it. Write the
   failing Rust test (route, server function or component) first, then the fix, then:
   - `cargo clippy --all-targets --all-features -- -D warnings`
   - `cargo fmt --check`
   - `cargo test -p web --no-default-features --features server` and `cargo test -p web --all-features`
   The Dioxus port keeps every `data-proto` value from DESIGN.md section 3 and every prototype `id`.
   Set the ticket `in-progress`, then `review` when its tests pass.
4. **Backend work carries its migration.** A PocketBase collection change is a migration in
   `pocketbase/pb_migrations/` in the same ticket as the code that uses it. Never wipe `pb_data`.
5. **Automated review, after the last backend ticket.** Rebuild the stack (`./scripts/dev-stack.sh --build`),
   then run `npm run check`. Read the screenshots in `e2e/screenshots/` and compare each view with
   its prototype.
6. **UI breakage.** If a view no longer matches its prototype, isolate each broken part by its
   `data-proto` id and list them. For each one:
   - decide whether the break is a UI change (a visual the prototype must express) or a regression
     (the Rust translation drifted);
   - a regression is fixed in Rust;
   - a UI change goes to `prototype` and `design-taste-frontend` first, is approved, then Rust follows.
   Backend work continues only after the UI is back in agreement with the prototype.
7. **Handover.** When every phase-2 ticket is `review` or `done` and `npm run check` passes, stop.
   Report the ticket ids, the test evidence (real exit codes), the screenshot paths and any open
   drift. Ask the developer to review in preview (`http://127.0.0.1:3001`). Mark tickets `done` only
   after the developer confirms.

## Rules

- Scope is the pending issues of this run. Nothing else gets implemented.
- No ticket without a failing test first; no status moves without evidence.
- A check that did not run is reported as not run, never as passed.
- Do not weaken a test or skip one to go green.
- Commit happens in `close-run`, not here, unless the developer asks for a per-phase commit.
