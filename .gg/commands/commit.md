---
description: Commit a change: run the project's checks, review the drift, then commit.
---

# /commit

Two halves: `./scripts/commit-gate.sh` is the mechanical half (the gates), the `close-run`
skill is the review half (screenshots and prototype drift). A commit needs both.

## Steps

1. Run `./scripts/commit-gate.sh --full`. It runs `cargo fmt --check`, clippy with
   `-D warnings`, `cargo test -p web --no-default-features --features server` and `cargo test -p web --all-features`,
   `./scripts/check-toolchain.sh` (which runs `./scripts/check-skills.sh`), `npm run lint`, then
   `npm run check`. Any failure stops it; fix the cause, never weaken the check.
2. `npm run check` reuses whatever answers on :3001, and the preview container is stale after
   Rust or `inspect.js` changes. If it changed, rebuild first (`./scripts/dev-stack.sh --build`)
   and run the gate again, so the browser checks test the code being committed.
3. Walk `cat .agents/skills/close-run/SKILL.md`: confirm the ticket and its acceptance tests,
   compare each touched component against its prototype id, look at `e2e/screenshots/` for what
   the numbers cannot see, and list drift (fix it or open a ticket).
4. Run `./scripts/check-skills.sh` on its own and read the verdict: skills present, `.claude` and
   `.gg` mirrors byte-identical, `AGENTS.md` index complete, plan/ticket ids unique.
5. Move finished tickets to `SPEC/archive/` with their outcome, and add the `CONTEXT.md`
   changelog entry for this commit.
6. Commit with a message that says what changed and why. Do not stage `.env`, `.pb_admin_token`,
   `.toolchain-status`, `.gg-checklist.json`, `e2e/screenshots/` or `target/` (gitignored);
   stage new source files explicitly (`git status` first).

## Rules

- Never claim a check that was not run; paste the real exit status.
- No weakened assertions or skipped tests to go green.
- The gate script alone is not a review: without step 3 the commit is unverified against its
  prototype.
