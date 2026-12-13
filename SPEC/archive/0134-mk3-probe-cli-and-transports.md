# 0134 - MK3 probe CLI and transports

Status: done
Phase: implement
Blocked by: 0131, 0132, 0122
Blocks: 0136
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Make the MK3 code path selectable and honestly limited: it compiles, runs, and fails with a clear
"No MK3 found" when no unit is attached. It must not claim hardware support.

- `machinista probe mk3 --info`: USB id (`17cc:1600` or `17cc:1820`), hidraw node, display interface
  (5 for MK3, 6 for Plus), report ids/lengths, open status.
- `machinista probe mk3 --frames`: send the 480x272 test card as full-frame `0x84` packets over
  libusb bulk endpoint 4 on interface 5/6; input and LEDs stay on hidraw.
- One driver owns both transports; never claim the audio/MIDI/DFU interfaces.
- `rusb` for the display bulk transfer, `hidapi`/`nix` for input/LEDs. The bulk write is
  latest-wins and off the input path.
- On absence: exit 2 with a clear message; no panic, no infinite loop.
- The test card and palette come from `probe-mk3-left`/`probe-mk3-right` and
  `probe-mk3-palette`.

## Acceptance tests

- `probe mk3 --info` with no unit exits 2 and prints "no MK3 found" with the supported ids.
- A fake transport test sends the golden full-frame packet for the test card and asserts the
  header, trailer, endpoint and interface.
- `probe mk3 --frames` is gated behind a real device; the hardware log marks it `deferred` with the
  reason "no MK3 unit".
- Input/LED hidraw and display libusb are separate in the code and in the tests.
- No test, doc or release note claims MK3 hardware validation.

## Outcome

Implemented 2026-12-07. `mk3/open.rs`: hidraw discovery for `17cc:1600`/`17cc:1820` and a libusb
display transport claiming only interface 5/6 and writing full frames to bulk endpoint 4. The CLI
lists `--info` for a found unit, sends the two test-card frames with `--frames`, and exits 2 with
`no MK3 found (17cc:1600 or 17cc:1820)` without a unit. Tests: `tests/mk3_probe.rs` checks the golden
packets through a fake bulk sink, the product/interface mapping, discovery of both ids and the
no-device exit. Hardware remains deferred (no unit).

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
