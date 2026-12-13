# 0137 - udev rule, docs and MK2 acceptance

Status: done
Phase: implement
Blocked by: 0133, 0136
Blocks: none
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

Finish the Milestone 0 install story without a package or root daemon.

- `packaging/udev/71-machinista-mk2.rules` and `71-machinista-mk3.rules`: `TAG+="uaccess"` for
  `17cc:1140`, `17cc:1600` and `17cc:1820`; no mode/group assumptions beyond `uaccess`.
- `README.md`: build, run, `devices`, `doctor`, every `probe` command, the replay path, the udev
  install/reload commands, the config/log locations, exit codes and troubleshooting (permission
  denied, no controller, no ALSA/PipeWire, stale hidraw).
- `docs/hardware-test-log.md`: the completed MK2 acceptance checklist from FEATURE.md section 11.2;
  the owner signs the date and any deferred row.
- A short `docs/architecture.md` (or a README section) describing the thread model, the display
  pipeline and the crate boundary, so the next run starts from the same contract.
- No `install.sh`, deb/rpm or AppImage in this run (Milestone 1); the docs say so.

## Acceptance tests

- The udev rule matches the ids and uses `uaccess`; `udevadm verify` (or a syntax check) passes, and
  the rule text is identical to the one printed by ticket 0132.
- Every README command runs on a machine without a controller and fails with the documented message
  and exit code (or succeeds for `devices`/`doctor`).
- The hardware log is complete for M0; audio/project rows are explicitly `deferred` to M1.
- The architecture note names the control/input/display/output/MIDI threads and the latest-wins
  display policy.
- `cargo fmt --check`, clippy, `cargo test --workspace`,
  `cargo test -p web --no-default-features --features server`, `cargo test -p web --all-features`,
  `cargo deny check`, `npm run check` and `npm run prototype` pass;
  `./scripts/check-toolchain.sh` and `./scripts/check-skills.sh` pass.
- The owner has run the MK2 acceptance procedure and signed the log.

## Outcome

Implemented 2026-12-07. `packaging/udev/71-machinista-mk2.rules` and `71-machinista-mk3.rules`
(`uaccess` only; `udevadm verify` passes), README probe/udev/troubleshooting sections and links,
`docs/architecture.md` (threads, latest-wins display, crate boundary, what this run does not ship)
and the completed hardware log with a sign-off block. A controller test asserts the shipped MK2 rule
equals `mk2::open::UDEV_RULE` and the MK3 rule carries both product ids. The owner's MK2 run and
signature remain open in `docs/hardware-test-log.md`.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
