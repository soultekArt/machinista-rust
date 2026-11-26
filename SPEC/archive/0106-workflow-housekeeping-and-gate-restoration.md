# 0106 - Workflow housekeeping and gate restoration

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
Found by: the current `./scripts/check-toolchain.sh` failure (exit 3)

## Scope

Restore the repository gate without inventing a new document home, and record the template's
actual state.

- Add `.gitkeep` to `SPEC/plans`, `SPEC/tickets`, `SPEC/archive`, `SPEC/demo/plans`,
  `SPEC/demo/tickets` and `SPEC/demo/archive`, so a fresh clone has the six directories that
  `check-skills.sh` requires and a closed run does not leave a missing `SPEC/tickets`.
- `SPEC/archive` is for numbered tickets only. Move the working-tree files
  `SPEC/archive/FEATURE.md` (the historical Soultek feature request) and `SPEC/archive/HANDOVER.md`
  (the 2026-11-02 validation handover) to one historical home (`SPEC/setup/`, beside `INIT.md`
  and the blueprint), keeping their text unedited. Update every live reference; `README.md` must
  not point at a deleted root `HANDOVER.md`.
- Refresh `SPEC/issues.md`: remove the `/about` second-page and demo-split items that no longer
  describe the tree; list the current template items as plan 0097 (or mark them resolved as the
  tickets land).
- Amend `SPEC/plans/0029-dioxus-migration-and-skill-set.md`: phase A and B are done; phase C's
  Event RSVP demo was superseded by the Soultek home and content-editing runs (record what
  replaced it); phase D's handover work is the current README/setup history, not a pending file.
  Keep the original phase text and add an Outcome amendment rather than rewriting history.
- Choose one mockup home (`SPEC/mockups/` is the documented one) and create it with `.gitkeep`;
  update `CONTEXT.md`/`README.md` if `designs/` remains the reference for the current app.
- Update `README.md`'s fresh-clone paragraph: the `.gitkeep` files now carry the empty history
  dirs, so a clone does not need to recreate them by hand.

## Acceptance tests

- `./scripts/check-toolchain.sh` and `./scripts/check-skills.sh` exit 0 from a clean checkout;
  `SPEC/archive` contains only `NNNN-*.md` files; the six history dirs exist after a clone.
- No live document links to root `HANDOVER.md`; the historical handover and feature request are
  reachable from the README/CONTEXT history section.
- `SPEC/plans/0029` says what happened to phases C and D; no reader is told the Event RSVP demo
  is still pending if it is superseded.
- `SPEC/issues.md` describes the current open items, not `/about`.
- The mockup home exists and is named consistently in `CONTEXT.md` and `README.md`.

## Outcome

Implemented 2026-11-25. `.gitkeep` files now keep the six history folders in git, so a fresh clone
has `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/` and the three `SPEC/demo/` folders.
`SPEC/archive/FEATURE.md` and `SPEC/archive/HANDOVER.md` moved unedited to
`SPEC/setup/FEATURE-2026-11-16.md` and `SPEC/setup/HANDOVER.md`; the archive is numbered tickets
only. `README.md`, `AGENTS.md`, `CONTEXT.md` and `SPEC/issues.md` point at the new history home;
`SPEC/mockups/` now exists as the documented mockup home.

Plan 0029 is marked done with an Outcome amendment: the Event RSVP phase C is superseded by the
Soultek home (0030) and content-editing (0055) runs; phase D's handover is the current docs plus the
historical `SPEC/setup/HANDOVER.md`.

Verified: `./scripts/check-skills.sh` exits 0 and `./scripts/check-toolchain.sh` exits 0.
