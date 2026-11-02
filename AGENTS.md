# Agent instructions

This template is driven by `SPEC/WORKFLOW.md`; the skills below are the enforcement.

## Check once per session

- `./scripts/check-toolchain.sh` exits 0 (tools present; `--setup` only installs Playwright, never Rust/podman). Exit 3 = missing.
- `./scripts/check-skills.sh` exits 0 (skills present, mirrors identical, this index complete; also ids). It is called by the toolchain gate.
- `./scripts/dev-stack.sh` starts the review stack (preview app on :3001, PocketBase on :8090).

## Skills

The session runner only loads its built-in skills, so project skills are read, not invoked by
name. One rule for all of them:

```bash
cat .claude/skills/<name>/SKILL.md
```

`.gg/skills/` is a byte-identical mirror (some runners read that path); `./scripts/check-skills.sh`
keeps both in step and fails if this table and the folders disagree.

| Skill | Use when |
| --- | --- |
| `init-app` | Start of a project: questionnaire, DESIGN.md, CONTEXT.md, SPEC skeleton. |
| `spec-feature` | Turning a request into plan + tickets (steps 2-3 of `feature`). |
| `prototype` | Creating or updating HTML in `SPEC/html/` with stable ids. |
| `feature` | **Adding a feature**: grill, plan, tickets, prototype, review, implement, close. Start here. |
| `apply-comments` | Review comments are waiting in PocketBase; run the loop for them. |
| `review-change` | Before marking a ticket done or committing: checks, screenshots, drift. |

Start a feature with `cat .claude/skills/feature/SKILL.md`; it points at the rest.

## Numbers and where things live

- **Plan/ticket ids**: the next one is the highest 4-digit id + 1, counted across `SPEC/plans/`,
  `SPEC/tickets/`, `SPEC/archive/` and `SPEC/demo/{plans,tickets,archive}/`. Never hard-code it.
  Full rule: `SPEC/NUMBERING.md`; `./scripts/check-skills.sh` fails on duplicates.
  That script `exit 1`s if any of those six dirs is missing — `SPEC/plans/` and `SPEC/tickets/`
  are empty now and git does not track empty dirs, so a fresh clone needs them recreated.
- **One prototype home**: `SPEC/html/<view>.html` is the visual source. Rust views in
  `crates/server/src/views` translate it; the preview serves the raw HTML next to the running view
  for comparison, and `/assets` is served from `SPEC/assets` by the app itself (prod and preview),
  so the prototype's images are the live app's images. Never copy a prototype into `crates/`.
- **Template home**: `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`,
  `SPEC/archive/`, `SPEC/html/`, `SPEC/assets/`, `SPEC/templates/`.
- **Demo home**: only the validation run's design and history (`SPEC/demo/DESIGN.md`, `plans/`,
  `tickets/`, `archive/` with `demo-` prefixed ids). Deleting it is safe.
- **Open template items** are listed in `SPEC/issues.md`; `HANDOVER.md` states what the template
  promises and what the next agent must adjust.

<!-- gg:init:start -->
# Project context

**What it is.** An agent-driven template for shipping web apps: a design becomes an HTML prototype in `SPEC/html/`, a human reviews it in a live preview, then it is implemented in Rust (Axum + Maud) + HTMX with PocketBase for persistence/auth, and shipped in a container. The current content (a filmmaker portfolio) is demo data to replace per project.

**Parts.** `crates/server` owns routing, Maud views, `/assets` serving and the compile-time `preview` feature; `crates/shared` owns data only (nav, films, `COMMENT_STATUSES`, `current_run`). Routes: `GET /`, `GET /dashboard`, `/assets/*` in both modes; `/__preview/{prototype/:name,inspect.js,run,comments}` exist only with the `preview` feature. `pocketbase/pb_migrations/` holds the comment-collection schema; `e2e/` holds the Playwright app-vs-prototype checks.

**Invariants that silently break things**
- `preview` is a compile-time split, not a runtime flag: the prod binary refuses `APP_MODE=preview` (exit 2), and preview routes exist only when built with `--features preview` (`Containerfile` ARG `PREVIEW`). `APP_MODE` is validated then never consulted afterwards.
- The preview routes live entirely in `#[cfg(feature = "preview")]` code, which `cargo clippy --all-features` never lints and `cargo test` compiles or skips depending on the feature. Check the prod path with `cargo test -p server` *without* the feature as well.
- Everything is cwd-relative: `/assets` is `ServeDir::new("SPEC/assets")` and prototypes default to `SPEC/html`. Run the binary from the repo root, or asset/prototype lookups 404.
- `SPEC_HTML_DIR` is a `:`-separated list, first dir containing `<view>.html` wins. A `:` inside any path breaks the join/re-split in `create_router`. Compose mounts only `SPEC/html`, and `dev-stack.sh` forces `/app/SPEC/html`, so extra dirs 404 in-container.
- `[data-proto]` sequences must be identical in prototype and app, and non-empty (empty counts as failure). A prototype `id` is the comment join key: renaming it orphans stored comments.
- In preview mode the app is a **review shell**: bar + Inspect sidebar + one frame. The shell wraps the page's `<head>` and renders only the chrome; the page itself is what the frame loads - `/path?__preview_frame=1` (the handler's clean document) or `/__preview/prototype/<view>`. Keep the page free of review chrome: that is what makes app and prototype the same pixels (ticket 0020).
- A navigation **inside** the frame drops `?__preview_frame=1` (the Home link). Two guards: `is_frame` also accepts a referer from this `Host` with the frame flag **on any path** (an in-frame link is cross-path: `/about` linking to `/`), and `inspect.js` re-adds the flag to same-origin link clicks and GET form submits in the frame, replacing any frame that still ended up with a bar. Never decide "frame or shell" from the query alone - a nested shell also carries a Home link, so the bug returns on the second click.
- The bar holds only **Prototype** and **Inspect**, both `aria-pressed` toggles (Inspect's state is the shell's, not the page's). The **Desktop/Tablet/Mobile** presets are the sidebar's chips and size the frame only; desktop is the default.
- Inspect **hovers**: `--side-w` sizes the sidebar only and the frame keeps its full width (`width: min(var(--screen-w, 100vw), 100vw)`), so opening it never reflows the page. Picking stays on with the panel open - a click on any visible element selects it, because the sidebar only covers the right edge. Clicks inside a frame never reach the shell, so both reviewed documents get `picker.js` (`PICKER_JS`/`PAIR_PICKER_JS`): picking is on by default (the shell can stand it down) and they `postMessage` the selected element (a `data-proto` pick maps to its visible twin's `#id`). The sidebar is built at runtime, so its colours live in `SHELL_CSS` (`--ink`, `--text`, ...), never in Tailwind classes.
- `DEFAULT_HIDDEN_STATUSES` must list every status except `open` (and `archived` in all scopes). Adding a status to `shared::COMMENT_STATUSES` without it makes it leak into "This run"; `every_status_has_the_expected_visibility_in_each_scope` pins the grid.
- PocketBase 0.40: select keys reject dashes (hence `in_progress`, labels separate), a field cannot be added to an existing collection (1750000201 rebuilds the collection by copy-and-rename), and `sort=created` in a list filter returns 400. Migrations run on container start; several `down`s are destructive and the chain is effectively irreversible, so never wipe the `pb_data` volume to "fix" a migration.
- The admin token is server-side only (Bearer), never sent to the browser; without it comments return 503. `dev-stack.sh` rewrites `POCKETBASE_ADMIN_TOKEN=` in `.env` and `.pb_admin_token` on each run, and the token expires on its own — re-run the script.

**Review stack** (`./scripts/dev-stack.sh`, podman-compose; `--build` rebuilds the preview image after Rust changes, `--status` prints state, anything else exits 2). Never `podman run` these containers by hand: compose tracks pod membership, and PocketBase may be left exited after a failed migration (the script force-recreates it). Teardown is `podman-compose --profile preview down` — never `down -v`. The prod image is built manually (`podman-compose --profile prod build app`) and is not currently exercised.

**Browser checks.** `npm run check` = shots + prototype. It builds `target/debug/server --features preview` but reuses anything already answering on `:3001`, so a stale container passes (change `inspect.js` and it fails until `dev-stack.sh --build`); `./scripts/dev-stack.sh --build` is the real gate. `e2e/checks.json` (gitignored) holds the measured selectors and silently falls back to one weak check when absent — recreate it from `SPEC/DESIGN.md` per new project. `prototype` requires the preview feature and `#preview-bar`; `SKIP_SPAWN`, `APP_URL`, `PROTO_URL`, `SPEC_HTML_DIR` (`ALLOW_SKIP_PROTOTYPE=1`) override it.
<!-- gg:init:end -->
