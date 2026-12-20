# 0161 - Milestone 2 docs, hardware log, oracle read-back and acceptance evidence

Status: done
Phase: implement
Blocked by: 0152, 0157, 0158, 0159, 0160
Blocks: none
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: `SPEC/html/library.html`
Comments: none

## Scope

Close Milestone 2 with accurate documentation, oracle evidence and the acceptance record.

- `README.md`: document the new config keys (`[library] root`, `[midi] channel`, `[midi] clock`),
  library root/layout and `--root`, `run --project`, `play` (including offline mode), `presets`,
  `import-sample` formats/limits, `serve` loopback/read-only scope, packaging commands and new
  troubleshooting rows; keep setup/test commands in this one file.
- `docs/architecture.md`: add `machinista-seq` and `machinista-web` to the crate table/boundary,
  describe sampler preload/zones, the 96-PPQ plan/clock, the plan retire ring, MIDI clock modes,
  the XDG library root and the loopback read-only server (and the ADR 0012 amendment).
- `docs/oracle.md` / `fixtures/README.md`: record the new timing/groove/sequence and sample-import
  fixtures, generation commands and provenance.
- `docs/hardware-test-log.md`: add Milestone 2 rows for 16-pad sampler with velocity/zones,
  PLAY/STOP/RESTART transport, Shift+MUTE panic, external MIDI keyboard, MIDI clock in/out,
  controller hotplug during playback and the localhost read-only library; mark each pass/fail/
  deferred with the date/reason and keep the owner sign-off block; do not claim MK3 hardware.
- Extend `scripts/check-project-oracle.sh` (or add an optional companion) so a Rust-saved rich
  project is read back and validated by the original Python `validate_project` when the oracle
  checkout exists; it remains an optional manual check, not a CI dependency.
- Run and record the full gate: fmt, clippy `-D warnings`, `cargo test --workspace`, both web test
  modes, `npm run css:check`, `npm run check`, `npm run prototype`, `check-install.sh`,
  `package.sh --check`, `check-project-oracle.sh`, plus the MK2 interactive checklist and the
  original-app read-back. Record any accepted deviations in `SPEC/DESIGN.md` section 8.

## Acceptance tests

- README documents every new command/config key and the browser library's read-only/loopback
  limits; `docs/architecture.md` and fixture docs match the implementation.
- `docs/hardware-test-log.md` has a non-blank status for every Milestone 2 row, each with a reason
  when deferred; MK3 hardware remains explicitly deferred.
- `scripts/check-project-oracle.sh` validates the Rust-saved rich fixture with the original Python
  model when the oracle is present, and the recorded outcome includes that read-back.
- All acceptance commands above pass (or have a recorded host-tool note) and the outcome section
  of this ticket records the evidence; `./scripts/check-skills.sh` exits 0.

## Outcome

Documentation and acceptance evidence updated:

- `README.md` documents `machinista serve` (loopback-only, read-only routes/page), `run --project`,
  `play`/offline, `presets`, `import-sample`, the new `[library]`/`[midi]` keys, packaging commands
  and the new troubleshooting rows; `./scripts/check-library.sh` is in the test list.
- `docs/architecture.md` now describes the Milestone 2 crates (`machinista-seq`, `machinista-web`),
  sampler preload/zones, the 96-PPQ plan/compiler/real-time clock, plan retire ring, MIDI clock
  modes, XDG library root/assets and the loopback read-only server (ADR 0012).
- `docs/oracle.md` and `fixtures/README.md` record the Milestone 2 fixture generators
  (`fixtures/generate_project.py`, new `fixtures/generate_seq.py`) and provenance;
  `fixtures/play/project.json` is now produced by the generator.
- `scripts/check-project-oracle.sh` reads back both `fixtures/project/full.json` and
  `fixtures/project/rich.json` through the Rust save path and validates both with the oracle's
  `app.model.validate_project`.
- `docs/hardware-test-log.md` adds the Milestone 2 rows: the localhost read-only library passed in
  software (2026-12-19); the interactive MK2 rows (16-pad sampler, PLAY/STOP/RESTART, Shift+MUTE,
  external MIDI keyboard, MIDI clock in/out, hotplug during playback) are explicitly **deferred**
  pending the owner's hardware pass, and MK3 hardware stays deferred. No owner M2 sign-off is
  claimed.
- `CONTEXT.md` crate map updated for the current milestone.

Full gate evidence (exit codes):
- `cargo fmt --check` — 0
- `cargo clippy --workspace --all-targets --all-features -- -D warnings` — 0
- `cargo test --workspace` — 0
- `cargo test -p web --no-default-features --features server` — 0 (42/42)
- `cargo test -p web --all-features` — 0 (59/59)
- `npm run css:check` — 0
- `npm run check` — 0 (shots 12/12 + prototype 35/35)
- `npm run prototype` — 0 (35/35)
- `./scripts/check-library.sh` — 0 (14/14; screenshots in `e2e/screenshots/library-serve-*.png`)
- `./scripts/check-install.sh` — 0
- `./scripts/package.sh --check` — 0 (builders absent locally, honest skip report)
- `./scripts/check-project-oracle.sh` — 0 (full + rich valid)
- `./scripts/check-skills.sh` — 0
- `npm run lint` — 0

Note: `./scripts/dev-stack.sh --build` was rerun after the implementation pass and passed (exit 0):
`Containerfile` now builds only `--package web`, and the MK2 `ioctl` request uses `libc::Ioctl`
so the workspace also checks on musl. The rebuilt preview image is deployed on `:3001`; `npm run
check` passed (12/12 + 35/35) and `./scripts/check-library.sh` passed 14/14. The interactive MK2
Milestone 2 acceptance rows remain for the owner before any ticket is marked done.
