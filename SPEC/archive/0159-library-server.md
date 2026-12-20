# 0159 - Read-only library server and `machinista serve`

Status: done
Phase: implement
Blocked by: 0149, 0150, 0151
Blocks: 0161
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: `SPEC/html/library.html`
Comments: none

## Scope

Create `crates/machinista-web` and the opt-in `machinista serve` command for the read-only library.

- New workspace crate `machinista-web` owning an `axum` server and the translated page. It depends
  on `machinista-core` only (never `web`/`shared`); extend the boundary test. It embeds the shared
  stylesheet/motion/JS/icon assets from `SPEC/assets` and serves the translated page; it never
  copies `SPEC/html/library.html` as a second source.
- `machinista serve [--bind 127.0.0.1] [--port 8080] [--root DIR]`: loopback bind by default;
  refusing any non-loopback bind in Milestone 2 with a clear message (LAN auth is Milestone 4).
  Report the bound URL and stop cleanly on Ctrl-C. `run` still opens no listener.
- Read-only API over the library root: `GET /api/sources` (SD CARD root), `GET /api/list` (safe
  folder listing: folders first, `.wav`/`.mp3`, sizes/mtime, dotfiles/symlinks skipped, cap
  10,000 entries), `GET /api/file` (stream audio with Range 206/416 and correct content type),
  `GET /api/projects` + project JSON download (validated metadata, no arbitrary paths),
  `GET /api/presets` + preset JSON download. No upload, edit, move, delete, LV2, synth or stems
  routes; mutating HTTP methods return 404/405 and do nothing.
- Security: descriptor-relative traversal with `O_NOFOLLOW` following the original
  `app/web_server.py`/`web_files.py` rules; reject `..`, absolute/backslash/NUL/control paths and
  symlink escapes; no personal paths or tokens in logs; `Cache-Control: no-store` on JSON.
- Page: every DESIGN.md section 3 `library-*` id, populated/empty/loading/error states, tabs
  Samples/Projects/Presets, keyboard/focus and responsive layout matching the prototype; its JS
  uses same-origin `/api/*` only and works with the server's empty and populated roots.

## Acceptance tests

- HTTP integration tests against a temp library root: list, audio preview/Range 206/416, project
  list + JSON download, preset list/download; traversal, absolute path, symlink escape and invalid
  id/name requests fail with 4xx and no file leakage; POST/PUT/PATCH/DELETE return 404/405 and
  mutate nothing.
- `machinista serve --bind 0.0.0.0` exits 1 with the loopback-only message; default binds
  127.0.0.1 and answers the page; Ctrl-C exits 0.
- The served page contains every DESIGN.md section 3 `library` id once and loads its embedded
  assets; a browser check against the live server and the raw prototype records screenshots at
  375/768/1280 with no horizontal scroll and matching tokens/layout.
- `cargo test -p machinista-web -p machinista-app -p machinista-testkit`, clippy and fmt clean.

## Outcome

Added `crates/machinista-web` (depends on `machinista-core` only; boundary test extended) with an
axum read-only server and translated library page. It embeds `SPEC/assets` (`tailwind.css`,
`motion.css`, `library.js`, `favicon.svg`), renders all nine DESIGN.md library ids exactly once,
and exposes only `GET`: `/`, `/static/*`, `/api/sources`, `/api/list`, `/api/file` (Range 206/416),
`/api/projects`, `/api/projects/file`, `/api/presets`, `/api/presets/file`. Files are opened
descriptor-relative with `O_NOFOLLOW`; traversal, absolute paths, symlinks, dotfiles and invalid
ids are refused; JSON is `Cache-Control: no-store`; unknown/mutating methods never write.

`machinista serve [--bind 127.0.0.1] [--port 8080] [--root DIR]` refuses non-loopback binds with
the Milestone 2 message, prints the bound loopback URL, and exits 0 on Ctrl-C; `run` still opens
no listener. `SPEC/assets/library.js` is shared by the prototype (static mode, no network calls)
and the native page (same-origin `/api/*` mode).

Evidence: `cargo test -p machinista-web` passed (4 HTTP integration tests: page ids/assets,
sources/list/file/Range 206/416, projects/presets list/download, traversal/symlink/method
refusals); `cargo test -p machinista-app --test cli serve_` passed (2 tests: non-loopback/bad bind
exit 1, real bind + page fetch + SIGINT exit 0); `./scripts/check-library.sh` passed 14/14
(populated/empty roots, 1280/768/375 screenshots, tab switching, preview source, tokens/layout
matching the raw prototype; screenshots in `e2e/screenshots/library-serve-*.png`);
`npm run prototype`/`npm run check` still pass; clippy/fmt clean.
