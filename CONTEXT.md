# Context

**Purpose.** This repository is an agent-driven template for web apps: a design (jpeg, Canva or PSD) becomes an HTML prototype, the prototype is reviewed by a human, then implemented in Rust + HTMX on the server crate and shipped in a container as a PWA-capable web app.

**One visual source.** `SPEC/html/<view>.html` is the prototype; Rust views translate it and are promoted to prod as features validate. There is no intermediate HTML copy and no separate demo view: the preview serves `SPEC/html` raw and the app serves `/assets` from `SPEC/assets`, so prototype and app load the same images.

**Mockups** live in `SPEC/mockups/` (reference only, never served).

**Template vs demo.** The template home is `SPEC/` (`DESIGN.md`, `WORKFLOW.md`, `NUMBERING.md`, `issues.md`, `html/`, `assets/`, `plans/ tickets/ archive/`, `templates/`). `README.md` is the human entry point (setup, config, checks); `INIT.md` at the root is the original request, kept unedited for provenance. The validation run's own history stays in `SPEC/demo/` (design, `demo-` prefixed plans/tickets/archive).

**Stack.** Rust (Axum) + Maud for type-safe HTML, HTMX on the client, PocketBase for persistence and auth, Podman/Docker Compose. Configuration lives in `Cargo.toml`, `compose.yaml`, `Containerfile` - those files are the first source of truth for technical detail.

**Where things live.**
- `crates/server` - axum app as a lib (`src/lib.rs`) plus a thin `src/main.rs`; routes in `src/routes`, Maud views in `src/views`; `/assets` is served from `SPEC/assets`.
- `crates/shared` - types shared between crates.
- `SPEC/` - template scaffolding: `DESIGN.md`, `WORKFLOW.md`, `NUMBERING.md`, `issues.md`, `templates/`, and the versioned history of your project in `plans/`, `tickets/`, `archive/`, `html/`.
- `SPEC/html/` + `SPEC/assets/` - prototypes and the images they (and the app) load.
- `SPEC/demo/` - the validation run's history only (design, demo-prefixed plans/tickets/archive).
- `.claude/skills/<name>/SKILL.md` - template skills (start a feature with `feature`) that enforce the workflow, mirrored byte-for-byte in `.gg/skills/`. Load any of them with `cat .claude/skills/<name>/SKILL.md`; `AGENTS.md` indexes them and `scripts/check-skills.sh` keeps folder, mirror and index in step.
- `pocketbase/` - review-phase migrations and setup notes.
- `scripts/dev-stack.sh` - starts/refreshes the review stack (`--build` after Rust changes, `--status` to inspect).
- `scripts/check-toolchain.sh` - verifies (or with `--setup` installs) cargo/clippy/rustfmt, podman, Node, Playwright + Chromium; writes `.toolchain-status`.
- `e2e/` - Playwright: `npm run check` (shots at 375/768/1280, app-vs-prototype tokens, component order, prototype iframe).

**The loop (never skipped).**
1. Analyse the request in `SPEC/` (plan in `SPEC/plans`, tickets in `SPEC/tickets`).
2. Prototype the HTML in `SPEC/html/`.
3. Human review in preview mode (comment on elements).
4. Implement in Rust, keeping `data-proto` ids.
5. Compare app against prototype in preview mode, review, validate.

Backend changes go through the same loop: the prototype is updated first.

**Conventions.**
- Every rendered component carries `data-proto="<view>.<component>"`; the same id exists on the prototype element.
- Prototype element ids (`id="..."`) are the join key between comments, prototype HTML and Rust source.
- Preview mode is a cargo feature (`preview`); prod builds do not ship review code.

Visual identity is the template's Brutalism design system reconciled with the demo mockup (see `SPEC/DESIGN.md` sections 2 and 7): `brut-*` token classes, dark canvas `#0A0A0A`, primary `#DD614C` only as an interaction signal, square shapes, Darker Grotesque + JetBrains Mono, moderate type scale.

Numbering: next plan/ticket id = highest 4-digit id + 1 across `SPEC/*` and `SPEC/demo/*` (`SPEC/NUMBERING.md`).

See `SPEC/DESIGN.md` for design rules and `SPEC/WORKFLOW.md` for the enforceable workflow.

**Decisions.** Hard-to-reverse choices are recorded as short records in `SPEC/adr/` (index in
`SPEC/adr/README.md`); plans in `SPEC/plans/` hold the reasoning for one change only.

## Changelog

Newest first. One entry per committed change: date, what changed, which `SPEC/` documents it produced.

- **2026-11-02** - Check tooling and commit gate: `scripts/commit-gate.sh` runs fmt, clippy, both test sets, the toolchain/skills check and `npm run lint` (`--full` adds `npm run check`); `check-toolchain.sh`'s shell leg now runs the real shellcheck+shfmt and adds `shell` to `missing` when it finds something; `/commit` (`.gg/commands/commit.md`, mirrored in `.claude/commands/`) runs the gate then the `review-change` walk before committing; `frame_notice` escapes `<` so a crafted `?path=` cannot close its script (pinned by `the_frame_notice_cannot_close_its_script`).
- **2026-11-02** - Shared-vocabulary follow-up: the dashboard has its own prototype (`SPEC/html/dashboard.html`), so every route names a real one; the shell opens the frame on the page's own route (`app_path`), offers Prototype only when the file exists, and returns to that route after a prototype (`?path=`, reported by a notice the prototype viewer appends); `inspect.js` is served with a content hash so a rebuilt shell is never a cached one; the footer rendered `#subscribe-form` twice (layout wrapper + `subscribe_form::markup`), fixed and pinned by `no_page_renders_a_duplicate_id`.
- **2026-11-02** - Shared-vocabulary pass (checklist item `naming`): `/about` is a real page (route, prototype `SPEC/html/about.html`, `data-proto="about.hero"`, tests pinning one prototype per page), the nav answers from `shared::PagePath` so a handler and its nav entry cannot drift, `FilmSummary.slug` is documented as the poster key instead of a dropped `/films/` route, `released_card` lost its unused slug parameter, `/__health` exists as `server::health` (the comment promised it), and `SPEC/adr/` holds the decision records.
- **2026-11-02** - Handover and commit of the docs work: `HANDOVER.md` gained a "where it stands now" section (docs single-sourcing, checklist state, end-of-run check results, next steps), `.gg-checklist.json` kept out of the container build, and every gate re-run green (fmt, clippy, both test sets, dev-stack build, skills, toolchain, `npm run check` 12/12 + 26/26).
- **2026-11-02** - Docs entry point: `README.md` (purpose, requirements, quick start, config, tests, layout) and `LICENSE` (MIT) added; setup commands live in the README only, `HANDOVER.md`, `SPEC/WORKFLOW.md` and `e2e/README.md` point to it (HANDOVER keeps only what was last run). `SPEC/issues.md` records the reconciliation and keeps `INIT.md` at the root as the unedited original request, flagged in the README and here. Checklist item `docs`.
- **2026-11-02** - Review comments 0026/0027/0028 validated and archived (human: "consider the task done"; demo values accepted): the author name is `shared::AUTHOR_NAME` (hero, header, title, copyright), the footer labels the social list "Newsletter", and released posters show a caption on hover and on keyboard focus. Tickets 0026-0028; both comments `implemented`, awaiting human review before `validated`.
- **2026-11-02** - Ticket 0020: the review bar serves the request again - **Prototype** toggles the raw `SPEC/html` file (`aria-pressed`, darkened while it shows, second press returns; visibility is the `hidden` class so `fixed` cannot win), **Inspect** unchanged; Compare, the `?__preview_frame=1` second render path and the bar-less layout are removed; `e2e/compare.mjs` becomes `e2e/prototype.mjs` (7 checks). Fixed an in-frame link click (Home) nesting the shell inside the frame - repeatedly, since the nested shell has its own Home link: `is_frame` also recognises a same-host frame referer on any path (the old same-path comparison failed cross-path: `/about` linking Home), the shell re-adds the frame flag to same-origin link clicks inside the frame, and it replaces a frame that ever contains a bar. Then the review shell: the bar kept only Prototype and Inspect (both pressed toggles), the Desktop/Tablet/Mobile presets moved into the sidebar with desktop as the default, and Inspect hovers over the frame without resizing it; picking stays active with the panel open (the panel covers only the right edge, and a pick on any visible element is accurate). The shell: Inspect became a shell region (narrows the frame, styled from `SHELL_CSS`, no Tailwind), picking moved into the frames via an injected `postMessage` picker (a `data-proto` pick maps to its visible twin), the bar and Inspect sidebar are a wrapper, the page renders in one frame (app or raw prototype) with Desktop/Tablet/Mobile presets, and the page document carries no review chrome, so nothing shifts on a switch. Plan `SPEC/plans/0019-conclude-the-template.md` (drift table: button drift, PWA, prod build, comment/ticket sync, backend loop, demo content) and tickets 0021-0025 written.
- **2026-11-02** - Handover: the mockup is back under `SPEC/mockups/` (it had been lost with the demo assets), compare frames, and `HANDOVER.md` with the request checklist and remaining adjustments.
- **2026-11-02** - Prototype is the single source: `SPEC/html/index.html` and the demo assets moved back to the template home (assets under `SPEC/assets`, served by the app in prod and preview); preview bar gained **Compare** (prototype above, implemented view below, same URL); prototype loading accepts a `:`-separated `SPEC_HTML_DIR`. `SPEC/demo/` keeps only design and history.
- **2026-11-02** - Fresh-project preview fixed: compose defaults to `/app/SPEC/html` with both dirs mounted, the image creates that dir, `dev-stack.sh` recreates the preview when the served folder is invisible, `e2e` uses the served dir, and the questionnaire is back under `SPEC/templates/design/`. Proven with and without `SPEC/demo/`.
- **2026-11-02** - Demo-shaped defaults removed: prototype dir defaults to `SPEC/html` (demo opted in explicitly by compose, `dev-stack.sh`, `e2e`); demo plans renamed `demo-000N-…`; hard-coded "next number" dropped from AGENTS/NUMBERING; changelog note added for pre-split paths.
- **2026-11-02** - Template/demo split (note: pre-split changelog entries below cite the old layout — `SPEC/plans`, `SPEC/html`, `SPEC/assets`, `SPEC/DESIGN.md` — which now live under `SPEC/demo/`): demo design, prototypes, assets, plans/tickets/archive and browser-check selectors moved under `SPEC/demo/` with `demo-` prefixed ids; template `SPEC/` keeps `DESIGN.md`, `WORKFLOW.md`, new `NUMBERING.md` and `issues.md`; numbering rule added to `AGENTS.md`, `feature`, `spec-feature`, and enforced by `check-skills.sh`; open template items recorded.
- **2026-11-02** - Template readiness: new `feature` skill (grill -> spec -> prototype -> review -> implement -> close) with mirrors and `AGENTS.md` entry, stale ticket 0016 archived, `.DS_Store`/lock/token files ignored, first commit.
- **2026-11-02** - Filter fix: `all` now lists every current-run status except `archived` (in_progress and implemented included); `active`/`open` keep the hidden set; tests cover 7 statuses across 3 scopes and the live scopes were checked with in_progress/implemented records.
- **2026-11-02** - Comment runs and `archived` status (ticket 0018): `run` field, scopes This run / Open / All, archived comments filed with their ticket in `SPEC/archive`; 0.40 schema rebuild migrations and a data-preserving copy. Live-verified.
- **2026-11-02** - Inspect sidebar filters handled comments (ticket 0017): defaults to `open`, Open/All chips, status labels in prose; server filter param `closed=1` for the full history. Verified live.
- **2026-11-02** - `/apply-comments` run: nothing new open; comments 0014 and 0015 marked `validated` (human confirmation) and archived. Status keys made dash-free (`in_progress`, `prototype_ready`) by migration 1750000100 with existing records migrated and labels in `shared::COMMENT_STATUSES`; `dev-stack.sh` now forces a restart when PocketBase is not answering so a failed migration cannot leave a zombie.
- **2026-11-02** - Skills layout made canonical and checked: `skill/SKILL.md` special case removed, one load instruction for all five, `scripts/check-skills.sh` (called by the toolchain gate) fails on mirror drift, a folder without `SKILL.md`, or an `AGENTS.md` entry with no file. Skill and host clippy flags unified to `--all-features`.
- **2026-11-02** - Project skills made discoverable: `AGENTS.md` (index + load instructions), mirrors in `.gg/skills/` and `skill/SKILL.md`, `apply-comments` rewritten to use the live stack and `npm run check`.
- **2026-11-02** - Browser checks hardened: Chromium presence probed by binary (not `--dry-run`), measured ids moved to `e2e/checks.json` with validation and missing-element failures, prototype leg can no longer be skipped silently, scripts always build the preview binary, split tests added (`tests/split.rs` + a real prod route test). `init-app` step 0 now starts the stack before `npm run check`.
- **2026-11-02** - Browser test setup integrated: `e2e/` Playwright scripts (`npm run check`/`shots`/`compare`), `scripts/check-toolchain.sh` gate wired into `init-app`, WORKFLOW rule 8 and the review skills. `npm run check` passes against the live preview.
- **2026-11-02** - Ticket 0015 follow-up: poster tiles no longer link to the dropped `/films/*`, dead-link and route guards added, and a Maud class-attribute bug on the active nav link fixed (all pinned by tests).
- **2026-11-02** - Live comment applied (ticket 0015): nav reduced to Home + About in `shared::NAV` and the prototype, test added, redeployed and verified in the running app; `/films`, `/screenings`, `/contact` dropped from ticket 0013.
- **2026-11-02** - Shell lint installed and clean: `shellcheck -s bash` (0.11.0) and `shfmt -i 2 -ln bash -d` report nothing on `scripts/dev-stack.sh`; stack re-run exits 0 with both containers up and the Inspect sidebar loading 3 PocketBase comments.
- **2026-11-02** - `scripts/dev-stack.sh` rewritten in bash per the shell style pack: `set -euo pipefail`, `[[ ]]`, quoted expansions, `local`, `mktemp` + `trap` cleanup, JSON-escaped credentials. Preview bar stays at the top (user decision); re-verified live after the rewrite.
- **2026-11-02** - Live review loop exercised on podman: `scripts/dev-stack.sh` starts PocketBase + the preview container (port 3001) idempotently, a comment left in the Inspect sidebar was stored in PocketBase, and ticket 0014 applied it - prototype first, then Rust, redeployed, class strings verified identical. PocketBase migration and API fixes for 0.40 (`--migrationsDir`, select keys, filter without `sort`).
- **2026-11-02** - Ticket 0008 done: `Containerfile` `PREVIEW` build arg, compose `app` (prod, review code absent) and `app-preview` (profile, prototypes mounted on port 3001), `.dockerignore` hardened. Shared Tailwind config deferred to its own ticket.
- **2026-11-02** - Preview mode implemented and verified (tickets 0001-0005 archived): `preview` cargo feature, `APP_MODE`, prototype viewer at `/__preview/prototype/<view>`, inspect sidebar posting comments to PocketBase via a server-side admin token, additive PocketBase migration and `.env.example`. 20 tests pass with the feature, 13 without.
- **2026-11-02** - Visual comparison at 375/768/1280px: app and prototype now identical in background, fonts, hero/section sizes and layout boxes. Fixed the mobile header wrap + horizontal scroll (DESIGN.md section 5) and the consent label font in both prototype and app.
- **2026-11-02** - App/prototype comparison: ids, `data-proto` counts and order, class strings and head parity identical; title drift fixed (product name + tagline from `crates/shared`). 10 tests pass. Ticket 0011 archived.
- **2026-11-02** - Home view implemented in Rust (ticket 0011, in review): `server` is now a lib + bin, `views/film_card.rs`, `views/section_heading.rs`, `views/subscribe_form.rs`, dark layout, `/assets` served from `SPEC/assets`. 8 tests pass, clippy and fmt clean.
- **2026-11-02** - Home prototype `SPEC/html/index.html` written (ticket 0007, in review): 10 component ids, 18 `data-proto` markers, placeholder posters in `SPEC/assets/posters/`, invented sample content.
- **2026-11-02** - `init-app` run on the demo mockup: DESIGN.md sections 1, 2 and 7 written (dark palette, moderate scale, 10 home components mapped), plan 0002 (demo workflow) and tickets 0010-0013 opened, ticket 0006 archived, mockup stored in `SPEC/assets/`.
- **2026-11-02** - DESIGN.md default replaced by the template's Brutalism design system (tokens, typography, anti-patterns, AA caveat on primary). Tickets 0007/0008 updated to match. Plan 0001 records the choice.
- **2026-11-02** - Bootstrap of the workflow documents: `CONTEXT.md`, `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/0001-agent-driven-workflow.md`, tickets 0001-0009, skill drafts. No application code changed. Preview/prod mode, prototype route, inspect bar, PocketBase comments, migrations are scoped but not implemented.
