---
name: prototype
description: Build the visual prototype of an app's views in SPEC/html from all phase-1 tickets and DESIGN.md, using design-taste-frontend, run the automated visual review, then automatically invoke implement. The prototype has no backend. Use for every prototype ticket of init-app or add-feature, and before fixing review comments that change visuals.
---

# prototype

Phase 1 of the workflow. It builds every prototype ticket of the run, reviews the result
automatically, and then continues into `implement` without a developer handover. The prototype is
the visual source (ADR 0003); the Dioxus views translate it later (ADR 0004). It has no backend
features: forms are static, data is realistic sample data.

## Steps

0. **Toolchain gate.** `./scripts/check-toolchain.sh` exits 0 and `./scripts/dev-stack.sh` is up.
1. **Read the inputs and the frontier.** `SPEC/DESIGN.md` (sections 2-4), the plan, `CONTEXT.md`,
   and every `Phase: prototype` ticket of the current run in `SPEC/tickets/`. Process the ready
   frontier in dependency order until every prototype ticket is `review` or `done`; set each ticket
   `in-progress` when you start it. When re-entered from `resume-run` or `apply-comments`, work only
   the pending prototype tickets and then continue into the loop again.
2. **Load the design skill.** `cat .agents/skills/design-taste-frontend/SKILL.md` and follow it.
   Pass it `SPEC/DESIGN.md` (tokens, components, anti-patterns) and each ticket's views and ids as
   the brief. Its output is one standalone HTML file per view in `SPEC/html/<view>.html`, with
   Tailwind classes that use the `brut-*` tokens from DESIGN.md (or the project's replacements).
   Its CDN stack is the one thing to change: link the built Tailwind CSS
   (`tailwind.css` compiled by the Tailwind v4 CLI) instead of the browser CDN (DESIGN.md section 4).
3. **Rules the output must meet.**
   - Every commentable element has a stable kebab-case `id`, never reused; each one has a row in
     DESIGN.md section 3 with its `data-proto` value and Rust location.
   - Images live in `SPEC/assets/`, referenced as `/static/...`; no hotlinks.
   - Loading, empty and error states are present for every interactive view.
   - Landmarks: one `h1`, `header`, `nav`, `main#main-content`, `footer`.
   - No backend: no htmx, no fetch to the server, no PocketBase.
4. **Update DESIGN.md section 3** with the new ids. Record any token change with its reason.
5. **Automated prototype review.** When all ready prototype tickets are built:
   - Run the browser and contract checks: `npm run prototype`, `npm run shots`, `npm run contract`,
     plus every application-declared prototype/component/review suite (for example
     `npm run prototype:web`, `npm run component:contract`, `npm run review:contract` when present).
   - Run `design-taste-frontend`'s checker on every built page
     (`scripts/consistency.mjs <url> --page <kind>`) and read its FAIL/WARN lines. Fix every FAIL;
     a WARN needs a written reason recorded in the appropriate `SPEC/DESIGN.md` section.
   - Visually inspect the screenshots in `e2e/screenshots/` at 375/768/1280 (and any application
     widths) and compare each view with its prototype and states: landmarks, ids, no dead controls,
     no horizontal overflow. Use a fresh-context review subagent when the harness provides one;
     otherwise do the visual pass directly.
   - Fix every mismatch; UI changes stay in this skill and `design-taste-frontend` first. Loop
     check -> fix -> re-check for each issue, at most 3 cycles. If an issue is still failing or
     needs a product decision, write the `Status: blocked` runbook per `SPEC/WORKFLOW.md` "Runbook
     and handoff" with the exact evidence and stop; do not start `implement`.
   - Set each prototype ticket to `review` and update any linked review comments to
     `prototype_ready` once its view passes review.
6. **Continue into implement.** When every `Phase: prototype` ticket is `review` or `done`, read
   `.agents/skills/implement/SKILL.md` and execute it now. Do not stop for a developer handover:
   prototype approval is the automated review above, and the developer sees the run at its runbook
   handoff.

## Rules

- Classes are the contract: the implementation copies them verbatim.
- Do not touch Rust in this skill.
- Do not add backend behaviour to make a prototype work; a backend need is a phase-2 ticket.
- A comment or runbook finding that changes a visual goes back through this skill before Rust
  changes (WORKFLOW rule 2).
- Tickets stay `review` until the developer's runbook sign-off; do not mark them `done` here.
