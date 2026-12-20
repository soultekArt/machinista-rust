# 0184 - Build fingerprint, `/__health` identity and stale-preview rejection

Status: done
Phase: implement
Blocked by: none
Blocks: 0187
Plan: `SPEC/plans/0182-review-harness-hardening.md`
Prototype: none (review plumbing)
Comments: none

## Scope

Ensure a browser check never silently tests an old or wrong server on the preview port.

- `crates/web/build.rs`: hash compiled web/shared sources into `WEB_BUILD_ID` with rerun tracking.
- `crates/web/src/serve.rs`: `--build-id`; `/__health` includes `status`, `preview`, `build`, `pid`.
- `scripts/build-preview.sh`: writes the built binary's id to `target/preview-build.id`.
- `e2e/lib.mjs`: `ensureServer()` requires `preview: true` and a matching build id; restarts an
  owned stale host preview (`target/preview-web.pid` matching `/__health.pid`); rejects prod or
  foreign/unknown servers with actionable errors; spawned servers are re-verified.
- `e2e/navigation.mjs`: builds the preview via `buildPreview()` like shots/prototype.
- `scripts/prod-smoke.sh`: checks the new health payload (`preview:false`, build id, pid).

## Acceptance tests

- A fresh preview build reports the same id as `target/preview-build.id`; a check run reuses it.
- A stale owned host preview is stopped and replaced; a stale foreign server or a prod server is
  rejected with a clear error instead of being reused.
- `npm run check` and `npm run prototype` pass after building; `npm run navigation` builds and
  passes; prod router tests and prod smoke health assertion match.

## Outcome

Implemented `crates/web/build.rs` (64-bit FNV fingerprint over `crates/web/src`, `crates/shared/src`,
manifests and CSS; emits `WEB_BUILD_ID` and `rerun-if-changed`), `serve::main --build-id`, and
`/__health` `{status, preview, build, pid}`. `scripts/build-preview.sh` writes
`target/preview-build.id`. `e2e/lib.mjs` `ensureServer()` verifies build/preview, restarts an owned
stale pid from `target/preview-web.pid`, rejects foreign/prod servers, and verifies spawned build
identity; `e2e/navigation.mjs` now builds preview. `scripts/prod-smoke.sh` validates health fields.
Evidence: simulated stale foreign preview rejected with the stale-build error; missing checks config
rejected; `npm run check` 12/12 + prototype 35/35, navigation 17/17; web tests 65/65 preview and
43/43 prod; clippy both feature sets pass.
