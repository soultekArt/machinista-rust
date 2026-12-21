# Agent instructions

This template is driven by `SPEC/WORKFLOW.md`; the skills below are the enforcement.

## Check once per session

- `./scripts/check-toolchain.sh` exits 0 (tools present; `--setup` only installs Playwright, never Rust/podman). Exit 3 = missing.
- `./scripts/check-skills.sh` exits 0 (skills present, runner paths linked, this index complete; also ids). It is called by the toolchain gate.
- `./scripts/dev-stack.sh` starts the review stack (host preview on :3001, PocketBase on :8090, library server on :8081) in the `pod_<COMPOSE_PROJECT_NAME>` pod; `--container`/`--build` run the container preview.
Human-facing setup, configuration and check commands: `README.md` (single home); don't repeat them elsewhere.

## Skills

The session runner only loads its built-in skills, so project skills are read, not invoked by
name. One rule for all of them:

```bash
cat .agents/skills/<name>/SKILL.md
```

All skills live in `.agents/skills/`, the one agent-neutral folder (ADR 0005). `.claude/skills` and
`.gg/skills` are symlinks to it for runners that read those paths. `./scripts/check-skills.sh` fails
if a link is a copy or this table and the folders disagree.

The project lifecycle, in the order a run uses them. Each run is one `run/NNNN-<slug>` branch and
one pull request: `init-app` and `add-feature` create the branch; the run is automated through the
validation runbook handoff, and after the developer's sign-off `close-run` pushes the branch and
opens the PR. `resume-run` resumes a pending run to that handoff or a blocker.

| Skill | Use when |
| --- | --- |
| `resume-run` | Start of any session, or "where are we": reads the run state and, if work is pending, resumes prototype/implement/automated review until the runbook handoff or a blocker; stops at handoff for validation. |
| `init-app` | Start of a project: reads `FEATURE.md`, grills the spec, creates `run/NNNN-<slug>`, writes DESIGN.md and phase 1 + 2 tickets, then runs prototype → implement → automated review to the runbook handoff. |
| `prototype` | All phase-1 tickets: builds the visual prototypes in `SPEC/html/` with `design-taste-frontend`, runs automated visual review, then calls `implement`. |
| `apply-comments` | Review comments are waiting (runbook feedback or a developer request): clarify them, turn them into tickets, and continue the affected prototype/implement loop to an updated runbook. |
| `add-feature` | A new feature or page on an initialised project: clarify, plan, create `run/NNNN-<slug>`, write tickets, then run prototype → implement → automated review to the runbook handoff. |
| `implement` | All phase-2 tickets: test-first backend work, full automated review (mechanical, visual, `mattpocock/code-review`), fix loop; writes `SPEC/runbooks/NNNN-<slug>.md` and stops at the developer handoff. |
| `close-run` | After the developer signs off the runbook: mark tickets done, gate, archive tickets/plan, archive `FEATURE.md` and write the next run's `FEATURE.md` with a next-session prompt, changelog, one commit, push and PR. |
| `design-taste-frontend` | Used by `prototype` and by `implement`'s automated visual/design checks (see its vendoring note below). |

Start a project with `cat .agents/skills/init-app/SKILL.md`; start any session with `resume-run`.
The run stops for the developer only at the validation runbook (`SPEC/runbooks/NNNN-<slug>.md`);
sign-off triggers `close-run`.

### Vendored design skill

`design-taste-frontend` is [`Leonxlnx/taste-skill`](https://github.com/Leonxlnx/taste-skill)
(`skills/taste-skill/`, MIT, Copyright (c) 2026 Leonxlnx), copied unmodified with its `scripts/`,
`assets/` and `references/`, and its `LICENSE` beside it. Its own Stop hook is not registered here.
The project's `SPEC/DESIGN.md` tokens and guardrails win over its palette and layout suggestions.

### Vendored engineering skills

Matt Pocock's engineering skills are vendored unmodified from
[`mattpocock/skills`](https://github.com/mattpocock/skills) (`skills/engineering/`, commit
`5863806dd4e15c63174bee4e7515a4256792ecfa`), mirrored like the project skills and listed as
`mattpocock/<name>` so no name collides with the template's own `prototype` and `implement`. Only the
seven skills this workflow calls are kept; the rest were stripped (`SPEC/plans/0029`, decision 10).
The MIT licence and the upstream `README.md` sit once, bucket-level, in `.agents/skills/mattpocock/`
(no per-folder licence); `check-skills.sh` fails if either loses its upstream text. To update, copy
the kept skills from `skills/engineering/` over `.agents/skills/mattpocock/`, run
`./scripts/check-skills.sh`, and bump the commit here.

They read a domain glossary and ADRs; in this repo those are `CONTEXT.md` (plus `SPEC/DESIGN.md`) and
`SPEC/adr/`, as `docs/agents/domain.md` (next to this table) states. They assume the setup in
`docs/agents/`; work lives in `SPEC/tickets/` (see `docs/agents/issue-tracker.md`), not GitHub
Issues. Where a vendored skill and `SPEC/WORKFLOW.md` disagree, the workflow wins.

| Skill | Use when |
| --- | --- |
| `mattpocock/code-review` | Two-axis review of the diff since a fixed point (standards + spec). |
| `mattpocock/domain-modeling` | Sharpening project terminology and recording decisions, inline. |
| `mattpocock/grill-with-docs` | Grilling a plan or design while writing glossary entries and ADRs. |
| `mattpocock/implement-spec` | Implementing a whole spec on one branch, across the ready frontier (model for `implement`). |
| `mattpocock/tdd` | Test-first red-green-refactor loops. |
| `mattpocock/to-spec` | Turning a conversation into a spec document. |
| `mattpocock/to-tickets` | Breaking a plan into tracer-bullet tickets with blocking edges. |

Load one with `cat .agents/skills/mattpocock/<name>/SKILL.md`.

Their text assumes a harness that resolves skills by name - `Call the Skill tool with "tdd"`, "run
`/grill-with-docs`". Here nothing is loaded by name, so read the file instead: `Cat the skill tdd`
means `cat .agents/skills/mattpocock/tdd/SKILL.md`, and `/grill-me`, `/grilling` or
`/to-questionnaire` are upstream *productivity* skills that were not vendored - do that step by hand,
as the project skills describe. Specific to `grill-with-docs`: its line "Call the Skill tool twice,
for `grilling` and `domain-modeling`" means read `.agents/skills/mattpocock/domain-modeling/SKILL.md`
and run the interview yourself, since `grilling` is not installed (see `docs/agents/domain.md`).

## Numbers and where things live

- **Plan/ticket ids**: the next one is the highest 4-digit id + 1, counted across `SPEC/plans/`,
  `SPEC/tickets/`, `SPEC/archive/` and `SPEC/demo/{plans,tickets,archive}/`. Never hard-code it.
  Full rule: `SPEC/NUMBERING.md`; `./scripts/check-skills.sh` fails on duplicates.
  Those six dirs, plus `SPEC/runbooks/` and `SPEC/archive/features/`, are kept in git with
  `.gitkeep` files, so a fresh clone has them.
- **One prototype home**: `SPEC/html/<view>.html` is the visual source. Dioxus views in
  `crates/web/src/{layout,pages,subscribe}.rs` translate it; the preview shell's frame loads the raw HTML or the app,
  and `/static` is served from `SPEC/assets` by the app itself (prod and preview),
  so the prototype's images are the live app's images. Never copy a prototype into `crates/`.
- **Template home**: `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`,
  `SPEC/archive/`, `SPEC/archive/features/`, `SPEC/runbooks/`, `SPEC/html/`, `SPEC/assets/`,
  `SPEC/templates/`. Each run's developer-facing manual validation lives in
  `SPEC/runbooks/NNNN-<slug>.md`; `close-run` archives `FEATURE.md` to `SPEC/archive/features/` and
  writes the next run's brief and prompt to the root `FEATURE.md`.
- **Demo home**: only the validation run's design and history (`SPEC/demo/DESIGN.md`, `plans/`,
  `tickets/`, `archive/` with `demo-` prefixed ids). Deleting it is safe.
- **Open template items** are listed in `SPEC/issues.md`; the current state is `README.md` and
  `CONTEXT.md`. The historical validation handover is `SPEC/setup/HANDOVER.md` (unedited).

<!-- gg:init:start -->
# Project context

**What it is.** An agent-driven template for shipping web apps: a design becomes an HTML prototype in
`SPEC/html/`, the agent builds all prototypes and implements them in Rust with Dioxus 0.7 fullstack
(rust-ui components + Tailwind v4) and PocketBase for persistence/auth, runs the automated review,
and hands the developer a validation runbook; the developer validates the run and sign-off triggers
`close-run`. Shipped as a container and installable as a PWA. Its starting
example is the home hero (an identity block) plus the subscribe form; a new project writes its own
views.

**Parts.** `crates/web` is the app: Dioxus routes and components, the vendored rust-ui components in
`src/ui/`, `/static` serving, `/sw.js`, the Tailwind build and the compile-time `preview` feature;
`crates/shared` owns the template vocabulary (nav/identity types, PWA copy, `COMMENT_STATUSES`,
`REVIEW_RUNS`, `current_run`) and the application-owned content registry. Routes: `GET /`,
`GET /manage`, `/static/*` and `/sw.js` in both modes, plus `/__preview/*` (prototype, comments, run,
inspect.js) only with the `preview` feature; `/about` answers 404. `pocketbase/pb_migrations/` holds
the comment, newsletter, editor and page-content schema; `e2e/` holds the browser checks.

## The review shell (preview mode only)

The bar and the Inspect sidebar are the **shell's** chrome; the page is what a **frame** loads.

- The app document carries no review chrome. The `Shell` component (`src/preview/shell.rs`) renders
  the bar, the frame and the sidebar; the frame loads `/path?__preview_frame=1` (the same document
  without the shell) or `/__preview/prototype/<view>`. Adding a widget to the page body puts it in the app
  frame only - that split is what makes app and prototype the same pixels.
- **Frame or shell is never decided by the query alone.** An in-frame link is cross-path, so
  `shell::Request::current` also accepts a same-`Host` referer carrying `__preview_frame=1` on any path. Second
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
  so `cargo test -p web --no-default-features --features server` and the prod router test are the
  prod path's guards; `scripts/prod-smoke.sh` proves it in an image. `APP_MODE` is validated once
  and then ignored.
- Everything is cwd-relative: `/static` is `ServeDir::new("SPEC/assets")`, prototypes default to
  `SPEC/html`. Run from the repo root or both 404. `SPEC_HTML_DIR` is `:`-split, so a colon in a
  path breaks lookup; compose mounts only `SPEC/html`.
- `[data-proto]` sequences must match between prototype and app and be non-empty. A prototype `id`
  is the comment join key: renaming it orphans comments.
- PocketBase 0.40: select keys reject dashes (hence `in_progress`, labels separate); a field cannot
  be added to an existing collection (1750000201 rebuilds by copy-and-rename); `sort=created` in a
  filter returns 400. Migrations run on container start; several `down`s are destructive and the
  chain is irreversible - never wipe `pb_data` to "fix" a migration.
- The service worker caches `/static/*` and the CDN origins only; documents and `/__preview/*` are
  never cached. Only a build without `preview` registers it (`layout.rs`), and
  `crates/web/src/pwa.rs` keeps its precache list equal to `SPEC/assets/sw.js`.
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
  `cargo clippy -p web --no-default-features --features server --all-targets -- -D warnings` (prod-only
  cfg), `cargo test -p web --no-default-features --features server`, **and** `cargo test -p web --all-features`
  (both modes), `npm run css:check`, `npm run contract`, then `./scripts/dev-stack.sh` and `npm run check`.
- The Dioxus client is built with `dx build --web`; the server finds it through `DIOXUS_PUBLIC_PATH`
  (or `public/` beside the binary). Dioxus owns `/assets` (its wasm bundle in release builds), which
  is why the shared folder is mounted at `/static` instead.
- `npm run check`, `npm run prototype` and `npm run navigation` build through
  `scripts/build-preview.sh` and compare `/__health`'s build id with `target/preview-build.id`; a
  stale host preview (pid in `target/preview-web.pid`) is restarted, a prod/foreign server fails
  loudly. `SPEC/html` and `SPEC/assets` are host mounts, so prototype edits need no rebuild;
  `scripts/dev-stack.sh` restarts the host preview and `--build` rebuilds the container preview.
  `e2e/checks.json` is committed and required; `SPEC/ids.json` is the committed prototype id
  baseline checked by `npm run contract` (`--update` only for deliberate renames).
- Both browser suites count their own records and fail on a mismatch, so deleting a check cannot
  leave a green run - if you add or remove a `record(`, update `EXPECTED_PROTOTYPE` (lib.mjs).
- Archive a comment with `POST /__preview/comments/:id/archive`; a PATCH to `status` is only for the
  flow statuses and must never write `archived`. Steps and evidence rules: `apply-comments` skill.
- Review stack: `dev-stack.sh` starts PocketBase first (force-recreating it if it is left exited by
  a failed migration), then the host preview app (or the container preview with `--container` /
  `--build`). Pod, container, image and volume names derive from `COMPOSE_PROJECT_NAME` in `.env`.
  Never `podman run` these containers by hand, never `down -v`; teardown is `podman-compose
  --profile preview down` plus stopping `target/machinista-serve.pid`/`target/preview-web.pid`.
- Skills live once in `.agents/skills`; `.claude/skills` and `.gg/skills` are symlinks to it. Edit
  the folder and run `./scripts/check-skills.sh`.
<!-- gg:init:end -->
