---
name: init-app
description: Start a new app from this template. Reads FEATURE.md (or asks for a description), grills the spec with grill-with-docs, gets the breakdown approved, creates run/NNNN-<slug>, writes SPEC/DESIGN.md and two phases of tickets - Phase: prototype (visual) and Phase: implement (backend, end-to-end) - then automatically runs prototype, implement and automated review to the validation runbook handoff. Use once, at the start of every project created from the template.
---

# init-app

Run once per project, before any prototype or code. After the developer approves the breakdown it
creates the run branch, `SPEC/DESIGN.md`, the phase 1 + 2 tickets and the SPEC skeleton, then
continues automatically through `prototype` and `implement` until the validation runbook handoff
(`SPEC/runbooks/NNNN-<slug>.md`). Plan approval is the only mid-run developer stop; there is no
handover between phases.

## Steps

0. **Toolchain gate.** `./scripts/check-toolchain.sh` exits 0 (exit 3: run `--setup` once, re-check;
   stop on podman or Node failures). Then `./scripts/dev-stack.sh` and `npm run check`. A stack that
   is not up means no browser verification later, so stop and report instead.

1. **Load the spec.** Look for `FEATURE.md` at the repo root.
   - **Present:** it must have four distinct paragraphs, each starting with its keyword:
     - `AESTHETICS:` fonts, initial colour scheme, or a description of the look.
     - `REFERENCES:` JPG, HTML or PSD references to match the *feel* (not the content), and web-site
       URLs with the design tokens to take from each.
     - `INTENT:` the target user, the actions expected on each page, and the features to provide.
     - `GUARDRAILS:` strict UI and implementation requirements, and what is never to be built.
     Any missing paragraph: ask for it, one question at a time, before continuing.
   - **Absent:** ask for a free description of the app (who it is for, what it does, the pages,
     the look). Build the same four paragraphs from the answers and show them back for correction.

2. **Grill the spec with `grill-with-docs`.** Read `.agents/skills/mattpocock/grill-with-docs/SKILL.md`
   and `.agents/skills/mattpocock/domain-modeling/SKILL.md` and run the interview yourself (the
   upstream `grilling` skill is not vendored). Ask one question at a time against the four
   paragraphs and `SPEC/DESIGN.md` (sections 2-3 are the defaults to reconcile). Write terms into
   `CONTEXT.md` as they are resolved, and offer an ADR only for hard-to-reverse trade-offs
   (`SPEC/adr/`).

3. **Propose the breakdown and iterate.** Present the plan in plain words: the views, the features,
   the phase-1 prototype tickets and the phase-2 implement tickets, and every open conflict. Ask the
   developer to approve or change it. Repeat until approved. Do not write files before approval.
   Tell the developer that approval starts the whole run automatically through prototype, implement,
   automated review and the runbook handoff.

4. **Create the run branch.** Compute the next free id and a short `<slug>`
   (`SPEC/NUMBERING.md`); the plan is `SPEC/plans/NNNN-init-<slug>.md` and the run branch is
   `run/NNNN-init-<slug>`. Fetch the default branch and create the branch from it, never from the
   current branch and never on the default branch:
   `git fetch origin`, then `git switch --no-track -c run/NNNN-init-<slug> origin/<default>`. Take
   `<default>` from `gh repo view --json defaultBranchRef --jq .defaultBranchRef.name`, or from
   `git symbolic-ref --short refs/remotes/origin/HEAD`; with no `origin`, branch from the local
   default branch. If the branch already exists or cannot be created, stop.

5. **Write the spec.** Create `SPEC/plans/NNNN-init-<slug>.md` with that same id and slug, holding
   the approved breakdown, decisions and drift from the template defaults. Update `SPEC/DESIGN.md`:
   sections 1-2 from the answers, section 3 as planned components with prototype ids and
   `data-proto` values, and each changed template rule recorded with its reason (WORKFLOW rule 7).
   Append an entry to `CONTEXT.md`'s changelog; do not rewrite earlier ones.

6. **Create the issue tickets with `to-tickets`.** Read `.agents/skills/mattpocock/to-tickets/SKILL.md`
   and produce tracer-bullet tickets in `SPEC/tickets/`, each with a `Phase:` line:
   - `Phase: prototype` for the visual implementation of every view (HTML in `SPEC/html/`, no
     backend). Each ticket names its views and the ids it introduces.
   - `Phase: implement` for the backend features (PocketBase collections/migrations, server
     functions, forms that persist) and the end-to-end test pass (`npm run check`, the Playwright
     flows). Each ticket is blocked by the prototype tickets it depends on.
   Every ticket has scope and acceptance tests. Add the list to the plan.
   The repository currently ships the Soultek example. Read `SPEC/templates/app-reset.md` and add
   its application reset to the tickets: identity and registry in `crates/shared/src/site.rs`, the
   app's routes/layout/pages, prototypes, assets, manifest/PWA copy and measured ids. The template
   modules (`preview/`, `manage/`, `serve.rs`, `content.rs`) are not edited to fit the new app.

7. **Create the SPEC skeleton.** `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`,
   `SPEC/archive/features/`, `SPEC/html/`, `SPEC/assets/`, `SPEC/runbooks/` exist (the history
   folders, `SPEC/archive/features/` and `SPEC/runbooks/` are kept with `.gitkeep`; create any other
   directory the plan needs). Set the measured ids in `e2e/checks.json` to match DESIGN.md section 3.

8. **Continue automatically.** Do not stop or hand over after the tickets are written. Read
   `.agents/skills/prototype/SKILL.md` and execute it now against every `Phase: prototype` ticket:
   it builds all prototypes, runs the automated visual review, then calls `implement`, which runs
   the full automated review and writes the validation runbook. The only stop before the handoff is
   a blocker recorded in a `Status: blocked` runbook; at the handoff stop and ask the developer to
   validate the runbook.

## Rules

- Never overwrite an existing `CONTEXT.md` changelog; append.
- No code and no HTML in this skill; after the spec and tickets exist the run continues through
  `prototype` automatically.
- Ask one question at a time; never batch the grill.
- If `FEATURE.md` is absent, the description path is a real path, not a fallback: the four
  paragraphs are still produced and approved.
- Every run starts on its own `run/NNNN-<slug>` branch from the default branch. No plan, ticket or
  edit on the default branch; if the branch cannot be created, the skill stops.
