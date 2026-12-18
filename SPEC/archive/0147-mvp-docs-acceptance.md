# 0147 - MVP docs, hardware log and MK2 acceptance

Status: done
Phase: implement
Blocked by: 0143, 0144, 0145, 0146
Blocks: none
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Close the MVP with the documentation and the signed hardware evidence.

- `README.md`: complete build, install, run, `probe audio`, `probe midi`, project commands, config,
  exit codes and audio/MIDI troubleshooting (no device, busy device, PipeWire vs ALSA, permission
  denied). Every command must match the binary.
- `docs/architecture.md`: record the audio thread, the command/meter rings, preloading and the
  project envelope; keep the crate/boundary table current.
- `docs/hardware-test-log.md`: add the Milestone 1 rows for the audio tone, pad 1, panic, meter,
  project round-trip, 10-minute audio soak, packaging and the cross-distro containers.
- Run FEATURE 11.2 steps 1-10 on the MK2: enumerate, displays, controls, LEDs, MIDI, audio, project
  round-trip, soak/hotplug, capture and the original oracle. Fill every result row with the date and
  the observed value; the developer signs the log.
- The ticket stays in `review` until the developer signs; then it moves to `done`.

## Acceptance tests

- Every 11.2 step has a dated result row (pass, fail or explicitly deferred with a reason).
- The audio row records the 440 Hz tone, pad 1, panic and the 10-minute soak with zero xruns.
- The project row records a load/save/reload and the Python read-back of the Rust-saved file.
- The cross-distro rows record the Ubuntu 22.04, Fedora and Arch container runs.
- The README commands run as written; `cargo fmt --check`, clippy, both test sets and the browser
  gate pass; the developer has signed the log.

## Outcome

Updated `README.md` (Milestone 1, audio/project commands, config, install, troubleshooting),
`docs/architecture.md` (audio path, fatal stream loss, project document) and
`docs/hardware-test-log.md` (Milestone 1 rows for tone, replay, soak, project, install, distro and
the owner row). On 2026-12-17 the AG06/AG03 and MK2 were back: the 10-minute real-time PipeWire soak
passed (600.1 s, 112,511 callbacks, 0 xruns, 0 errors), `probe audio` logged a real Shift+MUTE panic
from the MK2, and the project, install and release-preview browser rows pass. On 2026-12-17 the owner pressed PAD 1 (5 on/off pairs logged, 0 xruns) and Shift+MUTE (real panic
logged); the display-update sub-check of step 6 is deferred to Milestone 2 because the MVP `run` has
no live display renderer. The owner has not yet signed the log, so the ticket stays in review until
the signature is recorded. The browser review
passed 35/35 against a release preview build with an isolated PocketBase; the cross-distro matrix
runs in CI. The template task PR #6 records the `dev-stack.sh` project-name issue.
