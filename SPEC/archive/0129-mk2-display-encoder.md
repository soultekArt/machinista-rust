# 0129 - MK2 display encoder and test card

Status: done
Phase: implement
Blocked by: 0125, 0122
Blocks: 0133
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Render a 256x64 1-bit frame and encode it exactly as the MK2 expects, including the hardware
brightness/contrast registers.

- `DisplayFrame::Mono` for one screen; a renderer that draws the probe test card (`MACHINISTA RUST`,
  `MK2 OK`, checkerboard, LEFT/RIGHT) with the original bitmap face and no anti-aliasing.
- Pack 16,384 pixels row-major MSB-first into 2,048 bytes (the original ASCII `'0'`/`'1'` packing),
  then eight 265-byte reports with header `[report, 0, 0, chunk*8, 0, 32, 0, 8, 0]` and 256 data
  bytes; report ids `0xe0` (left) and `0xe1` (right), chunks 0..7.
- `DisplaySettings` brightness/contrast via feature reports `0xf8`/`0xf9` (11 bytes; byte 8
  brightness, byte 9 contrast), read-modify-write with `HIDIOCGFEATURE`/`HIDIOCSFEATURE`, read back
  and verify. Values 0..100.
- Skip identical frames; keep the encoder allocation-free after setup. No audio-thread work.
- Constants cite `app/mk2_protocol.py:display_reports`, `app/mk2_settings.py`,
  `src/controller/maschine_mk2.*` and the hardware map.

## Acceptance tests

- Golden test: the test card pixels produce byte-exact `0xe0`/`0xe1` reports from the 0125 fixture,
  all eight chunks in order.
- Bit packing is pinned: a one-pixel frame, a full frame and a checkerboard produce the expected
  2,048 bytes; MSB-first is asserted.
- Brightness/contrast: a fake feature interface exercises read-modify-write, preserves unknown
  bytes, clamps 0..100, rejects invalid values and fails on readback mismatch.
- A repeated frame produces no reports; a changed pixel produces the next frame.
- The test card is visually checked against `probe-mk2-left`/`probe-mk2-right` in the prototype.

## Outcome

Implemented 2026-12-07. `mk2/display.rs`: 16,384 bits packed row-major MSB first into 2,048 bytes,
eight 265-byte reports per display (`0xe0`/`0xe1`), identical-frame skipping and the probe test card
(`MACHINISTA RUST`, `MK2 OK`, checkerboard, LEFT/RIGHT) drawn with the oracle `bold7` glyphs.
`mk2/settings.rs`: F8/F9 read-modify-write, unknown bytes preserved, 0-100 validation and read-back
verification behind `FeatureReports`. Tests: `tests/mk2_display.rs` matches
`fixtures/mk2/display-testcard.json` byte-for-byte, pins bit packing, frame skipping and the settings
fake. The fixture generator and Rust share the same card layout.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
