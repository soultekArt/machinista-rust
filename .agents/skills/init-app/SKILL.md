---
name: init-app
description: Start a new app from this template. Reads FEATURE.md (or asks for a description), grills the spec with grill-with-docs, gets the breakdown approved, then writes SPEC/DESIGN.md and two phases of issues - 1-Prototype (visual) and 2-Implement (backend, end-to-end). Use once, at the start of every project created from the template.
---

# init-app

Run once per project, before any prototype or code. Its deliverable is an updated `SPEC/DESIGN.md`
plus the issue tickets for both phases, then a handover to the developer.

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

4. **Write the spec.** Create `SPEC/plans/NNNN-init-<slug>.md` with the next free id (`SPEC/NUMBERING.md`)
   holding the approved breakdown, decisions and drift from the template defaults.
   Update `SPEC/DESIGN.md`: sections 1-2 from the answers, section 3 as planned components with
   prototype ids and `data-proto` values, and each changed template rule recorded with its reason
   (WORKFLOW rule 7). Append an entry to `CONTEXT.md`'s changelog; do not rewrite earlier ones.

5. **Create the issue tickets with `to-tickets`.** Read `.agents/skills/mattpocock/to-tickets/SKILL.md`
   and produce tracer-bullet tickets in `SPEC/tickets/`, each tagged with its phase:
   - **Phase 1 - Prototype:** the visual implementation of every view (HTML in `SPEC/html/`, no
     backend). Each ticket names its views and the ids it introduces.
   - **Phase 2 - Implement:** the backend features (PocketBase collections/migrations, server
     functions, forms that persist) and the end-to-end test pass (`npm run check`, the Playwright
     flows). Each ticket is blocked by the phase-1 tickets it depends on.
   Every ticket has scope and acceptance tests. Add the list to the plan.
   The repository currently ships the Soultek example. Read `SPEC/templates/app-reset.md` and add
   its application reset to the tickets: identity and registry in `crates/shared/src/site.rs`, the
   app's routes/layout/pages, prototypes, assets, manifest/PWA copy and measured ids. The template
   modules (`preview/`, `manage/`, `serve.rs`, `content.rs`) are not edited to fit the new app.

6. **Create the SPEC skeleton.** `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`, `SPEC/html/`,
   `SPEC/assets/` exist (the history folders are kept with `.gitkeep`; create any other directory
   the plan needs). Set the measured ids in `e2e/checks.json` to match DESIGN.md section 3.

7. **Handover.** Stop. Tell the developer the plan id, the phase-1 ticket ids, and that the next
   step is `prototype` (`cat .agents/skills/prototype/SKILL.md`). Do not start prototyping in this
   skill: the developer reviews the spec first.

## Rules

- Never overwrite an existing `CONTEXT.md` changelog; append.
- No code and no HTML in this skill. Implementation starts after the prototype is reviewed.
- Ask one question at a time; never batch the grill.
- If `FEATURE.md` is absent, the description path is a real path, not a fallback: the four
  paragraphs are still produced and approved.
