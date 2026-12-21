---
name: add-feature
description: Add a new feature, page or screen to a project that has been through init-app. Starts the run by creating its own `run/NNNN-<slug>` branch from the default branch, reads FEATURE.md if present or asks for a description, clarifies it with grill-with-docs, then creates the tickets directly with to-tickets (prototype tickets for UI, implement tickets for backend). After plan approval it automatically runs prototype, implement and automated review to the validation runbook handoff. Use for every feature after init-app.
---

# add-feature

Only for a project that has run `init-app` (the `SPEC/DESIGN.md` and `SPEC/plans/` exist). For a
new project, use `init-app`. After plan approval the run continues automatically through
`prototype`, `implement` and automated review to the validation runbook handoff
(`SPEC/runbooks/NNNN-<slug>.md`); there is no developer handover between phases.

## Steps

0. **Gate.** `./scripts/check-toolchain.sh` exits 0. `./scripts/check-skills.sh` exits 0. The
   working tree is clean (`git status --porcelain` prints nothing) and `SPEC/tickets/` holds no
   ticket: a ticket left there means the previous run is still open, so stop and run `close-run`
   first.
1. **Load the requirement.** If `FEATURE.md` exists at the repo root, read it. The feature must be
   described in these paragraphs: `INTENT:` (who uses it, which actions, which page), and
   `GUARDRAILS:` (what it must not do). `AESTHETICS` and `REFERENCES` are optional here. Otherwise ask
   for a description, one question at a time, until those two are answerable.
2. **Clarify with `grill-with-docs`.** Read `.agents/skills/mattpocock/grill-with-docs/SKILL.md` and
   `.agents/skills/mattpocock/domain-modeling/SKILL.md` and run the interview against `CONTEXT.md`,
   `SPEC/DESIGN.md` and `SPEC/adr/`. Ask one question at a time. Name the views and ids the feature
   touches; an id that does not exist yet means a prototype ticket.
3. **Plan on a new run branch.** Compute the next free id (`SPEC/NUMBERING.md`) and a short
   `<slug>` from the feature. Fetch the default branch and create the run's branch from it, never
   from the current branch and never on the default branch:
   `git fetch origin`, then `git switch --no-track -c run/NNNN-<slug> origin/<default>`. Take
   `<default>` from `gh repo view --json defaultBranchRef --jq .defaultBranchRef.name`, or from
   `git symbolic-ref --short refs/remotes/origin/HEAD`; with no `origin`, branch from the local
   default branch. If the branch already exists or cannot be created, stop. Then write
   `SPEC/plans/NNNN-<slug>.md` with the next free id: goal, decisions, risks, and the ticket list.
   Show the developer the list and wait for approval. After approval, continue automatically; there
   is no further developer handover until the runbook. A new page is registered in the
   application-owned `crates/shared/src/site.rs` (page key, path, prototype, fields) plus its
   route/view/prototype; the preview shell, Inspect and `/manage` follow the registry and must not
   be edited for the page.
4. **Create the tickets directly with `to-tickets`.** Read `.agents/skills/mattpocock/to-tickets/SKILL.md`
   and write tracer-bullet tickets to `SPEC/tickets/`, each with a `Phase:` line:
   - `Phase: prototype` for any view or visual change (run through `prototype` next);
   - `Phase: implement` for backend work and the end-to-end checks for the feature.
   Each ticket has blocked-by, scope and acceptance tests. A UI ticket is never blocked by a backend
   ticket it does not need.
5. **Update the design contract.** New components get rows in `SPEC/DESIGN.md` section 3 (prototype
   id, `data-proto`, Rust location). New tokens or rule changes are recorded with their reason.
6. **Create the runbook folders.** Ensure `SPEC/runbooks/` and `SPEC/archive/features/` exist and
   are kept with `.gitkeep`.
7. **Continue automatically.** Do not stop or hand over after the tickets are written. Read
   `.agents/skills/prototype/SKILL.md` and execute it now against every `Phase: prototype` ticket:
   it builds all prototypes, runs the automated visual review, then calls `implement`, which runs
   the full automated review and writes the validation runbook. The only stop before the handoff is
   a blocker recorded in a `Status: blocked` runbook; at the handoff stop and ask the developer to
   validate the runbook.

## Rules

- Every run starts on its own `run/NNNN-<slug>` branch from the default branch. No plan, ticket or
  edit on the default branch; if the branch cannot be created, the skill stops.
- Every artefact has a home: plan, ticket, prototype, DESIGN.md row, changelog, runbook. Nothing
  lives only in a chat message.
- No implementation here, no HTML here; after the tickets exist the run continues through
  `prototype` automatically.
- A feature with no backend is still a plan and tickets; it does not skip the prototype.
