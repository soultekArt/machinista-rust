---
name: resume-run
description: Read the state of the current development run (plans, tickets, prototype status, open review comments, branch, last commit and pull request) and report what is done, what is blocked and which skill comes next. Use at the start of any session, or whenever the developer asks where the run stands or wants to continue it.
---

# resume-run

Read-only. It reports the state and names the next skill; it changes nothing.

## Steps

1. **Gate.** `./scripts/check-toolchain.sh` and `./scripts/dev-stack.sh --status`. If the stack is down,
   say so; the browser state cannot be read without it.
2. **Read the run.**
   - Plans: `SPEC/plans/` (the open plan ids and their status line).
   - Tickets: `SPEC/tickets/`, each `Status:` and `Phase:` line. Archived tickets are done.
   - Comments: the open and in-progress rows of `prototype_comments` for the current run
     (`GET /__preview/comments?view=<view>&scope=active` for the live view, or the PocketBase API with
     the admin token from `.pb_admin_token`, never printed).
   - Git: current branch, `git status --short`, the last commit subject (`git log -1 --oneline`), and
     the branch's pull request if it has one (`gh pr view --json url,state,isDraft`).
3. **Report in this order:**
   - Phase 1 (prototype): tickets and their state; views with an open comment.
   - Phase 2 (implement): tickets pending, in progress, in review; blocked tickets and what blocks them.
   - Comments waiting: count, and the view and element of each.
   - Uncommitted changes: the paths, grouped by ticket if you can tell.
   - Pull request: URL and state, when the run branch has one.
4. **Name the next step, one only:**
   - no plan yet, or FEATURE.md not reviewed: `init-app` or `add-feature`;
   - prototype tickets open: `prototype`;
   - comments open: `apply-comments`;
   - phase-2 tickets pending and the prototype approved: `implement`;
   - every ticket done and clean tree, no PR: `close-run`;
   - PR open: review and merge it, then `add-feature` once merged.
   Give the path to read: `cat .agents/skills/<name>/SKILL.md`.

## Rules

- Read-only. Do not write, move or delete anything, and do not change a comment's status.
- Report what the files say; if a ticket's status and its comment's status disagree, say so
  (WORKFLOW "Statuses": they stay in sync).
- No guessing: an absent piece of state is reported as absent.
