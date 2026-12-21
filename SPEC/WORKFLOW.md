# WORKFLOW.md

The enforceable development contract for this template. Skills in `.agents/skills/` implement it; this file is the source they are checked against.

## Rules

1. **Spec before code.** Any feature or backend change starts with a document in `SPEC/plans/` and one or more tracer-bullet tickets in `SPEC/tickets/`, numbered per `SPEC/NUMBERING.md` (highest id + 1; demo history under `SPEC/demo/` uses `demo-` ids). No code without a ticket id in the change description.
2. **Prototype before implementation.** The HTML lives in `SPEC/html/` first and is validated by the automated agent review (browser/contract checks, design-taste checker and visual inspection) before implementation; the developer validates the complete run through its runbook at the end.
3. **Small steps with feedback.** Each ticket is implemented with a failing test first (Rust unit or route test), then the fix, then the check (`cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, `cargo test`).
4. **Ids are the join key.** `id` in prototype = `data-proto` in the Dioxus RSX = row in `DESIGN.md` section 3. A comment without an id cannot be implemented.
5. **Preview proves it.** After implementing, the Prototype button shows the raw prototype and
   `npm run check` measures app against prototype; mismatches go back to step 2. The full automated review must pass before the runbook handoff.
6. **History is versioned.** Plans and tickets are never deleted; completed ones move to `SPEC/archive/` with their outcome. `CONTEXT.md` gets a changelog entry for every committed change. Completed `FEATURE.md` briefs move to `SPEC/archive/features/`; the new root `FEATURE.md` carries the next run.
7. **No silent rule changes.** DESIGN.md changes are made deliberately, with the reason recorded.
8. **Toolchain first.** `./scripts/check-toolchain.sh` must exit 0 before design, implementation or review work; `--setup` installs Playwright + Chromium when missing. The browser checks are part of the loop, not optional tooling.
9. **A run is a branch and a PR.** `init-app` and `add-feature` create `run/NNNN-<slug>` from the default branch before writing the plan, and all of the run's work stays on that branch. The automated run stops at the validation runbook handoff; after the developer signs off, `close-run` makes one commit, pushes the branch and opens the pull request against the default branch. Nothing is committed, pushed or opened from the default branch.
10. **Agent run, human validation at handoff.** After plan approval `init-app` and `add-feature` chain automatically through every `Phase: prototype` ticket, every `Phase: implement` ticket, the full automated review and `SPEC/runbooks/NNNN-<slug>.md`; there is no mid-run handover or prototype approval stop. The developer validates the run through the runbook; `resume-run` resumes the loop to the handoff or a blocker; developer sign-off triggers `close-run`.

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
- Automated review after the prototype tickets and after the last implementation ticket runs the
  checks above plus every application-declared suite (`npm run prototype:web`,
  `npm run component:contract`, `npm run review:contract`, app browser suites where present), the
  `design-taste-frontend` checker on every built page, an agent visual inspection of the screenshots
  and app-vs-prototype at 375/768/1280 (and app widths), and `mattpocock/code-review` (Standards and
  Spec axes) on the branch diff. Fix and re-run every failure, at most 3 cycles per issue; then
  write a `Status: blocked` runbook and stop. A check that did not run is reported as not run, never
  as passed. A failing check blocks a ticket moving to `review`, a `ready for validation` runbook
  and `close-run`.
- Run against the live stack (`./scripts/dev-stack.sh`); without one running, the scripts start
  `target/debug/web` themselves.

## Statuses

Ticket: `todo` → `in-progress` → `review` → `done` → archived. `review` means the ticket's
automated review passed and it awaits the run-level validation; a blocker in `review` or `done`
satisfies the blocking edge for the next phase. `done` is set at the developer's runbook sign-off
(`close-run`), then tickets move to `SPEC/archive/`.

Comment (PocketBase): `open` → `in_progress` → `prototype_ready` → `implemented` → `validated`, or `wontfix`; `archived` once its ticket is in `SPEC/archive` (older feature run). Each comment carries a `run`; the preview shows only the current run (scopes: this run / open / all, archived excluded). Keys carry no dashes (PocketBase 0.40 select keys); labels shown to humans keep them ("In progress", "Prototype ready") and live in `shared::COMMENT_STATUSES`.

The two stay in sync: a comment's `in-progress` means its linked ticket is `in-progress`; `prototype_ready` after its visual ticket passes the automated prototype review; `implemented` after its implementation ticket passes the automated review; `validated` at the developer's runbook sign-off and archived when the run closes. Both are written through `PATCH /__preview/comments/:id` (the sidebar's status select and ticket field, and `apply-comments`), so the UI and the agent share one state machine; the linked ticket is the comment's `ticket` field (four digits).

## Runbook and handoff

- Every run ends its automated phase with `SPEC/runbooks/NNNN-<slug>.md` (same id and slug as the
  plan). It is the developer's single manual-validation document and is committed by `close-run`.
- `Status:` is `ready for validation`, `blocked`, or `validated` (only after the developer's
  sign-off).
- Required sections: summary, branch and ticket ids; environment, start commands and local/LAN
  URLs; automated evidence (command, result, real exit code; not-run items listed as not run); a
  manual test checklist grouped by view/feature with numbered steps, expected outcomes, states,
  responsive widths, keyboard/a11y and error paths, where every ticket acceptance criterion is
  mapped to automated evidence or a manual step; known deviations, risks, accepted design-taste
  WARN reasons, screenshot paths and blockers; sign-off (outcome, validator, date, notes).
- No run is handed off with a `todo`/`in-progress` ticket or a failing automated-review check. After
  3 fix/re-check cycles on one issue, or when a product decision is needed, write
  `Status: blocked` with the exact evidence and stop.
- At `ready for validation`, tickets stay `review`; the agent stops and asks the developer to work
  through the runbook. Developer findings become tickets/comments and re-enter the loop through
  `apply-comments` (or direct tickets), which updates the runbook and returns to the handoff. Sign-off
  is recorded only from the developer's confirmation, then `close-run` runs in the same session.
- `close-run` archives the closing `FEATURE.md` to `SPEC/archive/features/FEATURE-NNNN-<slug>.md`
  and writes a new root `FEATURE.md` with the next run's brief and a concrete next-session prompt.

## Skills

| Skill | Invoked | Enforces |
| --- | --- | --- |
| `resume-run` | model or user | Rule 10: reads run state; if work is pending automatically resumes prototype/implement/automated review to the runbook handoff or blocker; stops at handoff for validation. |
| `init-app` | user | Rules 1, 2, 7, 9, 10: reads FEATURE.md, grills the spec, creates `run/NNNN-<slug>`, writes DESIGN.md and both phases, then runs prototype → implement → runbook automatically. |
| `prototype` | model | Rules 2, 4: builds all `Phase: prototype` tickets in SPEC/html via design-taste-frontend; automated visual review; then calls implement. |
| `apply-comments` | model or user | Rules 2, 4, 5, 10: turns feedback comments into tickets, then continues the affected prototype/implement loop to an updated runbook. |
| `add-feature` | user | Rules 1, 2, 9, 10: clarifies a feature, starts `run/NNNN-<slug>`, plans and tickets it, then runs prototype → implement → runbook automatically. |
| `implement` | model | Rules 3, 5, 8, 10: all `Phase: implement` tickets test-first; full automated review (checks, visual, code review); writes the validation runbook and stops at handoff. |
| `close-run` | model or user | Rules 3, 6, 9, 10: requires the developer's runbook sign-off; marks tickets done, archives tickets/plan/FEATURE.md, writes next FEATURE.md, changelog, one commit, push, PR. |
| `design-taste-frontend` | model | Rule 2: layout, copy and motion for the prototype and automated design checks; its checker runs on every visual change. |

Vendored engineering skills (`mattpocock/`, listed in `AGENTS.md`) used by these: grill-with-docs,
domain-modeling, to-tickets, implement-spec, tdd, code-review, to-spec.
