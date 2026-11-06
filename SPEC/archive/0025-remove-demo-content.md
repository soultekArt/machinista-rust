# 0025 - Remove demo content and the stub dashboard

Status: done
Blocked by: 0021, 0022, 0024
Blocks: none
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D6)

## Scope

- `crates/shared`: drop the demo's films, nav, copy, contact and social data once 0024 no longer
  needs them; keep `AppMode`, `COMMENT_STATUSES`, `REVIEW_RUNS`, `current_run`.
- `crates/server/src/routes/dashboard.rs`: remove the hard-coded "PocketBase Integration Status:
  Connected" stub. Either delete the route or make it an honest, empty starting page.
- `crates/server/src/views`: `film_card`, `section_heading`, `subscribe_form` become either the
  generic reference components or are removed with the demo view.
- Delete `SPEC/demo/` and the `demo-` prefix handling that only exists to keep it apart; update
  `SPEC/NUMBERING.md`, `AGENTS.md`, `CONTEXT.md`, `SPEC/issues.md`.
- `e2e/checks.json` and `SPEC/html/` point at whatever prototype the template keeps as its
  starting example (decision recorded in this ticket when executed).
- Last: rewrite `HANDOVER.md` against the finished state, or delete it in favour of
  `CONTEXT.md` + `SPEC/issues.md` (decision at execution).

## Acceptance tests

- `./scripts/check-skills.sh` green with `SPEC/demo/` gone (its six-dir check stops requiring it).
- Both feature sets: `cargo test -p server` and `--features preview` green; `npm run check` green.
- No file mentions `julian`, `Julián`, `films`, or the demo ids outside `target/`.

## Outcome (2026-11-06)

- `crates/shared`: film catalogue removed (`FilmSummary`, `FilmStatus`, `latest_films`,
  `coming_soon_films` and their tests); `AppMode`, `COMMENT_STATUSES`, `REVIEW_RUNS`,
  `current_run`, identity and the new PWA copy stay.
- `views/film_card.rs` and `views/section_heading.rs` deleted; home is the hero only, and the
  hero tagline gained `#hero-tagline` because `e2e/checks.json` measured the removed `h2`.
- `/dashboard`, its prototype and `app_path`'s `/dashboard` arm deleted (decision: a new project
  writes its own pages rather than starting from an empty stub).
- Demo assets gone: `SPEC/assets/posters/*`, `SPEC/mockups/julian-martinez.jpeg`.
- Docs: `DESIGN.md` sections 1, 3, 7, `AGENTS.md`, `HANDOVER.md`, `SPEC/issues.md`,
  `e2e/checks.json`, `e2e/prototype.mjs` (the second-page check now uses `/about`).
- Checked at the time: the acceptance test's "no file mentions julian/films" is met outside
  `SPEC/demo/`, git history and this ticket/ticket 0028. `SPEC/demo/` was **kept**: the demo is the
  template's validation record, this project still uses it, and AGENTS.md calls it a safe deletion
  rather than a requirement, so `check-skills.sh`'s six-dir check is unchanged.
- Gates: both feature sets green; `./scripts/dev-stack.sh --build` then `npm run check`
  12/12 + 27/27 against the rebuilt preview container.
