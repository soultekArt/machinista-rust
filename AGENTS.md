# Agent instructions

This template is driven by `SPEC/WORKFLOW.md`; the skills below are the enforcement.

## Check once per session

- `./scripts/check-toolchain.sh` exits 0 (tools present; `--setup` only installs Playwright, never Rust/podman). Exit 3 = missing.
- `./scripts/check-skills.sh` exits 0 (skills present, mirrors identical, this index complete; also ids). It is called by the toolchain gate.
- `./scripts/dev-stack.sh` starts the review stack (preview app on :3001, PocketBase on :8090).
Human-facing setup, configuration and check commands: `README.md` (single home); don't repeat them elsewhere.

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

### Vendored engineering skills

Matt Pocock's engineering skills are vendored unmodified from
[`mattpocock/skills`](https://github.com/mattpocock/skills) (`skills/engineering/`, commit
`5863806dd4e15c63174bee4e7515a4256792ecfa`), mirrored like the project skills and listed as
`mattpocock/<name>` so no name collides with the template's own `prototype`, `to-spec` and
`implement` equivalents. The MIT licence and the upstream `README.md` sit once, bucket-level, in
`.claude/skills/mattpocock/` (no per-folder licence); `check-skills.sh` fails if either loses its
upstream text. To update, copy `skills/engineering/` over
`.claude/skills/mattpocock/`, copy it to `.gg/skills/mattpocock/`, run `./scripts/check-skills.sh`,
and bump the commit here.

They read a domain glossary and ADRs; in this repo those are `CONTEXT.md` (plus `SPEC/DESIGN.md`) and
`SPEC/adr/`, as `docs/agents/domain.md` (next to this table) states. They assume the setup in
`docs/agents/`; work lives in `SPEC/tickets/` (see `docs/agents/issue-tracker.md`), not GitHub
Issues. Where a vendored skill and `SPEC/WORKFLOW.md` disagree, the workflow wins.

| Skill | Use when |
| --- | --- |
| `mattpocock/ask-matt` | Deciding which vendored skill or flow fits a situation. |
| `mattpocock/code-review` | Two-axis review of the diff since a fixed point (standards + spec). |
| `mattpocock/codebase-design` | Designing deep modules: small interfaces, clean seams. |
| `mattpocock/diagnosing-bugs` | Disciplined diagnosis loop for a hard bug or a performance regression. |
| `mattpocock/domain-modeling` | Sharpening project terminology and recording decisions, inline. |
| `mattpocock/grill-with-docs` | Grilling a plan or design while writing glossary entries and ADRs. |
| `mattpocock/implement` | Implementing a spec or ticket, TDD at pre-agreed seams. |
| `mattpocock/implement-spec` | Implementing a whole spec on one branch, across the ready frontier. |
| `mattpocock/improve-codebase-architecture` | Scanning for deepening opportunities as an HTML report. |
| `mattpocock/pr` | Writing a pull request body with before/after evidence and a merge-danger call. |
| `mattpocock/prototype` | A throwaway prototype to answer a design question (not this repo's `SPEC/html`). |
| `mattpocock/research` | Investigating a question from primary sources into a cited note. |
| `mattpocock/retro` | Improving the agent environment (checks, steering, tooling) after a session. |
| `mattpocock/setup-matt-pocock-skills` | Re-configuring the vendored skills' tracker and domain-doc layout. |
| `mattpocock/tdd` | Test-first red-green-refactor loops. |
| `mattpocock/to-spec` | Turning a conversation into a spec document. |
| `mattpocock/to-tickets` | Breaking a plan into tracer-bullet tickets with blocking edges. |
| `mattpocock/triage` | Moving issues through triage roles with labels. |
| `mattpocock/wayfinder` | Mapping work too large for one session as decision tickets. |
| `mattpocock/wizard` | Generating a bash wizard for steps only a human can run. |

Load one with `cat .claude/skills/mattpocock/<name>/SKILL.md`.

Their text assumes a harness that resolves skills by name - `Call the Skill tool with "tdd"`, "run
`/grill-with-docs`", "`/setup-matt-pocock-skills`". Here nothing is loaded by name, so read the file
instead: `Cat the skill tdd` means `cat .claude/skills/mattpocock/tdd/SKILL.md`, and `/grill-me`,
`/grilling` or `/to-questionnaire` are upstream *productivity* skills that were not vendored -
do that step by hand, as `spec-feature` / `feature` describe. Specific to `grill-with-docs`: its line
"Call the Skill tool twice, for `grilling` and `domain-modeling`" means read
`.claude/skills/mattpocock/domain-modeling/SKILL.md` and run the interview yourself, since
`grilling` is not installed (see `docs/agents/domain.md`).

## Numbers and where things live

- **Plan/ticket ids**: the next one is the highest 4-digit id + 1, counted across `SPEC/plans/`,
  `SPEC/tickets/`, `SPEC/archive/` and `SPEC/demo/{plans,tickets,archive}/`. Never hard-code it.
  Full rule: `SPEC/NUMBERING.md`; `./scripts/check-skills.sh` fails on duplicates.
  That script `exit 1`s if any of those six dirs is missing, and git does not track empty dirs, so
  a fresh clone needs any that are empty recreated.
- **One prototype home**: `SPEC/html/<view>.html` is the visual source. Rust views in
  `crates/server/src/views` translate it; the preview shell's frame loads the raw HTML or the app,
  and `/assets` is served from `SPEC/assets` by the app itself (prod and preview),
  so the prototype's images are the live app's images. Never copy a prototype into `crates/`.
- **Template home**: `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`,
  `SPEC/archive/`, `SPEC/html/`, `SPEC/assets/`, `SPEC/templates/`.
- **Demo home**: only the validation run's design and history (`SPEC/demo/DESIGN.md`, `plans/`,
  `tickets/`, `archive/` with `demo-` prefixed ids). Deleting it is safe.
- **Open template items** are listed in `SPEC/issues.md`; `HANDOVER.md` states what the template
  promises and what the next agent must adjust.

<!-- gg:init:start -->
# Project context

**What it is.** An agent-driven template for shipping web apps: a design becomes an HTML prototype in
`SPEC/html/`, a human reviews it live, then it is implemented in Rust (Axum + Maud) + HTMX with
PocketBase for persistence/auth and shipped as a container, installable as a PWA. Its starting
example is the home hero (an identity block) plus the subscribe form; a new project writes its own
views.

**Parts.** `crates/server` owns routing, Maud views, `/assets` serving, `/sw.js` (the service worker)
and the compile-time `preview` feature; `crates/shared` owns data only (nav, identity constants, PWA
copy, `COMMENT_STATUSES`, `REVIEW_RUNS`, `current_run`). Routes: `GET /`, `GET /about`, `/assets/*`
and `/sw.js` in both modes, plus `/__preview/*` (prototype, comments, run, inspect.js) only with the
`preview` feature. `pocketbase/pb_migrations/` is the comment schema; `e2e/` holds the browser
checks.

## The review shell (preview mode only)

The bar and the Inspect sidebar are the **shell's** chrome; the page is what a **frame** loads.

- The app document carries no review chrome. `wrap_page` copies the page's `<head>` plus
  `SHELL_CSS` and appends only chrome; the frame loads `/path?__preview_frame=1` (the handler's own
  output) or `/__preview/prototype/<view>`. Adding a widget to the page body puts it in the app
  frame only - that split is what makes app and prototype the same pixels.
- **Frame or shell is never decided by the query alone.** An in-frame link is cross-path, so
  `is_frame` also accepts a same-`Host` referer carrying `__preview_frame=1` on any path. Second
  layer: `inspect.js` re-adds the flag to same-origin link clicks and replaces a frame that ever
  contains `#preview-bar`. A nested shell has its own Home link, so dropping either layer makes the
  bug return on the *second* click.
- Inspect **hovers over** the frame; it never narrows it (`--side-w` sizes only the sidebar). Picks
  are geometry-free: the picker is injected into each frame and posts the selection, so a sidebar
  that covered the page would mispick. The picker is re-told its mode after every frame load.
- Presets (Desktop/Tablet/Mobile) live in the sidebar, not the bar; both bar buttons are
  `aria-pressed` toggles and the sidebar's colours come from `SHELL_CSS`, never Tailwind (built at
  runtime, after Tailwind compiled).

## Invariants that silently break things

- `preview` is compile-time: the prod binary refuses `APP_MODE=preview` (exit 2) and the routes do
  not exist. `cargo clippy --all-features` **cannot** see the prod-only `#[cfg(not(feature))]` code,
  so `cargo test -p server` without the feature is the prod path's only guard. `APP_MODE` is
  validated once and then ignored.
- Everything is cwd-relative: `/assets` is `ServeDir::new("SPEC/assets")`, prototypes default to
  `SPEC/html`. Run from the repo root or both 404. `SPEC_HTML_DIR` is `:`-split, so a colon in a
  path breaks lookup; compose mounts only `SPEC/html`.
- `[data-proto]` sequences must match between prototype and app and be non-empty. A prototype `id`
  is the comment join key: renaming it orphans comments.
- PocketBase 0.40: select keys reject dashes (hence `in_progress`, labels separate); a field cannot
  be added to an existing collection (1750000201 rebuilds by copy-and-rename); `sort=created` in a
  filter returns 400. Migrations run on container start; several `down`s are destructive and the
  chain is irreversible - never wipe `pb_data` to "fix" a migration.
- The service worker caches `/assets/*` and the CDN origins only; documents and `/__preview/*` are
  never cached. Only a build without `preview` registers it (`layout.rs`), and
  `crates/server/src/routes/pwa.rs` keeps its precache list equal to `SPEC/assets/sw.js`.
- `DEFAULT_HIDDEN_STATUSES` must list every status except `open` (and `archived` in all scopes);
  adding to `COMMENT_STATUSES` without it leaks into "This run". Consequence worth knowing:
  `in_progress`, `prototype_ready` and `implemented` are hidden from *every* sidebar scope, so
  comments parked there look like they vanished (reachable only by API).
- Run scoping is asymmetric: `active`/`all` filter `run = current`, `open` spans runs but still
  excludes archived. A comment saved without `run` matches no scope and is invisible.
- The admin token is server-side only (Bearer), never sent to the browser; without it the comment
  routes return 503. `dev-stack.sh` rewrites `POCKETBASE_ADMIN_TOKEN=` in `.env` and `.pb_admin_token`
  on each run, and the token expires - a stale token looks like an outage.

## Workflows the manifest does not express

- The shipped gates: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test -p server`, **and** `cargo test -p server --features preview` (both modes), then
  `./scripts/dev-stack.sh --build` and `npm run check`.
- `npm run check` **reuses anything answering on :3001**: change `inspect.js` or Rust and it passes
  against a stale container until `dev-stack.sh --build`. `SPEC/html` and `SPEC/assets` are host
  mounts, so prototype edits need no rebuild. `e2e/checks.json` is gitignored; absent, the
  prototype leg silently degrades to one weak selector.
- Both browser suites count their own records and fail on a mismatch, so deleting a check cannot
  leave a green run - if you add or remove a `record(`, update `EXPECTED_PROTOTYPE` (lib.mjs).
- Archive a comment with `POST /__preview/comments/:id/archive`; a PATCH to `status` is only for the
  flow statuses and must never write `archived`. Steps and evidence rules: `apply-comments` skill.
- Review stack: `dev-stack.sh` starts PocketBase first (force-recreating it if it is left exited by
  a failed migration), then the preview app. Never `podman run` these containers by hand, never
  `down -v`; teardown is `podman-compose --profile preview down`.
- Skills are mirrored in `.claude/skills` and `.gg/skills` and must stay byte-identical; edit both
  and run `./scripts/check-skills.sh`.
<!-- gg:init:end -->
