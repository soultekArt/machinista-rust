---
name: prototype
description: Create or update the HTML prototype in SPEC/html for a view or component, with stable ids that map to Rust components. Use before implementing UI or fixing review comments.
---

# prototype

## Steps

1. Read `SPEC/DESIGN.md` and the ticket. Identify the view file in `SPEC/html/`.
2. Write or edit the HTML standalone: HTMX and Tailwind from CDN, realistic sample data, semantic landmarks. Images go in `SPEC/assets/` and are referenced as `/assets/...` — the app serves that folder, so the prototype's assets are the live app's assets.
   This file is the visual source; `crates/server/src/views` translates it. Never copy it into Rust.
3. Give every commentable element a stable kebab-case `id`; never reuse or rename without updating DESIGN.md section 3.
4. Update DESIGN.md section 3 with new ids and their planned `data-proto` values and Rust locations.
5. Update the ticket status to `review` and record what changed.

## Rules

- Classes are the contract: implementation copies them verbatim.
- Include loading and error states.
- Do not touch Rust code in this skill.
