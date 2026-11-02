---
name: spec-feature
description: Turn a request (feature, backend change, design change) into a plan in SPEC/plans and tracer-bullet tickets in SPEC/tickets, then grill the user on gaps. Use before any implementation work.
---

# spec-feature

## Steps

1. Read `CONTEXT.md`, `SPEC/DESIGN.md` (a fresh project), the relevant prototypes in `SPEC/html/` (or `SPEC/demo/html/` while validating the template), and the touched Rust modules.
2. Name the modules and prototype ids the change touches. If an id does not exist, the change needs a `prototype` step first.
3. Write `SPEC/plans/NNNN-<slug>.md`: goal, decisions, architecture sketch, risks, ticket list, out of scope.
4. Write tickets `SPEC/tickets/NNNN-<slug>.md` with: status, blocked by, blocks, scope, acceptance tests.
   Numbering: `NNNN` = highest 4-digit id across `SPEC/{plans,tickets,archive}` and
   `SPEC/demo/{plans,tickets,archive}` + 1 (`SPEC/NUMBERING.md`). Never reuse an archived number;
   `./scripts/check-skills.sh` fails on duplicates.
5. Grill: ask about anything ambiguous in the plan before tickets are marked ready (one question at a time, with a recommended answer).

## Rules

- Backend changes include the prototype update ticket first.
- One ticket = one small, verifiable step. No ticket without an acceptance test.
- Never implement in this skill.
