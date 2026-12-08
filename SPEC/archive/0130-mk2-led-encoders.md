# 0130 - MK2 LED encoders

Status: done
Phase: implement
Blocked by: 0125
Blocks: 0133
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/probe.html`
Comments: none

## Scope

Encode the three MK2 LED reports from named logical lights, never from raw report bytes.

- Button LEDs: report `0x82`, 32 bytes; bytes 1..31 map to `LED_BUTTONS`, values 0..127.
- Group/transport LEDs: report `0x81`, 57 bytes; eight groups x RGB duplicated at 1..48, transport
  at 49..56.
- Pad LEDs: report `0x80`, 49 bytes; 16 pads x RGB in `PAD_SLOTS` order, values 0..127.
- `LedState` exposes named buttons, groups (A-H), transport and pads; invalid colour lengths and
  out-of-range values are rejected at the type boundary.
- The probe LED test pattern walks every named light once; no flicker storm.
- Constants cite `app/mk2_protocol.py:led_reports`, `app/leds.py` and the hardware map.

## Acceptance tests

- Golden test: a known `LedState` produces byte-exact `0x82`, `0x81` and `0x80` reports from 0125.
- Name mapping is pinned for all 31 button LEDs, eight groups, the transport lights and all 16
  pads; a wrong slot fails loudly.
- RGB values are clamped/rejected at 0..127; a short/long colour is an error, not a panic.
- The test pattern is deterministic and covers every light exactly once.
- The LED legend in `probe-mk2-leds` names the same lights as the encoder.

## Outcome

Implemented 2026-12-07. `mk2/leds.rs`: named `LedState` with 31 button lights, 8 group colours, 8
transport lights and 16 pads in physical slot order; `0x82`/`0x81`/`0x80` reports, values 0-127,
unknown names and out-of-range values rejected at the boundary. `test_pattern()` returns one state
per light (63). Tests: `tests/mk2_leds.rs` matches `fixtures/mk2/leds.json` byte-for-byte and pins
every mapping, the duplicated group colour and the walk coverage.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
