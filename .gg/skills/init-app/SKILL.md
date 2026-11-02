---
name: init-app
description: Initialize a new app from this template. Runs an interactive questionnaire that reconciles the default DESIGN.md with the user's mockups and goal, then writes CONTEXT.md and the SPEC skeleton. Use at the start of every project created from the template.
---

# init-app

Run once per project, before any prototype or code.

## Steps

0. **Toolchain gate.** Run `./scripts/check-toolchain.sh`. Exit 3 means something is missing: run `./scripts/check-toolchain.sh --setup` once, then re-check. If it still fails (no podman, no Node), stop and report the exact line from `.toolchain-status`; do not start prototyping without the browser checks.
   Then start the stack before checking it: `./scripts/dev-stack.sh` (builds and starts PocketBase + the preview container; needs the podman check above to have passed). If it fails, stop and report its output: `npm run check` cannot be trusted against a stack that is not up.
   Then run `npm run check`. Both browser scripts build the preview binary themselves (`--features preview`) and fail rather than falling back to a prod build, so a missing prototype endpoint is an error, not a skip. Only `ALLOW_SKIP_PROTOTYPE=1` may drop the prototype leg, and it prints a note when it does.
1. **Collect inputs.** Ask for: product name, one-line purpose, audience, supplied design (jpeg, Canva export, PSD, or "none"), main views, backend needs, deploy target.
2. **Reconcile.** Read `SPEC/DESIGN.md` defaults and `SPEC/templates/design/questionnaire.md`. List every conflict between defaults, the supplied design and the goal in plain words. Resolve each with the user, one question at a time.
3. **Write `SPEC/DESIGN.md`.** Sections 1-2 filled from the answers; section 3 lists planned components with prototype ids and `data-proto` values. Keep untouched rules as they are.
4. **Write `CONTEXT.md`.** Purpose, stack, where things live, the loop, conventions, changelog with a first entry pointing at the plan.
5. **Create the project's SPEC home.** `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`, `SPEC/html/` start empty; the first plan takes the next free number from `SPEC/NUMBERING.md` (never `0001` if the demo already used it), and the first ticket follows. Write your first prototype to `SPEC/html/` and its images to `SPEC/assets/` (the app serves `/assets`), then set your ids in `e2e/checks.json`. Delete `SPEC/demo/` (design and history only) once you no longer need the worked example.

## Rules

- Never overwrite an existing `CONTEXT.md` changelog; append.
- No code in this skill. Implementation starts after the prototype is reviewed.
- Requirements the gate covers: cargo + clippy + rustfmt, podman + podman-compose, Node, Playwright + Chromium (screenshots, prototype comparison), shellcheck (advisory). Chromium is only installed by `--setup`, never silently, and is reported present only when its binary exists on disk.
- Measured ids for the browser checks live in `e2e/checks.json` (created in step 5); point them at the ids written into DESIGN.md section 3 in step 3 and run `npm run check` once afterwards.
- Finish with `prototype` for the first view.
