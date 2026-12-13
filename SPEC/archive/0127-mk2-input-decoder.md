# 0127 - MK2 input report decoder

Status: done
Phase: implement
Blocked by: 0125
Blocks: 0133
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

Decode the Maschine MK2 `0x01` input report into `ControlEvent`s, matching the original exactly.

- 25-byte report, id `0x01`.
- Buttons: bytes 1..7, 48 bits little-endian, fixed `BUTTONS` order; emit edges only, not repeats.
- Master encoder: byte 8 low nibble, `0..15`, modulo 16.
- Knobs: bytes 9..24, eight little-endian `u16`, modulo 1000.
- First frame is a baseline: no button/encoder events; later deltas are `(value - old + m/2) % m - m/2`
  and a half-wrap (`abs(delta) == m/2`) is ignored.
- Invalid length, report id, nibble greater than 15 or a counter greater than 999 yields no events
  (never a panic).
- Constants cite `app/mk2_protocol.py` (`ButtonsDecoder`, `BUTTONS`) and
  `src/controller/maschine_mk2.cpp`.

## Acceptance tests

- Golden tests replay the `0x01` fixtures from 0125 and assert the exact event sequence (button
  name/state, encoder index/delta) in order.
- A baseline frame emits nothing; a repeated frame emits nothing; a press/release pair emits two
  edges.
- Delta tests cover forward, backward, wrap at 16 and 1000, and the ignored half-wrap.
- Malformed reports (short, wrong id, invalid nibble/counter) emit nothing.
- `proptest` or a table test covers arbitrary byte arrays without panic.
- Tests name the original file and line for each constant.

## Outcome

Implemented 2026-12-07. `crates/machinista-controller/src/mk2/input.rs`: 25-byte `0x01`, 48 named
buttons as edges, master nibble (mod 16) and eight knobs (mod 1000), half-wrap dropped, malformed
reports rejected without touching state. Tests: `tests/mk2_input.rs` replays
`fixtures/mk2/input-0x01.json` exactly, plus baseline/repeat, press/release, forward/backward/wrap,
half-wrap, malformed and a 1,000-report table test. Constants cite `app/mk2_protocol.py:59` and
`src/controller/maschine_mk2.cpp:17`.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
