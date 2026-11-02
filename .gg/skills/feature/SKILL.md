---
name: feature
description: Take a new feature request from idea to an implementable ticket in this template. Load when the user asks for a new feature, page, backend endpoint or design change; runs the grill -> spec -> prototype -> review -> implement -> close order SPEC/WORKFLOW.md requires.
---

# feature

One entry point for "add a feature". It does not skip steps: it decides which smaller skills the
work needs and hands each artefact to the next.

## Steps

0. **Gate.** `./scripts/check-toolchain.sh` exits 0 and `./scripts/check-skills.sh` exits 0, then
   `./scripts/dev-stack.sh` brings the review stack up.
1. **Classify.** UI only, backend, or both. Backend means a PocketBase collection/migration plus a
   route; "both" still means prototype first.
2. **Grill.** As in `spec-feature`: ask about gaps one at a time, and name the modules and
   prototype ids the change touches. An unknown id means the prototype does not exist yet.
3. **Spec.** Write `SPEC/plans/NNNN-<slug>.md` (goal, decisions, risks, ticket list) and
   tracer-bullet tickets in `SPEC/tickets/` with blocked-by, scope and acceptance tests.
   `NNNN` is **the highest 4-digit id across `SPEC/{plans,tickets,archive}` and
   `SPEC/demo/{plans,tickets,archive}`, plus one** (`SPEC/NUMBERING.md`); never reuse or re-number,
   and run `./scripts/check-skills.sh` after adding files.
4. **Prototype.** Use the `prototype` skill: `SPEC/html/<view>.html` first with stable ids and its
   images in `SPEC/assets/`, then the DESIGN.md section 3 row; extend `e2e/checks.json` when a
   measured element is new. The prototype is the visual source; Rust translates it, never copies it.
5. **Review.** A human reviews in preview mode and comments land in PocketBase. Do not implement
   before that, and never a comment without an `element_id` mapping.
6. **Implement.** Follow `apply-comments` steps 6-9: failing test first, both Rust feature sets,
   `./scripts/dev-stack.sh --build`, `npm run check`, then **Prototype** in the preview bar
   (the raw `SPEC/html` file over the view, same assets) and compare it by eye with the app.
7. **Close.** Run `review-change`: gate, skills check, clippy `--all-features`, fmt, tests,
   `npm run check`; archive done tickets and add the `CONTEXT.md` changelog line.
8. **Next run.** When a feature ends a review run: bump `shared::REVIEW_RUNS`, set processed
   comments to `archived`, and use the new run key before the next review.

## Rules

- Every artefact has a home: plan, ticket, prototype, DESIGN.md row, changelog. Nothing lives only
  in a chat message.
- No implementation without a ticket; no ticket without an acceptance test; no UI change without a
  prototype.
- Backend work carries its PocketBase migration in the same ticket as the route.
