---
name: prototype
description: Build the visual prototype of an app's views in SPEC/html from the phase-1 tickets and DESIGN.md, using design-taste-frontend, then run a visual review in the browser. The prototype has no backend. Use for phase 1 of init-app or add-feature, and before fixing review comments that change visuals.
---

# prototype

Phase 1 of the workflow. The prototype is the visual source (ADR 0003); the Dioxus views translate
it later (ADR 0004). It has no backend features: forms are static, data is realistic sample data.

## Steps

0. **Toolchain gate.** `./scripts/check-toolchain.sh` exits 0 and `./scripts/dev-stack.sh` is up.
1. **Read the inputs.** `SPEC/DESIGN.md` (sections 2-4) and the phase-1 tickets for the views.
   `CONTEXT.md` for vocabulary. Set each ticket to `in-progress`.
2. **Load the design skill.** `cat .agents/skills/design-taste-frontend/SKILL.md` and follow it.
   Pass it `SPEC/DESIGN.md` (tokens, components, anti-patterns) and the ticket's views and ids as the
   brief. Its output is one standalone HTML file per view in `SPEC/html/<view>.html`, with
   Tailwind classes that use the `brut-*` tokens from DESIGN.md (or the project's replacements).
   Its CDN stack is the one thing to change: link the built Tailwind CSS
   (`tailwind.css` compiled by the Tailwind v4 CLI) instead of the browser CDN (DESIGN.md section 4).
3. **Rules the output must meet.**
   - Every commentable element has a stable kebab-case `id`, never reused; each one has a row in
     DESIGN.md section 3 with its `data-proto` value and Rust location.
   - Images live in `SPEC/assets/`, referenced as `/assets/...`; no hotlinks.
   - Loading, empty and error states are present for every interactive view.
   - Landmarks: one `h1`, `header`, `nav`, `main#main-content`, `footer`.
   - No backend: no htmx, no fetch to the server, no PocketBase.
4. **Update DESIGN.md section 3** with the new ids. Record any token change with its reason.
5. **Visual review.** Run `npm run prototype` (Prototype button, raw route, assets) and
   `npm run shots` (375/768/1280 screenshots). Run design-taste-frontend's checker on the built
   page (`scripts/consistency.mjs <url> --page <kind>`) and read its FAIL/WARN lines. Look at the
   screenshots yourself. Fix every FAIL before handing over; a WARN needs a stated reason.
6. **Handover.** Tell the developer to review in preview (`http://127.0.0.1:3001`, Prototype button,
   Inspect for comments). Set the tickets to `review`. The next step is their comments
   (`apply-comments`) or, when approved, the phase-2 `implement`.

## Rules

- Classes are the contract: the implementation copies them verbatim.
- Do not touch Rust in this skill.
- Do not add backend behaviour to make a prototype work; a backend need is a phase-2 ticket.
- A comment that changes a visual goes back through this skill before Rust changes (WORKFLOW rule 2).
