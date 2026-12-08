# 0131 - MK3 protocol and frame encoder

Status: done
Phase: implement
Blocked by: 0125, 0122
Blocks: 0134
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Implement the MK3 protocol in Rust and pin it with golden tests. No hardware claim.

- Input `0x01`, 42 bytes: buttons are 10 little-endian bytes at 1..10 in `BUTTON_BITS` order;
  encoders are byte 11 low nibble plus eight `u16` at 12..27, modulo 16/1000; touch strip is `u16`
  at offset 30, 0..1024; three pedals are `u16` at offset 36.
- Pads `0x02`, 64 bytes: 3-byte entries `(raw, kind/value-high, value-low)`, raw channel 0..15, the
  same physical slot tuple; emit contact/on/off/pressure events with the original scaling.
- LEDs `0x80` + `0x81`: 103 values, 0..127.
- Display `0x84`: 8-byte header + `u16 x,y,w,h` + data + trailer; 480x272 RGB565; full-frame
  fallback only. Frame encoder/compression matches `src/mk3_frame_encoder.cpp` and
  `app/mk3_pixels.py`; rectangle framing stays disabled until physically verified.
- Display settings `0xf8`/`0xf9`, same read-modify-write contract as MK2.
- The probe test card is the fixed image for golden frames.

## Acceptance tests

- Golden tests for `0x01`, `0x02`, `0x80`, `0x81` and `0x84` bytes from 0125, including the
  strip/pedal offsets and the encoder wrap rules.
- A fixed 480x272 test card encodes to the same full-frame packet as the original encoder; the
  header/trailer and packet length are asserted.
- RGB565 conversion is pinned for known colours; the palette roles in DESIGN.md section 2 are the
  only colours.
- Invalid lengths/ids/channels/colours are ignored or rejected without panic.
- No test or doc claims MK3 hardware validation; `probe mk3` is implemented in 0134.

## Outcome

Implemented 2026-12-07. `mk3/input.rs` (42-byte `0x01`: 10 button bytes, master/knobs, strip at 30,
pedals at 36; 64-byte `0x02` pads with contact/on/off/pressure scaling and optional idle pressure),
`mk3/leds.rs` (103 values split 62/41), `mk3/display.rs` (RGB565, the oracle run encoder, full-frame
`0x84` header/trailer), `mk3/settings.rs` (F8/F9 with 480x272 geometry) and `mk3/theme.rs` (the
`current` palette). Tests: `tests/mk3_protocol.rs` replays all four MK3 fixtures and matches the
golden frame packet and pixel length; palette RGB565 pairs are pinned. No test or doc claims MK3
hardware validation.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
