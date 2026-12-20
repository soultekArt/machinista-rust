# Plan 0182 - Review harness and preview build hardening

Status: done (2026-12-20); tickets 0183-0187 archived; host-native incremental preview and cached container builds, stale-preview guard, committed checks/UI contract and prod-feature gate are in place
Date: 2026-12-20
Branch: `run/0182-review-harness-hardening`
Source: developer request 2026-12-20 to fix the important review/preview caveats and keep the
host-native preview and cached container-build optimizations already applied.
Previous run: plan 0169, merged as `3ad6e5d` (PR #5).
ADRs: 0017 (host-native preview, per-project Podman identity and cached container builds).

## Goal

Make the review/preview tooling trustworthy and cheap to run without changing the shipped native
product or the Dioxus review surfaces:

- the default review stack runs the preview app on the host incrementally while keeping Podman
  container builds cached for parity/prod;
- a browser check never silently tests a stale, prod or unknown server on `:3001`;
- prototype ids and `data-proto` markers have a static, committed contract against DESIGN.md, the
  Dioxus RSX and a baseline instead of drifting silently;
- `e2e/checks.json` is committed and required, with no weak default fallback;
- prod-only `cfg(not(feature = "preview"))` code is linted and CI/gate cover the new contract;
- comments whose element id disappeared are visible as orphaned in Inspect;
- docs and the changelog describe the actual commands, gates and caveats.

## Decisions

1. **Host-native preview stays the default; container builds stay cached.** ADR 0017: host debug
   preview via `scripts/build-preview.sh`, per-project `COMPOSE_PROJECT_NAME` names, persistent
   Podman cache mounts for npm/Cargo registry/git/target in the `Containerfile`, and a one-time
   migration of the legacy `web-app-rust_pb_data` volume. Container preview/prod remain available
   with `--container`, `--build` and `--prod`. `--watch` loops edits to `crates/web`/`crates/shared`
   into a host preview rebuild without touching PocketBase.
2. **Build identity is served, not inferred.** `crates/web/build.rs` hashes the compiled web/shared
   sources into `WEB_BUILD_ID`; `/__health` returns `preview`, `build` and `pid`; the preview build
   writes `target/preview-build.id`. `ensureServer()` accepts only a matching preview build,
   restarts an owned stale host process (`target/preview-web.pid`), and rejects prod or foreign
   servers instead of reusing them.
3. **Checks configuration is versioned and mandatory.** `e2e/checks.json` is un-ignored and
   committed; missing or malformed configuration fails before a browser starts.
4. **Ids are a checked contract.** `scripts/check-ui-contract.mjs` (`npm run contract`) validates
   prototype ids/data-proto markers against `SPEC/DESIGN.md` §3, the home/manage Dioxus RSX and the
   committed `SPEC/ids.json` baseline. A rename/removal is a deliberate baseline + DESIGN change.
   The home SSR test pins the `home.*` marker sequence.
5. **Orphaned comments are visible.** Inspect marks comments whose `element_id` is absent from the
   current frame, with warning styling, instead of pretending the comment still matches a component.
6. **Prod feature set is independently linted.** The commit gate and CI harness run clippy with
   `-p web --no-default-features --features server` in addition to `--all-features`, and run the UI
   contract. `scripts/check-skills.sh` uses `sha256sum` when `shasum` is unavailable.
7. **No product or prototype visual redesign.** The controller displays, native crates, review
   pages and prototype HTML visuals keep their contracts; only review-shell chrome for orphan
   comments and the dev/check plumbing change.

## Tickets

| Id | Title | Phase | Blocked by |
| --- | --- | --- | --- |
| 0183 | Host-native dev preview, per-project Podman identity, cached container builds and watch mode | implement | none |
| 0184 | Build fingerprint, `/__health` identity and stale-preview rejection | implement | none |
| 0185 | Required checks config, UI id contract, SSR marker test and orphan-comment flag | implement | none |
| 0186 | Gate/CI hardening for prod-feature clippy, UI contract and portable skills hash | implement | 0185 |
| 0187 | Docs, DESIGN contract, changelog and full verification evidence | implement | 0183, 0184, 0185, 0186 |

## Risks

| Risk | Mitigation |
| --- | --- |
| Browser checks silently pass against an old `:3001` process | Build-id comparison against `/__health`; auto-restart only the owned host preview; fail loudly on prod/foreign servers. |
| Host preview edits require hidden rebuilds | `build-preview.sh` is shared; `dev-stack.sh --watch` polls the compiled source trees and restarts the host preview; `SPEC/html`/`SPEC/assets` remain live host mounts. |
| Container speed optimization regresses | ADR 0017 cache mounts stay untouched; container preview/prod still build the same release artifacts. |
| Id rename orphans PocketBase comments | `SPEC/ids.json` baseline + DESIGN/RSX contract fail the gate; Inspect labels comments whose element id is missing. |
| Missing `checks.json` weakens the prototype leg | File is committed and required; no fallback constants. |
| Prod-only code not linted by `--all-features` | Add the prod-feature clippy leg to `commit-gate.sh` and CI. |
| `shasum` absent on Linux hosts | `check-skills.sh` falls back to `sha256sum`. |

## Verification (run by `implement` / `close-run`)

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo clippy -p web --no-default-features --features server --all-targets -- -D warnings
cargo test --workspace
cargo test -p web --no-default-features --features server
cargo test -p web --all-features
npm run css:check
npm run contract
npm run lint
./scripts/check-toolchain.sh
./scripts/dev-stack.sh --status
npm run check
npm run prototype
npm run navigation
./scripts/commit-gate.sh --full
```

Manual check: with a fresh preview build on `:3001`, a stale build id must be rejected/restarted
rather than reused; `npm run contract` must fail on an un-baselined id rename; Inspect must label a
comment on an absent id as orphaned.

## Outcome

Delivered and closed 2026-12-20 on branch `run/0182-review-harness-hardening` with tickets
0183-0187 archived. The review stack now defaults to host-native incremental preview with cached
Podman builds for container parity/prod (ADR 0017); `/__health` exposes a source fingerprint and
the browser checks reject/restart stale or wrong preview servers; `e2e/checks.json` is committed
and required; `npm run contract` guards prototype ids/data-proto against DESIGN.md, Dioxus RSX and
`SPEC/ids.json`; Inspect marks orphaned comments; prod-feature clippy and the UI contract run in
the commit gate and CI; and `check-skills.sh` works without `shasum`. Full gate evidence:
`./scripts/commit-gate.sh --full` exit 0 (fmt, clippy both feature sets, workspace tests, web
43/43 prod + 65/65 preview, toolchain/skills, UI contract, shellcheck/shfmt, lint, install check,
`npm run check` 12/12 shots + 35/35 prototype, `npm run navigation` 17/17); `npm run css:check`
exit 0.
