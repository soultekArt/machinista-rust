# 0133 - MK2 probe CLI and replay transport

Status: done
Phase: implement
Blocked by: 0127, 0128, 0129, 0130, 0132, 0122
Blocks: 0136, 0137
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Ship the demoable MK2 probe: the first command the owner can run against the real device, plus a
replay path that runs without hardware.

- `machinista probe mk2 --info`: device path, USB id, report ids/lengths, open status.
- `machinista probe mk2 --displays`: the test card on both screens, brightness/contrast applied and
  read back; anything typed is reflected in the log.
- `machinista probe mk2 --controls`: log every button edge, encoder delta (correct direction),
  pad on/off/pressure and strip/pedal value exactly once per change; no stuck or duplicate edges.
- `machinista probe mk2 --leds`: walk the named button/group/pad lights once; no flicker storm.
- `ReplayTransport`: read the 0125 fixture/session (JSONL in the simulator's event shape) through
  the same driver code; `--replay <file>` selects it. The replay path needs no hidraw.
- Capture: `--capture <file>` writes the raw input stream to `fixtures/mk2/session-YYYYMMDD.jsonl`
  with no personal data.
- Ctrl-C stops the display/output threads, releases the fd and exits 0. Display writes are
  latest-wins and never block input.
- The output reproduces the probe console's event-log shape (time, kind, control, value).

## Acceptance tests

- `probe mk2 --replay fixtures/mk2/<session>.jsonl --controls` asserts the exact event stream from
  the fixture; the same test runs in CI without a controller.
- `--info` prints the report ids/lengths and exits 0 with a device, and a clear no-device message
  without one.
- `--displays` shows the test card on both screens on hardware (hardware-log row) and sends the
  golden reports in a fake transport test.
- `--leds` walks every named light once; a fake transport asserts the report sequence.
- Encoder direction and pad pressure are visible in `--controls`; repeated states are not logged.
- Ctrl-C during `--displays` leaves no thread and no open fd.
- The capture file is valid JSONL and replays to the same events.

## Outcome

Implemented 2026-12-07. `probe mk2 --info|--displays|--controls|--leds`, `--replay <file>` (recorded
session JSON or JSONL raw reports decoded through the Rust decoders), `--capture <file>` (JSONL raw
reports, no personal data), and SIGINT handling that stops the loop and prints `stopped`. `--displays`
sends the card and exits (the screens keep the last frame) so a batch of probe commands cannot
stall; `--controls`, `--soak` and `probe midi` are the loops that wait for Ctrl-C. Display writes and
the LED walk go through the `OutputTransport` trait; the test card is 16 reports and the LED walk
189. Tests: `tests/mk2_probe.rs` asserts the transcript, both replay shapes, the report
sequences and the CLI exit codes.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
