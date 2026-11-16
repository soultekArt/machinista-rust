# Issue tracker

Work for this repo lives in version control, not a web tracker. This is the "local markdown" tracker,
with the paths this template already enforces.

## Conventions

- A plan is `SPEC/plans/NNNN-<slug>.md`; tickets are `SPEC/tickets/NNNN-<slug>.md`, one per file.
- `NNNN` is the highest 4-digit id across `SPEC/{plans,tickets,archive}` and
  `SPEC/demo/{plans,tickets,archive}`, plus one (`SPEC/NUMBERING.md`). Never reuse or renumber.
- A ticket starts with `Status:`, `Blocked by:`, `Blocks:`, `Plan:` lines, then Scope, Acceptance
  tests and Outcome. Ticket statuses are `SPEC/WORKFLOW.md` "Statuses"; there are no triage labels.
- A finished ticket moves to `SPEC/archive/NNNN-<slug>.md` with its Outcome filled in; nothing is
  deleted. Demo history stays under `SPEC/demo/` with `demo-` prefixed ids.
- `./scripts/check-skills.sh` fails on a missing 4-digit id, a duplicate, or a demo id without its
  prefix, so create ticket files through it.

## When a skill says "publish to the issue tracker"

Write the plan or ticket files above as the skill describes (its template body is fine inside the
`Status:`/`Blocked by:` preamble), number them per `SPEC/NUMBERING.md`, then run
`./scripts/check-skills.sh`. Do not create `.scratch/` or GitHub issues.

## When a skill says "fetch the relevant ticket"

Read the `SPEC/tickets/NNNN-*.md` (or `SPEC/archive/NNNN-*.md`) file the user names.

## Wayfinding operations (used by `/wayfinder`)

Same paths. The map is `SPEC/plans/NNNN-<effort>.md`; child decision tickets are
`SPEC/tickets/NNNN-<slug>.md` with `Type:` and `Status:` lines. `Blocked by:` lists ticket numbers;
a ticket is unblocked when every listed ticket is in `SPEC/archive/`.
