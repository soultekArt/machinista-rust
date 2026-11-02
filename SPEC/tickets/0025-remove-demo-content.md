# 0025 - Remove demo content and the stub dashboard

Status: todo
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

## Outcome

(pending)
