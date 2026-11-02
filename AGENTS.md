# Agent instructions

This template is driven by `SPEC/WORKFLOW.md`; the skills below are the enforcement.

## Check once per session

- `./scripts/check-toolchain.sh` exits 0 (tools present).
- `./scripts/check-skills.sh` exits 0 (skills present, mirrors identical, this index complete).
- `./scripts/dev-stack.sh` starts the review stack (preview app on :3001, PocketBase on :8090).

## Skills

The session runner only loads its built-in skills, so project skills are read, not invoked by
name. One rule for all of them:

```bash
cat .claude/skills/<name>/SKILL.md
```

`.gg/skills/` is a byte-identical mirror (some runners read that path); `./scripts/check-skills.sh`
keeps both in step and fails if this table and the folders disagree.

| Skill | Use when |
| --- | --- |
| `init-app` | Start of a project: questionnaire, DESIGN.md, CONTEXT.md, SPEC skeleton. |
| `spec-feature` | Turning a request into plan + tickets (steps 2-3 of `feature`). |
| `prototype` | Creating or updating HTML in `SPEC/html/` with stable ids. |
| `feature` | **Adding a feature**: grill, plan, tickets, prototype, review, implement, close. Start here. |
| `apply-comments` | Review comments are waiting in PocketBase; run the loop for them. |
| `review-change` | Before marking a ticket done or committing: checks, screenshots, drift. |

Start a feature with `cat .claude/skills/feature/SKILL.md`; it points at the rest.

## Numbers and where things live

- **Plan/ticket ids**: the next one is the highest 4-digit id + 1, counted across `SPEC/plans/`,
  `SPEC/tickets/`, `SPEC/archive/` and `SPEC/demo/{plans,tickets,archive}/`. Never hard-code it.
  Full rule: `SPEC/NUMBERING.md`; `./scripts/check-skills.sh` fails on duplicates.
- **Template home**: `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`,
  `SPEC/archive/`, `SPEC/html/` (empty until your first prototype), `SPEC/templates/`.
- **Demo home**: everything from the validation run is under `SPEC/demo/` (design, prototypes,
  assets, plans/tickets/archive with `demo-` prefixed ids, browser-check selectors). It is kept as a
  worked example; delete the folder once the template no longer needs it.
- **Open template items** are listed in `SPEC/issues.md`.
