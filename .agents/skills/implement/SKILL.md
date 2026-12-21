---
name: implement
description: Implement all pending phase-2 issues of the current run (backend features and the end-to-end pass) on one branch, test-first, in the order the blocking edges allow. After all are done, run the full automated review (mechanical checks, design-taste checker, agent visual inspection and mattpocock/code-review), fix and loop, write the validation runbook SPEC/runbooks/NNNN-<slug>.md, and stop at the developer handoff. Invoked automatically by prototype, resume-run or apply-comments.
---

# implement

Inspired by `mattpocock/implement-spec`: it works the ready frontier of pending tickets, not one
ticket at a time. The scope is strictly the pending issues of the run. A ticket that is not in
`SPEC/tickets/` is not work. It finishes with the automated review and the validation runbook, then
stops for the developer's manual validation; it does not mark tickets `done`, commit or call
`close-run`.

## Steps

0. **Toolchain gate.** `./scripts/check-toolchain.sh` exits 0; `./scripts/dev-stack.sh` is up.
1. **Read the run state.** Read the plan, tickets (their `Phase:` and `Status:` lines), review
   comments, any existing runbook, the current branch and `git status` directly (do not call
   `resume-run` from here). Stop if any `Phase: prototype` ticket is still `todo` or `in-progress`:
   the prototype automated review must pass first. Prototype tickets in `review` or `done` count as
   approved; open comments do not stop the run.
2. **Pick the frontier.** The pending `Phase: implement` tickets (`todo`, `in-progress`) with every
   blocker `review` or `done`. Read `.agents/skills/mattpocock/implement-spec/SKILL.md` for the
   branch and order rules and follow them in this repo's terms: one branch for the run,
   `SPEC/tickets` is the queue. When no implement ticket is pending, continue to step 5 to refresh
   the automated review and runbook.
3. **Per ticket, test-first.** `cat .agents/skills/mattpocock/tdd/SKILL.md` and follow it. Write the
   failing Rust test (route, server function or component) first, then the fix, then:
   - `cargo clippy --all-targets --all-features -- -D warnings`
   - `cargo fmt --check`
   - `cargo test -p web --no-default-features --features server` and `cargo test -p web --all-features`
   The Dioxus port keeps every `data-proto` value from DESIGN.md section 3 and every prototype `id`.
   Set the ticket `in-progress`, then `review` when its tests pass.
4. **Backend work carries its migration.** A PocketBase collection change is a migration in
   `pocketbase/pb_migrations/` in the same ticket as the code that uses it. Never wipe `pb_data`.
5. **Automated review after the last backend ticket.** Rebuild the stack
   (`./scripts/dev-stack.sh --build`), then run and record:
   - **Mechanical and contract gates:** `./scripts/commit-gate.sh --full`, `npm run check`,
     `npm run prototype`, `npm run shots`, `npm run contract`, `npm run css:check`, and every
     application-declared suite in `package.json`, the plan or the tickets (for example
     `npm run prototype:web`, `npm run component:contract`, `npm run review:contract`, app browser
     suites). Record the exact command and its real exit code; a check that did not run is reported
     as not run, never as passed.
   - **Design check:** read `.agents/skills/design-taste-frontend/SKILL.md`; run its checker
     (`scripts/consistency.mjs <url> --page <kind>`) on every built page and read every FAIL/WARN.
     Fix every FAIL; a WARN needs a written reason recorded in `SPEC/DESIGN.md`.
   - **Visual review:** inspect the screenshots in `e2e/screenshots/` and compare each run view
     with its prototype at 375/768/1280 (and any application widths), including states, landmarks,
     no dead controls and no horizontal overflow. Use a fresh-context review subagent when the
     harness provides one; otherwise do the visual pass directly.
   - **Code review:** read `.agents/skills/mattpocock/code-review/SKILL.md` and run both the
     Standards and Spec axes on the branch diff against the default branch, including the run's
     uncommitted and untracked work. Fix every finding or record it as a blocker/deviation.
6. **Fix loop and UI breakage.** If a view no longer matches its prototype, isolate each broken part
   by its `data-proto` id and list them. For each one:
   - decide whether the break is a UI change (a visual the prototype must express) or a regression
     (the Rust translation drifted);
   - a regression is fixed in Rust;
   - a UI change goes to `prototype` and `design-taste-frontend` first, then Rust follows;
   - re-run the affected checks and the review gate.
   Backend work continues only after the UI is back in agreement with the prototype. Loop
   check -> fix -> re-check per issue, at most 3 cycles. If an issue is still failing after 3 cycles
   or needs a product decision, write the `Status: blocked` runbook with the exact evidence and
   stop; never weaken or skip a check to go green.
7. **Write the validation runbook.** Create or update `SPEC/runbooks/NNNN-<slug>.md` (same id and
   slug as the plan) following `SPEC/WORKFLOW.md` "Runbook and handoff":
   - `Status: ready for validation` (or `blocked`), the plan, branch and date;
   - summary and ticket ids; environment/start commands and local/LAN URLs where applicable;
   - the automated evidence table with exact commands, results and real exit codes;
   - the manual test checklist grouped by view/feature: numbered steps and expected outcomes,
     covering states, responsive widths, keyboard/a11y and error paths; every ticket acceptance
     criterion is mapped either to automated evidence or to a manual step;
   - known deviations, risks, accepted WARN reasons, screenshot paths and blockers;
   - an empty sign-off section for the developer (outcome, validator, date, notes).
   Update linked review comments to `implemented` once their ticket passes the automated review
   (prototype-only comments stay `prototype_ready`). Leave tickets in `review`; do not mark them
   `done`.
8. **Handover.** Stop. Report the runbook path, the ticket ids, the test evidence (real exit codes),
   the screenshot paths and any open drift or blockers. Tell the developer to work through the
   runbook's manual checklist and confirm validation: findings become tickets/comments and re-enter
   the loop, and the developer's confirmation triggers sign-off and `close-run`. Do not commit,
   push, open a PR or call `close-run` here.

## Rules

- Scope is the pending issues of this run. Nothing else gets implemented.
- No ticket without a failing test first; no status moves without evidence.
- A check that did not run is reported as not run, never as passed.
- Do not weaken a test or skip one to go green.
- The full automated review (mechanical + design/visual + code review) must pass before a
  `ready for validation` runbook; after 3 fix/re-check cycles on one issue, write a `blocked`
  runbook and stop.
- Tickets stay `review` until the developer's runbook sign-off; `done`, archive, commit, push and PR
  belong to `close-run`.
