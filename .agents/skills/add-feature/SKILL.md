---
name: add-feature
description: Add a new feature, page or screen to a project that has been through init-app. Starts the run by creating its own `run/NNNN-<slug>` branch from the default branch, reads FEATURE.md if present or asks for a description, clarifies it with grill-with-docs, then creates the tickets directly with to-tickets (prototype tickets for UI, implement tickets for backend). Ends with the developer calling implement. Use for every feature after init-app.
---

# add-feature

Only for a project that has run `init-app` (the `SPEC/DESIGN.md` and `SPEC/plans/` exist). For a
new project, use `init-app`.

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
   Show the developer the list and wait for approval. A new page is registered in the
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
6. **Handover.** Tell the developer the ticket ids, the phase of each, and the next command:
   `prototype` for the UI tickets (`cat .agents/skills/prototype/SKILL.md`), then `implement` for the
   backend after the prototype is approved. Do not start either from this skill.

## Rules

- Every run starts on its own `run/NNNN-<slug>` branch from the default branch. No plan, ticket or
  edit on the default branch; if the branch cannot be created, the skill stops.
- Every artefact has a home: plan, ticket, prototype, DESIGN.md row, changelog. Nothing lives only
  in a chat message.
- No implementation here, no HTML here.
- A feature with no backend is still a plan and tickets; it does not skip the prototype.
