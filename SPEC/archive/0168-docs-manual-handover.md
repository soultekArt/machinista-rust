# 0168 - Docs, design contract, manual handover and full gate evidence

Status: done
Phase: implement
Blocked by: 0165, 0166, 0167
Blocks: none
Plan: `SPEC/plans/0162-app-navigation-and-library-pages.md`
Prototype: `SPEC/html/home.html`, `SPEC/html/manage.html`, `SPEC/html/probe.html`, `SPEC/html/library.html`
Comments: none

## Scope

Close the feature with accurate docs and recorded verification for manual review.

- `SPEC/DESIGN.md`: record the shared `app-nav` (`id="app-nav"`, `data-proto="layout.nav"`),
  active-state styling, the preview-only `/probe` and `/library` app routes, and the injected
  shared bar around the raw probe and native library content; note tokens/classes copied by
  Dioxus.
- `README.md`: document the four top-menu URLs (`/`, `/manage`, `/library`, `/probe`), the
  preview fixture library root, `LIBRARY_PORT`/`LIBRARY_ROOT`, native `machinista serve` startup,
  host-network note and `npm run navigation` in tests/troubleshooting.
- `docs/architecture.md`: record the same-origin review-app proxy (`MACHINISTA_SERVE_URL`,
  GET/HEAD only, Range/headers) and dev-stack host process, keeping ADR 0010's separation clear.
- Run and record the full verification list from plan 0162; rebuild/redeploy the preview stack
  with `./scripts/dev-stack.sh --build` and verify the running `http://127.0.0.1:3001` pages.
- Hand over manual test URLs and screenshots; no ticket is marked done until developer review.

## Acceptance tests

- Docs match the running routes/env/commands; grep/route tests confirm no stale probe prototype
  link remains in app actions and `SPEC/DESIGN.md` lists `app-nav`.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace`, both web test sets, `npm run css:check`, `npm run lint`,
  `npm run check`, `npm run navigation`, `./scripts/check-library.sh`,
  `./scripts/check-project-oracle.sh`, `./scripts/package.sh --check` and
  `./scripts/commit-gate.sh --full` all pass with real exit 0 on the final branch.
- Preview stack is rebuilt and all four pages return 200; manual testing URLs and any remaining
  drift/limitations are reported to the developer.

## Outcome

Docs updated: `SPEC/DESIGN.md` sections 1, 3, 4, 6, 8 and new section 10 record `#app-nav` /
`layout.nav`, active state, preview-only `/probe` and `/library`, the injected shared bar,
`frame-ancestors 'self'`, the host-networked preview stack and the HTTP-only proxy. `README.md`
lists the four URLs, the fixture library, `LIBRARY_PORT`/`LIBRARY_ROOT`/`MACHINISTA_SERVE_URL`,
`npm run navigation` and host-networking notes; `docs/architecture.md` records the review proxy
and host server; `e2e/README.md` lists `navigation`/library env; `scripts/commit-gate.sh --full`
runs `npm run navigation`; `header_html`/`dioxus-ssr` are preview-only.

Evidence on the final branch:
- `./scripts/commit-gate.sh --full` — exit 0 (`commit gate: ok`): fmt, clippy `-D warnings`,
  prod web 42/42, preview web 64/64, toolchain/skills, shellcheck/shfmt, `npm run lint`,
  `check-install.sh`, `npm run check` 12/12 + 35/35, `npm run navigation` 17/17; `cargo audit`
  skipped locally (not installed; CI runs it)
- `cargo test --workspace` — exit 0
- `./scripts/check-library.sh` — exit 0 (14/14)
- `npm run css:check` — exit 0
- `./scripts/check-project-oracle.sh` — exit 0 (full + rich valid)
- `./scripts/package.sh --check` — exit 0 (builders absent locally, reported)
- `./scripts/dev-stack.sh --build` — exit 0; preview image `e718950768a1`; `--status` shows
  PocketBase, preview app and host `machinista serve` on `127.0.0.1:8081` up
- Live on `http://127.0.0.1:3001`: `/`, `/manage`, `/library`, `/probe` all 200; `/api/list`
  returns the fixture Drums folder and `/api/file` Range returns 206/4 bytes
- Screenshots: `e2e/screenshots/navigation-{dashboard,manage,library,probe}-{375,768,1280}.png`
- Not run in this pass: `./scripts/prod-smoke.sh` (prod router test covers the new routes'
  absence; no prod service/image change beyond shared web code)

All phase-2 tickets were reviewed in the running app and closed with the run; the preview and
production stacks were rebuilt from source and verified on the host LAN address (`:3001` preview
and `:3000` prod). Remote LAN clients need UFW ports 3001 and 3000 allowed; PocketBase stays
optional on 8090.
