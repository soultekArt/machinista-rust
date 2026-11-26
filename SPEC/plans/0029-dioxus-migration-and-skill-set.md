# Plan 0029 - Dioxus migration, htmx removal and the agent-neutral skill set

Status: done (phases A and B 2026-11-16; phase C superseded, phase D done 2026-11-25)
Date: 2026-11-16
Source: `FEATURE.md` and the grill session of 2026-11-16 (decisions below).
ADRs: `SPEC/adr/0004-dioxus-fullstack-replaces-maud-htmx.md`, `SPEC/adr/0005-agent-neutral-skill-folder.md`.

## Goal

Turn the template into a V1 workflow in which a developer runs `init-app`, then can prototype,
implement, review, comment, apply comments, add a feature and close a run, with any agent, on a stack
that uses rust-ui components and Tailwind v4, with no htmx.

## Decisions taken

1. **Framework.** Dioxus 0.7 fullstack replaces Axum + Maud as the view layer. rust-ui is a Dioxus
   registry (its repo's README says "Dioxus"; the leptos line is a submodule), so its components are
   copied into `crates/` as Dioxus RSX. Dioxus runs on Axum; plain Axum handlers remain only for what
   Dioxus does not serve (see ADR 0004).
2. **Routing and server functions.** All pages are Dioxus routes. The subscribe form and the
   comment loop call Dioxus server functions. No hand-written Axum router except what ADR 0004 lists.
3. **Review shell.** The Prototype button, the Inspect sidebar, presets and comment list are Dioxus
   components behind the `preview` feature. The Inspect picker stays a small vanilla JS file injected
   into each frame, because it must hover over arbitrary markup.
4. **htmx is removed.** No script, no `hx-*` attribute, no fragment-vs-full-page branch. Navigation
   is Dioxus routing; the subscribe form is a server function with a reactive signal for its states.
5. **Tailwind v4 compiled by the Tailwind CLI** from one `tailwind.css` with the `@theme` tokens. The
   prototype and the app both link the built CSS, so they share one set of tokens and classes.
   The browser CDN is dropped.
6. **PocketBase stays** as persistence and auth. The comment schema and migrations do not change.
7. **Demo** is an Event RSVP page (public event details, an RSVP form saved to PocketBase, an
   attendee count), dark minimal aesthetic, reconciled through `init-app` from a demo FEATURE.md.
8. **Commits** are made per phase, each approved first. `close-run` makes the final commit of a run.
9. **Spec deviations** are fixed inside this migration and each one recorded in DESIGN.md (WORKFLOW
   rule 7), not silently changed.
10. **Skills.** Kept from the vendored set: `to-tickets`, `tdd`, `implement-spec`, `grill-with-docs`,
    `domain-modeling`, `to-spec`, `code-review`. Installed fresh: `design-taste-frontend`
    (`github.com/Leonxlnx/taste-skill`). Stripped: the rest of `mattpocock/`, which is removed from the
    tree. New project skills: `init-app`, `prototype`, `implement`, `apply-comments`, `add-feature`,
    `resume-run`, `close-run`. Replaced (removed): `feature`, `spec-feature`, `review-change`.
11. **Location.** One agent-neutral folder, `.agents/skills/` (ADR 0005). `.claude/` and `.gg/` are
    removed or made symlinks to it, never copies.

## Drift from the original template specs

Reported before fixing, as FEATURE.md asked. Each is resolved in the phase named.

| # | Spec says | Implementation does | Resolution |
| --- | --- | --- | --- |
| D1 | `WORKFLOW.md`, `CONTEXT.md`: "Rust + HTMX" | htmx 2.0.4 from unpkg; `hx-boost` nav; `hx-post` subscribe | Phase B: htmx removed (decision 4); CONTEXT updated |
| D2 | `DESIGN.md` §4: prototype is "HTMX and Tailwind from CDN" | Prototype and app both use the browser Tailwind CDN | Phase B: built Tailwind CSS (decision 5) |
| D3 | `DESIGN.md` §6: `hx-boost`, `hx-target`, fragments only after first load | Same, with `is_htmx` branching in `routes/mod.rs` | Phase B: rewritten as Dioxus routes; §6 replaced |
| D4 | `WORKFLOW.md` rule 3: `cargo clippy`, `cargo test` on Axum routes | Tests are Axum route tests | Phase B: tests move to Dioxus server functions and components |
| D5 | `ADR 0003`: "Rust views in `crates/server/src/views` translate HTML class for class" | Same; Maud markup mirrors the prototype | Phase B: views become rust-ui RSX; ADR 0003 still holds (the prototype stays the visual source) |
| D6 | `SPEC/tickets/0023` (todo) targets the Maud preview shell | Shell is Maud + `inspect.js` | Phase B: ticket 0023 is re-scoped to Dioxus; its outcome is recorded when done |
| D7 | `CONTEXT.md` "Skills" and `WORKFLOW.md` "Skills" tables list `init-app`, `spec-feature`, `feature`, `review-change` | Same set, mirrored in `.claude` and `.gg` | Phase A: table rewritten for the new set (decision 10, 11) |

## Phases

Each phase ends with a commit after the user approves it.

- **Phase A - skills.** Install `design-taste-frontend`. Move the kept skills to `.agents/skills/`.
  Write the seven project skills. Update `AGENTS.md`, `WORKFLOW.md` (skills table), `CONTEXT.md`,
  `scripts/check-skills.sh`. Remove `.claude/skills` and `.gg/skills` as copies.
- **Phase B - Dioxus migration.** Replace Axum + Maud with Dioxus 0.7 fullstack. Port the rust-ui
  components the home and about pages use. Keep PocketBase. Remove htmx. Build Tailwind v4 from
  `tailwind.css`. Rebuild the review shell as Dioxus components with the injected picker. Re-scope
  ticket 0023. Re-run the gates in `WORKFLOW.md` rule 3 against the Dioxus code.
- **Phase C - demo run.** Write the demo FEATURE.md (Event RSVP). Run `init-app`, then the
  prototype with `design-taste-frontend`, `implement` (backend), review, comments, `apply-comments`,
  `add-feature`, `resume-run` check, `close-run`.
- **Phase D - handover.** Update `README.md`, `HANDOVER.md`, `SPEC/issues.md`, and state what the
  next agent must adjust.

## Risks

- **Dioxus preview compile-time split.** ADR 0001 (preview is a cargo feature) must hold in Dioxus;
  the prod binary still must refuse `APP_MODE=preview`. Checked by the split test.
- **Tailwind classes from rust-ui.** rust-ui targets Tailwind v4 with the same `@theme` syntax as
  the current CDN CSS, so tokens transfer, but rust-ui class names may not match the `brut-*` tokens.
  Tokens stay the source; rust-ui components get the `brut-*` classes.
- **design-taste-frontend is new** to the repo. It is installed, read, and its output is checked
  against DESIGN.md before it is used.
- **Scale.** This is a large change. Each phase is committed separately so a failed phase can be
  reverted without losing the others.

## Acceptance tests

- Phase A: `./scripts/check-skills.sh` and `./scripts/check-toolchain.sh` exit 0 against `.agents/skills`;
  `.claude/skills` and `.gg/skills` are symlinks; every kept skill loads by `cat`; `design-taste-frontend`
  is present with its LICENSE. htmx removal is phase B (the code and the prototype HTML still use it
  until then), so no htmx check belongs here.
- Phase B: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test -p server`, `cargo test -p server --features preview` all pass; `npm run check` passes
  against the Dioxus preview stack; a prod build refuses `APP_MODE=preview`.
- Phase C: the demo run reaches `close-run` with a commit; `add-feature` produces tickets for a
  second feature; `resume-run` reports the state of the run.

## Outcome

- **Phase A - done** (`438a150`): one `.agents/skills` folder with symlinks, the seven lifecycle
  skills, `design-taste-frontend` vendored, the mattpocock bucket stripped to the seven kept skills.
- **Phase B - done** (`58d50de`, `4f91e4d`, `0370a7c`, `5e27b41`): Dioxus 0.7.10 fullstack replaces
  Axum + Maud + htmx; rust-ui `Button` vendored at `95798e6`; Tailwind v4 compiled into
  `SPEC/assets/tailwind.css` for prototype and app; review shell and comment store ported; PWA
  registration and precache kept; gates and e2e repointed. Verified: `cargo test -p web` in both
  modes, `cargo clippy --all-features -D warnings`, `npm run css:check`, `npm run check` 39/39
  (12 app + 27 shell), and a prod build that exits 2 on `APP_MODE=preview` with review routes 404.
- **Phase C - pending**: the demo run (Event RSVP).
- **Phase D - pending**: handover.

Drift resolutions: D1 and D3 by removing htmx and Maud (ADR 0004); D2 by the built stylesheet in
both prototype and app; D4 by the new gate commands; D5 by views moving to `crates/web` with the
prototype still the visual source; D6 deferred until the ticket is picked up; D7 done in phase A.

## Outcome amendment (2026-11-25)

- **Phase C - superseded.** The Event RSVP demo run was not used. The Soultek home run (plan 0030,
  tickets 0031-0054) and the content-editing run (plan 0055, tickets 0056-0095) exercised the same
  lifecycle on the real application: prototype review, Dioxus implementation, PocketBase writes,
  content editing and repeated comment rounds. The `add-feature` and `resume-run` checks are
  covered by those runs and by `SPEC/plans/0097`.
- **Phase D - done.** The handover is the current `README.md`/`CONTEXT.md`/`SPEC/issues.md`; the
  historical 2026-11-02 handover is `SPEC/setup/HANDOVER.md`, and the setup phase's artefacts are
  in `SPEC/setup/`. No root `HANDOVER.md` remains.

Keeping the original phase bullets above as the plan's history; this amendment is the current
status.
