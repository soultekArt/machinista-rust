# WORKFLOW.md

The enforceable development contract for this template. Skills in `.agents/skills/` implement it; this file is the source they are checked against.

## Rules

1. **Spec before code.** Any feature or backend change starts with a document in `SPEC/plans/` and one or more tracer-bullet tickets in `SPEC/tickets/`, numbered per `SPEC/NUMBERING.md` (highest id + 1; demo history under `SPEC/demo/` uses `demo-` ids). No code without a ticket id in the change description.
2. **Prototype before implementation.** The HTML lives in `SPEC/html/` first and is validated by a human in preview mode.
3. **Small steps with feedback.** Each ticket is implemented with a failing test first (Rust unit or route test), then the fix, then the check (`cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo test`).
4. **Ids are the join key.** `id` in prototype = `data-proto` in the Dioxus RSX = row in `DESIGN.md` section 3. A comment without an id cannot be implemented.
5. **Preview proves it.** After implementing, the Prototype button shows the raw prototype and
   `npm run check` measures app against prototype; mismatches go back to step 2.
6. **History is versioned.** Plans and tickets are never deleted; completed ones move to `SPEC/archive/` with their outcome. `CONTEXT.md` gets a changelog entry for every committed change.
7. **No silent rule changes.** DESIGN.md changes are made deliberately, with the reason recorded.
8. **Toolchain first.** `./scripts/check-toolchain.sh` must exit 0 before design, implementation or review work; `--setup` installs Playwright + Chromium when missing. The browser checks are part of the loop, not optional tooling.
9. **A run is a branch and a PR.** `add-feature` creates `run/NNNN-<slug>` from the default branch before it writes the plan, and all of the run's work stays on that branch. `close-run` makes one commit, pushes the branch and opens the pull request against the default branch. Nothing is committed, pushed or opened from the default branch.

## Running preview mode

Install, run and test commands are in `README.md` (quick start, tests). Live review stack:
`./scripts/dev-stack.sh` (start / restart, refresh admin token; `--build` after Rust changes,
`--status` for state).

Review at `http://127.0.0.1:3001`: a shell whose bar carries **Prototype** (swap the frame to the raw
`SPEC/html` file) and **Inspect** (comments; it hovers over the right edge of the frame and stays pressed while open).
**Desktop/Tablet/Mobile** live in the sidebar and size the frame only; desktop is the default. PocketBase dashboard at
`http://127.0.0.1:8090/_/`.

Local binary without containers: the `cargo run` command is in `README.md` (quick start).

`APP_MODE=preview` is refused by a binary built without the feature, and `APP_MODE` defaults to `prod`.

## Prototype and app are one

- `SPEC/html/<view>.html` is the visual source; `crates/web/src/pages` translates it, never copies it.
- Images live in `SPEC/assets/` and are referenced as `/static/...`: the app serves that folder in
  prod and preview, so the prototype and the live view load the same files; `SPEC/html` is served
  raw at `/__preview/prototype/<view>`; the shell's frame loads it on **Prototype**, and the app's
  own clean document (`?__preview_frame=1`) otherwise.
- Prototypes are promoted to prod feature by feature as their tickets validate.

## Browser checks (Playwright)

Commands are in `README.md` (Tests); the variants and what each covers:

- `npm run check` - screenshots at 375/768/1280 + app-vs-prototype comparison
- `npm run shots` - screenshots + measured tokens only
- `npm run prototype` - Prototype button, raw prototype route, component order, assets

- Screenshots land in `e2e/screenshots/` (gitignored); `e2e/README.md` documents the environment.
- The checks build the preview binary themselves and never fall back to prod; they compare
  `/__health`'s build id with `target/preview-build.id` so a stale server is restarted (owned host
  preview) or rejected (prod/foreign), and a missing prototype endpoint fails the run (only
  `ALLOW_SKIP_PROTOTYPE=1` may drop that leg, and it says so).
- `npm run contract` checks prototype ids/data-proto markers against DESIGN.md section 3, the Dioxus
  RSX and the committed `SPEC/ids.json` baseline; deliberate renames update DESIGN and the baseline
  together. `e2e/checks.json` is committed and required (no weak fallback); keep it in step with
  DESIGN.md section 3. `.gg/screenshots` and `e2e/screenshots` hold the captures.
- `cargo test -p web --no-default-features --features server` exercises the prod path;
  `cargo test -p web --all-features` the preview one. The prod router test asserts the review routes
  are 404 for whichever set is built; `scripts/prod-smoke.sh` proves it in the image.
- A failing check blocks `validated` on a review comment and `done` on a ticket.
- Run against the live stack (`./scripts/dev-stack.sh`); without one running, the scripts start
  `target/debug/web` themselves.

## Statuses

Ticket: `todo` → `in-progress` → `review` → `done` → archived.
Comment (PocketBase): `open` → `in_progress` → `prototype_ready` → `implemented` → `validated`, or `wontfix`; `archived` once its ticket is in `SPEC/archive` (older feature run). Each comment carries a `run`; the preview shows only the current run (scopes: this run / open / all, archived excluded). Keys carry no dashes (PocketBase 0.40 select keys); labels shown to humans keep them ("In progress", "Prototype ready") and live in `shared::COMMENT_STATUSES`.

The two stay in sync: a comment's `in-progress` means its linked ticket is `in-progress`; `validated` only after preview comparison passes. Both are written through `PATCH /__preview/comments/:id` (the sidebar's status select and ticket field, and `apply-comments`), so the UI and the agent share one state machine; the linked ticket is the comment's `ticket` field (four digits).

## Skills

| Skill | Invoked | Enforces |
| --- | --- | --- |
| `resume-run` | user or model | Rule 8: reads run state (plans, tickets, comments, git) and names the next skill. Read-only. |
| `init-app` | user | Rules 1, 7: reads FEATURE.md, grills the spec, writes DESIGN.md and the phase 1 + 2 tickets. |
| `prototype` | model | Rules 2, 4: builds SPEC/html with stable ids via design-taste-frontend; visual review. |
| `apply-comments` | user | Rules 2, 4, 5: reads PocketBase comments, clarifies them, creates tickets; statuses stay in sync. |
| `add-feature` | user | Rules 1, 2, 9: clarifies a feature, starts `run/NNNN-<slug>` from the default branch, plans it, creates prototype and implement tickets. |
| `implement` | user | Rules 3, 5, 8: test-first backend work on the ready frontier; UI review; human handover. |
| `close-run` | user | Rules 3, 6, 9: refuses with pending work; otherwise gate, archive, changelog, one commit, push and PR. |
| `design-taste-frontend` | model | Rule 2: layout, copy and motion for the prototype; its checker runs on every visual change. |

Vendored engineering skills (`mattpocock/`, listed in `AGENTS.md`) used by these: grill-with-docs,
domain-modeling, to-tickets, implement-spec, tdd, code-review, to-spec.
