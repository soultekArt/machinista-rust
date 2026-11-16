---
name: close-run
description: Close a development run. If no issue is pending, run the commit gate and the review, move finished tickets to SPEC/archive, add the CONTEXT.md changelog entry and create one commit describing the features implemented in the run. Refuses to close with pending or failing work. Use when the developer says the run is finished or asks to commit it.
---

# close-run

Closes the run and commits it. It does not implement anything: if work is pending, it stops.

## Steps

0. **Resume state.** `cat .agents/skills/resume-run/SKILL.md` and read the state. Stop if any ticket
   is `todo`, `in-progress` or `review` without the developer's confirmation, or if any comment
   is `open`, `in_progress` or `prototype_ready`. Report the list and stop.
1. **Gate.** `./scripts/commit-gate.sh --full`. It runs fmt, clippy `-D warnings`, both test sets,
   the toolchain and skills check, `npm run lint` and `npm run check`. Any failure stops the close;
   paste the real exit status and the failing step.
2. **Review.** Walk the run's views in preview (`http://127.0.0.1:3001`) against the prototype:
   compare each touched component with its `data-proto` id and look at the screenshots in
   `e2e/screenshots/`. List drift: fix it, or open a ticket and stop.
3. **Archive.** Move every finished ticket of the run from `SPEC/tickets/` to `SPEC/archive/`, keeping
   its number, with its outcome written in. Mark the plan's status `done` with its outcome.
4. **Changelog.** Append one `CONTEXT.md` changelog entry for the run: the date, the features, the
   plan id. Never rewrite earlier entries.
5. **Comments.** Comments of the run that are validated are archived per `apply-comments` step 8.
   Comments that are not validated stop the close (step 0).
6. **Commit.** Stage explicitly: `git status` first, then `git add` the changed source, SPEC, skill and
   doc paths. Never stage `.env`, `.pb_admin_token`, `.toolchain-status`, `.gg-checklist.json`,
   `e2e/screenshots/`, `target/` (all gitignored). Commit with a message:
   - subject: `<run or plan id>: <features in a few words>`;
   - body: one line per feature with its ticket ids, then the checks that passed (real exit codes).
7. **Report.** Give the commit hash and the subject, and the next step: `add-feature` for the next
   feature, or `init-app` for a new project.

## Rules

- Never commit with a failing gate or a pending ticket. Never weaken a check to make it pass.
- Plans and tickets are never deleted; they move to `SPEC/archive/`.
- One commit per run; a partial run is not closed.
