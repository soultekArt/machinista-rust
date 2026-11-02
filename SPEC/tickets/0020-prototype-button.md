# 0020 - Prototype button replaces Compare

Status: done
Blocked by: none
Blocks: 0022, 0023
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D1, D7)

## Scope

- `crates/server/src/routes/preview/mod.rs`: `bar_markup` renders **Prototype** and **Inspect**.
  The Prototype panel is one iframe (`#preview-prototype`) whose `src` is the raw prototype
  (`/__preview/prototype/<view>`), sized to the viewport under the bar. The Compare panel
  (`#preview-compare`, `#preview-implemented`) is removed.
- `crates/server/src/routes/preview/inspect.js`: `compare` action becomes `prototype`; no
  `?__preview_frame=1` second render path. The Prototype button is a toggle: `aria-pressed="true"` (darkened by
  `aria-pressed:*`) while the prototype shows, pressing it again returns to the app. No extra
  "back" button (user decision, 2026-11-02).
- `e2e/compare.mjs` becomes the prototype-view check: open Prototype, the frame shows the raw
  prototype, closing returns to the app; component order and shared `/assets` are checked between
  the app page and the prototype frame. Rename to `e2e/prototype.mjs`, update `package.json`.
- Docs: `SPEC/WORKFLOW.md` "Running preview mode", `HANDOVER.md` 1, `CONTEXT.md` changelog,
  and the `feature` skill step 6 (with its `.gg/skills` mirror — `check-skills.sh` enforces it).

## Acceptance tests

- `views/layout.rs`: the preview bar offers `data-preview-action="prototype"` and
  `data-preview-action="inspect"`, contains `id="preview-prototype"`, and contains no
  `preview-compare` / `preview-implemented` markup.
- `preview/mod.rs`: the prototype panel's `src` is `/__preview/prototype/<view>` for a named view.
- `routes/mod.rs`: `?__preview_frame=1` no longer changes rendering (`is_frame` gone with its test,
  or the test is removed with a comment saying why).
- `npm run check` passes against the rebuilt preview container.

## Outcome (2026-11-02)

- Bar: **Prototype** / **Inspect**. Prototype toggles `#preview-prototype-panel`, which iframes
  `/__preview/prototype/<view>?<ts>` so every visit re-reads the file; while open the button carries
  `aria-pressed="true"` and is darkened by `aria-pressed:bg-brut-canvas aria-pressed:text-brut-secondary`.
  Closed/open is the `hidden` class on the panel only - the `fixed` class beats the `[hidden]`
  attribute, and `aria-expanded="false"` still matches an `aria-expanded:*` variant - so
  `syncPrototype()` derives `aria-pressed` from `classList` (the single source of truth). Compare, `#preview-implemented`, `?__preview_frame=1`, `FRAME_PARAM`, `is_frame` and
  `base_layout_with_chrome` are gone; `home_handler` renders the page unconditionally.
- Tests: `preview_bar_switches_to_the_prototype_and_offers_inspect` (asserts the two buttons and that
  Compare markup is absent), `every_page_keeps_its_review_bar` replaces the frame-flag test.
- `e2e/compare.mjs` → `e2e/prototype.mjs` (`npm run prototype`), 7 checks, including the darkened
  pressed state and the toggle back.
- Docs updated: WORKFLOW, HANDOVER, AGENTS, ISSUES, e2e/README, `feature` and `apply-comments`
  skills (both mirrors).
- Verified: fmt clean, clippy `--all-features` clean, `cargo test -p server` 9+2+3, with `preview`
  27+2+3; `./scripts/dev-stack.sh --build` then `npm run check` 12/12 and 7/7; `check-skills.sh` ok.

## Follow-up: the review shell (2026-11-02)

By the owner's direction the bar became a wrapper: it renders the page in one frame of its own with
Desktop/Tablet/Mobile presets, and the page document lost all review chrome. Details in the plan's
"Architecture change"; browser checks are `e2e/prototype.mjs` (17 records).
