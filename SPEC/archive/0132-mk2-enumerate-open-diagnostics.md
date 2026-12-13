# 0132 - MK2 enumerate, open and diagnostics

Status: done
Phase: implement
Blocked by: 0126
Blocks: 0133, 0134
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Find and open a Maschine MK2 through hidraw, with product-grade errors.

- Enumerate `/sys/class/hidraw/*/device/uevent` for `HID_ID=0003:000017CC:00001140`; resolve the
  `/dev/hidrawN` node. A device that is present but not readable is a permission error, not "not
  found".
- Open read-write and non-blocking; keep the fd for input/output/settings. Never claim the audio,
  MIDI or DFU interfaces.
- On permission failure print the exact udev rule and the `udevadm control --reload-rules` /
  `udevadm trigger` commands; exit code 2.
- On absence print a single actionable line and exit 0 for `devices`/`doctor` (a missing controller
  is a normal state).
- `machinista devices` lists the controller and its hidraw node; `machinista doctor` checks the
  udev rule, hidraw permission, ALSA/PipeWire presence and config paths, and reports each as
  `ok`, `warn` or `fail` without failing the whole command for a missing device.
- The open/poll code is behind a transport trait so tests can use a fake sysfs/fd; the real path is
  small and documented.

## Acceptance tests

- A fake sysfs tree with the MK2 uevent resolves the expected `/dev/hidrawN`; a wrong VID/PID,
  malformed uevent and a missing directory each yield a clear result.
- A permission-denied open prints the rule and reload command and exits 2; a missing device exits 0
  with "no controller".
- `devices` and `doctor` are tested against the fake tree; no panic on a machine with no controller.
- `doctor` reports config/log paths and whether PipeWire/ALSA is present without requiring either.
- The udev rule text in the error matches the rule shipped in 0137.

## Outcome

Implemented 2026-12-07. `mk2/open.rs`: sysfs/`/dev` discovery as parameters, `HID_ID` match,
present-but-unreadable reported as `PermissionDenied` (exit 2 with the exact rule and reload
commands), malformed and missing cases distinguished, `Mk2Hid` open read-write/non-blocking with
F8/F9 feature ioctls. `devices` lists the node or says no controller (exit 0); `doctor` adds
`hidraw: ok|warn|fail`, `audio:` (PipeWire/ALSA detection without requiring either) and `udev:`.
Tests: `tests/mk2_open.rs` with a fake sysfs tree (ready, wrong ids, malformed, missing,
permission) and CLI tests for ready/no-device/permission-denied.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
