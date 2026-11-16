---
name: review-change
description: Close out a change: verify test-first evidence, run the full check suite, compare the implementation against its prototype, and report drift. Use before committing or marking a ticket done.
---

# review-change

## Steps

1. Confirm a ticket exists and its acceptance tests are present.
2. Run `./scripts/check-toolchain.sh`, `./scripts/check-skills.sh`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo test`, and `npm run check` against the live stack. Report failures as-is.
3. Compare each touched component against its prototype id: `npm run check` gives the measured diff, then inspect `e2e/screenshots/` for what the numbers cannot see.
   For a change that touches the prod build, `Containerfile`, assets or anything behind `cfg(feature = "preview")`, also run `./scripts/prod-smoke.sh` (builds the prod image, asserts the review split, stops it).
4. List drift and either fix it or open tickets; never silently accept.
5. Move finished tickets to `SPEC/archive/`, update CONTEXT.md changelog.

## Rules

- Never claim a check that was not run.
- No weakened assertions or skipped tests to go green.

## Where things are

- Workflow rules: `SPEC/WORKFLOW.md`. Tickets: `SPEC/tickets`, archives: `SPEC/archive`.
- Browser checks and their env vars: `e2e/README.md`.
- Skills index: `AGENTS.md`; each skill is `cat .claude/skills/<name>/SKILL.md`.
