# Plan 0162 - Shared app navigation and functional Library/Probe pages

Status: done (2026-12-20); tickets 0163-0168 archived; shared app navigation on Dashboard/Manage/Library/Probe; preview and prod stack rebuilt and verified
Date: 2026-12-20
Branch: `run/0162-app-navigation-and-library-pages`
Source: developer request 2026-12-20: the added features are not in the top menu bar;
remap all added pages, add navigation and links, and make every page functional with the
implemented features for manual testing.
Previous run: plan 0148, Milestone 2, merged as `44acb5c` (PR #3).

## Goal

Give the review web app one shared top menu bar on every page in preview:
**Dashboard** (`/`), **Manage** (`/manage`), **Library** (`/library`) and **Probe** (`/probe`).
Every entry resolves to a working page so the Milestone 2 features can be exercised manually:
the content editor keeps its sign-in/setup/editor flow, Library shows the real read-only local
library through the native `machinista serve` server, and Probe shows the controller probe spec
inside the app chrome.

## Decisions

1. **Four shared top-menu entries.** `Dashboard` -> `/`, `Manage` -> `/manage`, `Library` ->
   `/library`, `Probe` -> `/probe`, owned by `shared::site` (one registry, no duplicated hrefs).
   The active entry carries `aria-current="page"`. Home in-page anchors (Roadmap, Checklist,
   Prototypes) stay as content/footer links; they move out of the top menu. The existing
   "Open the probe" actions point at `/probe`.
2. **The bar is app chrome on all four pages in preview.** Dioxus renders it on `/` and
   `/manage`; the review app's `/probe` and `/library` responses include the same server-rendered
   `Header` component (single markup source, same nav links and active state). The raw
   `/__preview/prototype/<view>` routes stay untouched. `/library` keeps the native
   `library-header` (title/status/tabs) below the app bar; `/probe` uses the shared bar in place
   of the prototype's own fixed header so its 72px layout stays exact.
3. **Library is a same-origin proxy to native `machinista serve`.** The review app serves
   `GET /library` by fetching the native page from `MACHINISTA_SERVE_URL` and serving it with the
   shared app bar; `GET`/`HEAD` `/api/*` are proxied to the same upstream (query string, Range,
   206/416 status and response headers preserved). No write methods are proxied. Upstream failure
   returns a helpful 503 page inside the shared bar with the exact start command. This keeps
   ADR 0010's boundary: `crates/web` talks HTTP to the native server and does not depend on
   `machinista-*`.
4. **Preview-only additions.** `/library`, `/probe` and the Library/Probe menu entries are
   compiled with the `preview` feature; the prod review surface keeps its existing `/` and
   `/manage` contract and prod smoke's route/chrome split. `MACHINISTA_SERVE_URL` defaults to
   `http://127.0.0.1:8081` and is server-side only.
5. **Preview stack runs the real native server with a fixture library.** `dev-stack.sh` builds and
   runs host `machinista serve --bind 127.0.0.1 --port ${LIBRARY_PORT:-8081} --root
   ${LIBRARY_ROOT:-fixtures/library}` and restarts it idempotently with a PID/log under `target/`.
   The preview app container uses host networking so it reaches that loopback server and
   PocketBase via `127.0.0.1`; it listens on `${PREVIEW_PORT:-3001}`. A small committed
   `fixtures/library/` tree (one sample WAV/MP3, `projects/current.json`, Sound and Group presets)
   makes `/library` populated by default; `LIBRARY_ROOT=/path` points at a real library instead.
6. **Probe route.** `/probe` serves `SPEC/html/probe.html` through the review app with the shared
   bar; `/__preview/prototype/probe` remains the raw spec used by the Prototype toggle. All home
   and footer "Open the probe" links target `/probe`.
7. **Verification.** Extend browser checks with `npm run navigation` (wired into the full gate)
   covering all four entries, round-trip navigation, active state, Manage, Probe and real Library
   fixture data (samples folder/file, preview audio, project and preset tabs). Route tests pin
   the header injection, proxy forwarding, write refusal, upstream failure page and prod route
   absence. Existing `npm run check`, `check-library.sh` and prod smoke stay green.

## Tickets

| Id | Title | Phase | Blocked by |
| --- | --- | --- | --- |
| 0163 | Shared top-menu prototype on the dashboard and manage pages | prototype | none |
| 0164 | Shared app nav in Dioxus, `/probe` route and updated probe links | implement | 0163 |
| 0165 | `fixtures/library`, host native `machinista serve` and preview-stack wiring | implement | none |
| 0166 | `/library` page and read-only `/api/*` same-origin proxy | implement | 0164, 0165 |
| 0167 | Browser check `npm run navigation` and updated e2e expectations | implement | 0164, 0166 |
| 0168 | Docs, design contract, manual handover and full gate evidence | implement | 0165, 0166, 0167 |

## Risks

| Risk | Mitigation |
| --- | --- |
| Header markup drifts between Dioxus and proxied pages | Render the one `Header` component for injected pages and compare labels/hrefs/active state in tests and the browser check. |
| Proxy becomes a write path or leaks upstream details | Proxy only `GET`/`HEAD` under `/api/*`, keep `MACHINISTA_SERVE_URL` server-side, return the native 404/405/4xx without rewriting; tests pin POST/PUT/PATCH/DELETE refusal and safe errors. |
| Host-process lifecycle leaves a stale/conflicting native server | PID file under `target/`, port/health pre-check, stop-and-restart on every `dev-stack.sh`, report it in `--status`; errors name the conflicting PID/port. |
| Host networking differs on macOS/rootless Podman | Document Linux/rootless dev-stack requirement and a manual `machinista serve` + `MACHINISTA_SERVE_URL` fallback; prod compose stays bridge-networked. |
| Fixture library hides real-data issues | `LIBRARY_ROOT` override and `check-library.sh` temp roots keep the native server tests independent; browser check proves live API + Range preview. |
| e2e expectations encode the old three-anchor nav | Update the single-page nav assertion and expected counts together with the new `navigation` script; commit gate runs the updated suite. |
| Prod surface gains preview routes | Compile routes/menu extras behind `preview`, add a prod router test, and keep `prod-smoke.sh` green. |

## Verification (run by `implement` and `close-run`)

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test -p web --no-default-features --features server
cargo test -p web --all-features
npm run css:check
npm run lint
npm run check
npm run navigation
./scripts/check-library.sh
./scripts/check-project-oracle.sh
./scripts/package.sh --check
./scripts/commit-gate.sh --full
```

Manual check: `./scripts/dev-stack.sh --build`, then on `http://127.0.0.1:3001` use the top menu
to visit Dashboard, Manage, Library (fixture samples/projects/presets and audio preview) and Probe,
and verify each page links back to the others.

## Outcome

Delivered and closed 2026-12-20 with tickets 0163-0168 archived. The preview app now has one shared
top menu (`#app-nav`, `layout.nav`) on Dashboard `/`, Manage `/manage`, Library `/library` and
Probe `/probe`; Library proxies the loopback native `machinista serve` page and GET/HEAD `/api/*`
through `MACHINISTA_SERVE_URL` with the shared bar injected, and Probe serves
`SPEC/html/probe.html` with the shared bar replacing its own header. The preview stack starts the
host native server with the committed `fixtures/library/` tree on `LIBRARY_PORT` (default 8081)
and uses host networking; prod keeps only `/` and `/manage`. Full local verification recorded in
ticket 0168 (`commit-gate.sh --full` exit 0, `npm run navigation` 17/17, `npm run check` 12/12 +
35/35, workspace tests, library check 14/14, oracle, packaging check), preview/prod images rebuilt
from source, and both 3001/3000 verified via the host LAN address. Remote LAN clients additionally
need UFW ports 3001 and 3000 allowed; `prod-smoke.sh` was not run in this pass.
