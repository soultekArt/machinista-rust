# WORKFLOW.md

The enforceable development contract for this template. Skills in `.claude/skills/` implement it; this file is the source they are checked against.

## Rules

1. **Spec before code.** Any feature or backend change starts with a document in `SPEC/plans/` and one or more tracer-bullet tickets in `SPEC/tickets/`, numbered per `SPEC/NUMBERING.md` (highest id + 1; demo history under `SPEC/demo/` uses `demo-` ids). No code without a ticket id in the change description.
2. **Prototype before implementation.** The HTML lives in `SPEC/html/` first and is validated by a human in preview mode.
3. **Small steps with feedback.** Each ticket is implemented with a failing test first (Rust unit or route test), then the fix, then the check (`cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo test`).
4. **Ids are the join key.** `id` in prototype = `data-proto` in Maud = row in `DESIGN.md` section 3. A comment without an id cannot be implemented.
5. **Preview proves it.** After implementing, the Prototype button shows the raw prototype and
   `npm run check` measures app against prototype; mismatches go back to step 2.
6. **History is versioned.** Plans and tickets are never deleted; completed ones move to `SPEC/archive/` with their outcome. `CONTEXT.md` gets a changelog entry for every committed change.
7. **No silent rule changes.** DESIGN.md changes are made deliberately, with the reason recorded.
8. **Toolchain first.** `./scripts/check-toolchain.sh` must exit 0 before design, implementation or review work; `--setup` installs Playwright + Chromium when missing. The browser checks are part of the loop, not optional tooling.

## Running preview mode

Live review stack (PocketBase + preview container):

```bash
./scripts/dev-stack.sh            # start / restart, refresh admin token
./scripts/dev-stack.sh --build    # after Rust changes
./scripts/dev-stack.sh --status
```

Review at `http://127.0.0.1:3001`: a shell whose bar carries **Prototype** (swap the frame to the raw
`SPEC/html` file) and **Inspect** (comments; it hovers over the right edge of the frame and stays pressed while open).
**Desktop/Tablet/Mobile** live in the sidebar and size the frame only; desktop is the default. PocketBase dashboard at
`http://127.0.0.1:8090/_/`.

Local binary without containers:

```bash
APP_MODE=preview POCKETBASE_URL=http://127.0.0.1:8090 POCKETBASE_ADMIN_TOKEN=<token> \
  cargo run -p server --features preview
```

`APP_MODE=preview` is refused by a binary built without the feature, and `APP_MODE` defaults to `prod`.

## Prototype and app are one

- `SPEC/html/<view>.html` is the visual source; `crates/server/src/views` translates it, never copies it.
- Images live in `SPEC/assets/` and are referenced as `/assets/...`: the app serves that folder in
  prod and preview, so the prototype and the live view load the same files; `SPEC/html` is served
  raw at `/__preview/prototype/<view>`; the shell's frame loads it on **Prototype**, and the app's
  own clean document (`?__preview_frame=1`) otherwise.
- Prototypes are promoted to prod feature by feature as their tickets validate.

## Browser checks (Playwright)

```bash
./scripts/check-toolchain.sh    # exit 0 = ready, 3 = missing tools (+ what to run)
./scripts/check-skills.sh       # skills present, mirrors identical, AGENTS.md index complete
npm run check                   # screenshots at 375/768/1280 + app-vs-prototype comparison
npm run shots                   # screenshots + measured tokens only
npm run prototype               # Prototype button, raw prototype route, component order, assets
```

- Screenshots land in `e2e/screenshots/` (gitignored); `e2e/README.md` documents the environment.
- The checks build the preview binary themselves and never fall back to prod; a missing prototype endpoint fails the run (only `ALLOW_SKIP_PROTOTYPE=1` may drop that leg, and it says so).
- Measured ids come from `e2e/checks.json`; keep them in step with DESIGN.md section 3. `.gg/screenshots` and `e2e/screenshots` hold the captures.
- `cargo test -p server` exercises the prod-only tests, `cargo test -p server --features preview` the preview ones; `crates/server/tests/split.rs` asserts the route split for whichever set is built.
- A failing check blocks `validated` on a review comment and `done` on a ticket.
- Run against the live stack (`./scripts/dev-stack.sh`); without one running, the scripts start `target/debug/server` themselves.

## Statuses

Ticket: `todo` → `in-progress` → `review` → `done` → archived.
Comment (PocketBase): `open` → `in_progress` → `prototype_ready` → `implemented` → `validated`, or `wontfix`; `archived` once its ticket is in `SPEC/archive` (older feature run). Each comment carries a `run`; the preview shows only the current run (scopes: this run / open / all, archived excluded). Keys carry no dashes (PocketBase 0.40 select keys); labels shown to humans keep them ("In progress", "Prototype ready") and live in `shared::COMMENT_STATUSES`.

The two stay in sync: a comment's `in-progress` means its linked ticket is `in-progress`; `validated` only after preview comparison passes.

## Skills

| Skill | Invoked | Enforces |
| --- | --- | --- |
| `init-app` | user | Rule 7, 1: questionnaire over default + provided DESIGN.md, writes CONTEXT.md and SPEC skeleton. |
| `spec-feature` | user | Rule 1: plan + tracer-bullet tickets in SPEC. |
| `prototype` | model | Rule 2, 4: produce/update SPEC/html with stable ids. |
| `feature` | user | Rules 1-8: single entry point for a new feature; delegates to the skills below. |
| `apply-comments` | user | Rules 2-6: read PocketBase comments, update prototype, then Rust, keep statuses in sync. |
| `review-change` | user | Rules 3, 5: test-first evidence, checks run, preview comparison. |

Inspired by mattpocock/skills: grill-with-docs (questioning + shared language), to-spec, to-tickets, tdd, implement, code-review.
