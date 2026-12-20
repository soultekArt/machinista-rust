# 0186 - Gate/CI hardening for prod-feature clippy, UI contract and portable skills hash

Status: done
Phase: implement
Blocked by: 0185
Blocks: 0187
Plan: `SPEC/plans/0182-review-harness-hardening.md`
Prototype: none
Comments: none

## Scope

Run the new checks everywhere and make the toolchain gate pass on Linux hosts without `shasum`.

- `scripts/commit-gate.sh`: add `cargo clippy -p web --no-default-features --features server
  --all-targets -- -D warnings` and `node scripts/check-ui-contract.mjs`.
- `.github/workflows/ci.yml` harness job: run `npm run contract` and the prod-feature clippy leg.
- `scripts/check-skills.sh`: use `shasum -a 256` when present, else `sha256sum`, else report the
  missing hash tool; keep the pinned upstream README digest check.
- `package.json`: add `contract` script and include `scripts/check-ui-contract.mjs` in `lint:js`.

## Acceptance tests

- `./scripts/commit-gate.sh` runs both clippy feature sets and the UI contract; failures stop it.
- CI harness job includes the contract and prod clippy commands.
- `./scripts/check-skills.sh` exits 0 with only `sha256sum` installed; wrong upstream README body
  still fails.
- `npm run lint` syntax-checks the new script; `shellcheck`/`shfmt` pass.

## Outcome

Implemented. `scripts/commit-gate.sh` adds prod-feature clippy and UI contract; CI harness adds
`npm run contract` and prod-feature clippy; `package.json` adds `contract` and lints
`scripts/check-ui-contract.mjs`; `scripts/check-skills.sh` falls back from `shasum` to `sha256sum`.
Evidence: `./scripts/check-skills.sh` exit 0; `./scripts/check-toolchain.sh` exit 0; prod-feature
clippy exit 0; `npm run lint` exit 0.
