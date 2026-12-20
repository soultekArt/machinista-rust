# 0187 - Docs, DESIGN contract, changelog and full verification evidence

Status: done
Phase: implement
Blocked by: 0183, 0184, 0185, 0186
Blocks: none
Plan: `SPEC/plans/0182-review-harness-hardening.md`
Prototype: none
Comments: none

## Scope

Record the new review/build behavior in the project docs and capture real verification evidence.

- `README.md`, `AGENTS.md`, `SPEC/WORKFLOW.md`, `e2e/README.md`: document build-id freshness,
  required `checks.json`, UI contract/ids baseline, `--watch`, prod-feature clippy, and the correct
  review-stack behavior.
- `SPEC/DESIGN.md`: add missing component rows (`library.main`, `manage.pages`) without changing
  visual tokens.
- `CONTEXT.md`: one changelog entry for the hardening work; keep ADR 0017 untouched as history.
- Run the full verification list and record exit codes/evidence in this ticket.

## Acceptance tests

- Docs match the scripts/commands; no stale "gitignored checks.json" or "reuses anything on :3001"
  caveat remains.
- `SPEC/DESIGN.md` and `SPEC/ids.json` validate with `npm run contract`.
- All commands in plan 0182 verification run with recorded real results.

## Outcome

Docs updated: `README.md` (build/freshness/contract/checks config), `AGENTS.md` and
`SPEC/WORKFLOW.md` (gates, browser-check freshness, ids baseline), `e2e/README.md` (three scripts,
build-id rejection, committed checks.json, contract baseline), `CONTEXT.md` changelog entry, and
`SPEC/DESIGN.md` rows for `library.main` and `manage.pages`. Evidence on branch:
- `cargo fmt --check` — exit 0
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — exit 0
- `cargo clippy -p web --no-default-features --features server --all-targets -- -D warnings` — exit 0
- `cargo test -p web --all-features` — 65/65 pass
- `cargo test -p web --no-default-features --features server` — 43/43 pass
- `npm run css:check` — exit 0
- `npm run contract` — exit 0 (5 prototypes, 120 ids, 72 data-proto markers)
- `npm run lint` — exit 0 (JS syntax, shellcheck, shfmt)
- `./scripts/check-toolchain.sh` — exit 0 (`toolchain ready`)
- `./scripts/build-preview.sh` — exit 0; `target/preview-build.id` written
- `npm run shots` — 12/12 pass
- `npm run prototype` — 35/35 pass
- `npm run navigation` — 17/17 pass
- stale foreign preview simulation — failed with stale-build error, not reused
- missing `e2e/checks.json` simulation — failed immediately with missing-config error
- Not run in this pass: `./scripts/prod-smoke.sh` (container build; prod router test and clippy
  cover the prod route/feature split), `./scripts/dev-stack.sh --watch` live-loop exercise
  (shellcheck/shfmt and the shared `start_preview_server` path are verified).
