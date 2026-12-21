---
name: resume-run
description: Resume the current development run. Reads the run state, reports what is done, blocked and next, then if work is pending automatically re-enters the pending phase (prototype, implement, automated review) and keeps looping until the validation runbook handoff or a blocker. At a runbook handoff it stops and waits for the developer's validation; a signed runbook triggers close-run. Use at the start of any session, or whenever the developer asks where the run stands or wants to continue it.
---

# resume-run

Session entry point. It reports the current state, then resumes the automated loop until the
runbook handoff or a blocker. It stops at the handoff and waits for developer validation; it never
fabricates sign-off.

## Steps

1. **Gate.** `./scripts/check-toolchain.sh`. Check the stack with `./scripts/dev-stack.sh --status`;
   if work is pending and the stack is down, start it with `./scripts/dev-stack.sh` (report a
   failure to start instead of guessing at browser state).
2. **Read the run.** Read the files directly:
   - Plans: `SPEC/plans/` (open plan ids and their status line).
   - Tickets: `SPEC/tickets/`, each `Status:` and `Phase:` line. Archived tickets are done.
   - Comments: the open and in-progress rows of `prototype_comments` for the current run
     (`GET /__preview/comments?view=<view>&scope=active` for the live view, or the PocketBase API
     with the admin token from `.pb_admin_token`, never printed).
   - Runbook: `SPEC/runbooks/NNNN-<slug>.md`, its `Status:` and sign-off section.
   - Git: current branch, `git status --short`, the last commit subject (`git log -1 --oneline`),
     and the branch's pull request if it has one (`gh pr view --json url,state,isDraft`).
3. **Report in this order:**
   - Phase 1 (prototype): tickets and their state; views with an open comment.
   - Phase 2 (implement): tickets pending, in progress, in review; blocked tickets and what blocks
     them.
   - Comments waiting: count, and the view and element of each.
   - Uncommitted changes: the paths, grouped by ticket if you can tell.
   - Runbook: path, status, sign-off state, blockers.
   - Pull request: URL and state, when the run branch has one.
4. **Resume the loop.** Choose one state and continue until the handoff or blocker:
   - no plan yet, or FEATURE.md/spec not reviewed: report `init-app` or `add-feature`; stop for the
     plan approval (a human gate).
   - pending `Phase: prototype` tickets (`todo`/`in-progress`): read
     `.agents/skills/prototype/SKILL.md` and execute it now; it runs the remaining prototype
     tickets, the automated visual review, then calls `implement`.
   - all prototype tickets `review`/`done` and pending `Phase: implement` tickets, or the runbook
     is missing/stale for the current work: read `.agents/skills/implement/SKILL.md` and execute it
     now; it runs the remaining implement tickets, the full automated review and writes/updates the
     runbook.
   - open review comments for the current run: read `.agents/skills/apply-comments/SKILL.md` and
     execute it; it turns them into tickets and continues the affected loop until the runbook is
     updated. Ask the reviewer one question at a time where the comment intent is unclear.
   - runbook `ready for validation`, unsigned, and no pending tickets or open comments: this is the
     **handoff**. Stop; report the runbook path and ask the developer to work through its manual
     checklist and validate the run. Do not restart work just because tickets are in `review`.
   - runbook `blocked`: stop; report the blocker and its exact evidence; wait for the developer.
   - runbook `validated`/signed and no PR: read `.agents/skills/close-run/SKILL.md` and execute it
     now; it archives, commits, pushes and opens the PR.
   - PR open: report its URL and state; wait for the merge, then `add-feature` for the next
     feature or `init-app` for a new project.
5. **Loop rule.** Between prototype, implement and automated review there is no developer handover:
   keep re-entering the pending phase until every ticket is `review`/`done`, the automated review
   passes and the runbook is current, or a `Status: blocked` runbook stops the loop after the
   3-cycle bound. Stop only at the runbook handoff, a blocker, or a signed runbook that proceeds to
   `close-run`.

## Rules

- Read-only for state reporting: do not move, archive or delete tickets or comments unless the
  invoked phase skill says so; never change a comment's status from this skill.
- Report what the files say; if a ticket's status and its comment's status disagree, say so
  (WORKFLOW "Statuses": they stay in sync).
- No guessing: an absent piece of state is reported as absent.
- Do not create sign-off or validation; only the developer's confirmation can validate a runbook.
