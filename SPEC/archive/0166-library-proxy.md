# 0166 - `/library` page and read-only `/api/*` same-origin proxy

Status: done
Phase: implement
Blocked by: 0164, 0165
Blocks: 0167
Plan: `SPEC/plans/0162-app-navigation-and-library-pages.md`
Prototype: `SPEC/html/library.html`
Comments: none

## Scope

Serve the native read-only library page and its API through the review app's origin.

- Preview-only axum routes in `crates/web` behind `MACHINISTA_SERVE_URL` (server-side only):
  `GET /library` fetches the native `/` document, injects the same rendered shared `app-header`
  (with Library current) above the library content, and returns it as HTML; if the upstream is
  unavailable, return a 503 page inside the shared bar with the start command and no secret URL
  detail.
- Proxy `GET`/`HEAD` `/api/*` to the upstream same-origin endpoints, preserving the query string
  and `Range` header and forwarding status (including 206/416), `Content-Type`, `Content-Length`,
  `Content-Range`, `Accept-Ranges`, `Content-Disposition` and `Cache-Control: no-store` JSON
  behavior. Do not proxy POST/PUT/PATCH/DELETE or unknown methods (405/404, no upstream call).
- Keep `crates/web` free of `machinista-*` dependencies (HTTP proxy only); no token/env value is
  exposed in responses. Prod builds have neither route.
- Tests with a mock upstream (or route seam) pin header injection/current state, query/Range
  forwarding and response headers, write refusal without upstream, upstream failure 503, and prod
  route absence.

## Acceptance tests

- `cargo test -p web --all-features` and `cargo test -p web --no-default-features --features server`
  pass; `cargo clippy --workspace --all-targets --all-features -- -D warnings` and fmt clean.
- With `./scripts/dev-stack.sh` and the fixture library running, `GET /library` on `:3001` shows
  the shared bar plus all nine library ids; `/api/list`, `/api/projects`, `/api/presets` and
  `/api/file` (range + preview) reach the fixture data through the proxy.
- Upstream down returns the 503 page with the shared bar; POST/PUT/PATCH/DELETE to `/api/*` never
  mutates and answers 405/404; no `machinista-*` path dependencies are added to harness crates.

## Outcome

Added `crates/web/src/preview/native.rs` (preview-only): `GET/HEAD /library` fetches the native
`machinista serve` root from `MACHINISTA_SERVE_URL`, injects the shared `header_html("library")`
plus a 72px spacer above the native `library-header`, and serves it with a CSP of
`frame-ancestors 'self'` so it renders inside the review shell's same-origin frame; upstream
failure returns a 503 page inside the shared bar with the exact start commands and no upstream
URL. `GET/HEAD /api/{*path}` proxies query string, `Range`/`If-Range`/`Accept`, and forwards
status (200/206/416/4xx), `Content-Type/Length/Range`, `Accept-Ranges`, `Content-Disposition` and
`Cache-Control`; other methods answer 405 without touching the upstream. `PreviewConfig` gained
`serve_url` (env, server-side only). Prod compiles none of these routes.

Evidence: mock-upstream route test pins header injection/current state, query+Range forwarding,
206 headers, write refusal with no upstream call, 503 page and probe route; `cargo test -p web`
both modes green (64/64, 42/42); clippy/fmt clean. Local browser run through the proxy
(`npm run navigation` 17/17): fixture Samples folder/files, audio preview and download via
`/api/file`, Range 206 with 4 bytes, Projects `current.json` and Presets Warm Pad/808 Kit with
`/api/projects/file` / `/api/presets/file` downloads. A browser-found CSP `frame-ancestors 'none'`
block inside the preview frame was fixed to `'self'`.
