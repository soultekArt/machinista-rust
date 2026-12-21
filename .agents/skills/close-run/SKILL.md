---
name: close-run
description: Close a development run after the developer has validated its runbook. Requires a signed runbook (recording the developer's sign-off when they just confirmed it), marks tickets done, moves finished tickets to SPEC/archive, archives the current FEATURE.md and writes the next run's FEATURE.md with a concrete next-session prompt, adds the CONTEXT.md changelog entry, creates one commit describing the features implemented in the run, pushes the run branch and opens its pull request. Refuses with pending, blocked, unsigned or failing work. Called automatically when the developer confirms the runbook.
---

# close-run

Closes the run and commits it. It does not implement anything: pending, blocked, unsigned or
failing work stops it. The developer's runbook validation is the final gate; when they confirm it,
record their sign-off and run `close-run` in the same session.

## Steps

0. **Resume state and validation gate.** Read the run state directly (plan, tickets, review
   comments, git branch/status, `gh auth status` and `SPEC/runbooks/NNNN-<slug>.md`; do not call
   `resume-run` back). Stop and report if:
   - any ticket is `todo` or `in-progress`;
   - any comment of the run is `open` or `in_progress` (process it through `apply-comments` first);
   - the current branch is not `run/NNNN-<slug>` for this run, or is the default branch, or
     `gh auth status` fails. A fresh run branch may have no commits ahead of the default yet; that
     is valid because the close creates the run's single commit. A run that was never branched is
     not closed.
   - the runbook is missing, `Status: blocked`, or unsigned and the developer has not just
     confirmed its validation in this conversation. Never invent a sign-off.
1. **Record sign-off and complete tickets.** If the developer has just confirmed validation and
   the sign-off section is empty, fill it now: outcome (pass, with notes/deviations), validator,
   date, and set the runbook `Status: validated`. Mark every ticket of the run `Status: done` (they
   stay in `SPEC/tickets/` until step 4).
2. **Gate.** `./scripts/commit-gate.sh --full`. It runs fmt, clippy `-D warnings`, both test sets,
   the toolchain and skills check, `npm run lint`, install check, `npm run check` and
   `npm run navigation`. Any failure stops the close; paste the real exit status and the failing
   step. Never weaken a check to make it pass.
3. **Runbook and evidence review.** Confirm the signed runbook matches the final tree: automated
   evidence commands and real exit codes are recorded, every manual checklist item is checked or
   explained in the sign-off notes, and no change was made after the developer's validation. If
   there is drift, reopen a ticket and stop instead of closing an unreviewed change.
4. **Archive tickets and plan.** Move every finished ticket of the run from `SPEC/tickets/` to
   `SPEC/archive/`, keeping its number, with its outcome written in. Mark the plan's status `done`
   with its outcome. Keep the validated runbook in `SPEC/runbooks/`.
5. **Changelog.** Append one `CONTEXT.md` changelog entry for the run: the date, the features, the
   plan id and the runbook path. Never rewrite earlier entries.
6. **Archive FEATURE.md and write the next run's brief.** Identify the next run from the closing
   plan (remaining/deferred scope, follow-ups, open risks), the validated runbook's deviations and
   `FEATURE.md`'s next milestone.
   - Move the current root `FEATURE.md` to `SPEC/archive/features/FEATURE-NNNN-<slug>.md` (the
     closing plan's id and slug; create the folder when needed and skip with a note if no
     FEATURE.md exists).
   - Write a new root `FEATURE.md` with the next run's brief in the format `add-feature` expects:
     `INTENT:` (user, actions, page/feature) and `GUARDRAILS:` (what it must not do), plus
     `AESTHETICS:`/`REFERENCES:` when relevant. Follow it with a `## Next session prompt` section
     holding a concrete copy-paste prompt that invokes the next lifecycle skill (`add-feature`, or
     `init-app` if the next run is a new project) and names the next scope with the previous plan
     and validated runbook paths. If no concrete next run can be derived, write a prompt asking the
     developer to fill in the next brief before running `add-feature`.
7. **Comments.** The developer's runbook sign-off validates the run's linked comments: set them to
   `validated` through the preview route, then archive the run's comments by the "Retiring a run"
   procedure in `apply-comments` (rotate the run key, archive old-run comments, verify live). Stop
   if any unaddressed open comment remains.
8. **Commit.** Stage explicitly: `git status` first, then `git add` the changed source, SPEC
   (including `SPEC/runbooks/NNNN-<slug>.md`, `SPEC/archive/features/FEATURE-NNNN-<slug>.md` and
   the new root `FEATURE.md`), skill and doc paths. Never stage `.env`, `.pb_admin_token`,
   `.toolchain-status`, `.gg-checklist.json`, `e2e/screenshots/`, `target/` (all gitignored). Commit
   with a message:
   - subject: `<run or plan id>: <features in a few words>`;
   - body: one line per feature with its ticket ids, the runbook path, then the checks that passed
     (real exit codes).
9. **Push.** `git push -u origin <branch>`. A rejected push (non-fast-forward) stops the close:
   report the remote message; never force-push.
10. **Pull request.** Open one PR against the default branch
    (`gh repo view --json defaultBranchRef --jq .defaultBranchRef.name`), after writing the body to
    a temporary file outside the repo:
    `gh pr create --base <default> --head <branch> --title "<run or plan id>: <features in a few words>" --body-file <file>`.
    The body has four sections: `## Summary` (the plan's goal, the runbook path and the next run
    brief), `## Features` (one line per feature with its ticket ids), `## Checks` (each gate command
    and its real exit code), and `## Review` (the automated evidence, the signed runbook result,
    what the developer validated manually and any accepted deviations). If the branch already has
    a PR, the push has updated it: report its URL instead of opening a second. A closed or merged
    PR stops the close.
11. **Report.** Give the commit hash and the subject, the branch, the PR URL, the validated
    runbook path, the archived FEATURE path and the new `FEATURE.md`'s next-session prompt, then
    the next step: run that prompt with `add-feature` (or `init-app`).

## Rules

- Never commit with a failing gate, a pending ticket, a blocked/unsigned runbook or an unreviewed
  change. Never weaken or skip a check to make it pass.
- Sign-off comes only from the developer's explicit validation of the runbook; record it, never
  assume it.
- A run lives on `run/NNNN-<slug>` and ends in a pull request. Never commit, push or open the PR
  from the default branch.
- A missing or unauthenticated `gh` is a gate failure, not a skipped step: never report a PR that
  was not created.
- Plans and tickets are never deleted; they move to `SPEC/archive/`. The closing `FEATURE.md` moves
  to `SPEC/archive/features/`, and the new root `FEATURE.md` is part of the same commit.
- One commit per run; a partial run is not closed.
