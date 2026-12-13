# 0128 - MK2 pad report decoder and pressure logic

Status: done
Phase: implement
Blocked by: 0125
Blocks: 0133
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

Decode the MK2 `0x20` pad report and port the pressure/release/retrigger behaviour from the
original C++.

- 65-byte report, id `0x20`; two 16-channel scans; field offset `1 + scan*32 + index*2`;
  `pressure = b0 | ((b1 & 0x0f) << 8)`, `channel = b1 >> 4`.
- Pad slot order `(12,13,14,15,8,9,10,11,4,5,6,7,0,1,2,3)`.
- Port the release delay (8 ms), retrigger guard (25 ms), peak hold and MK2 cross-talk suppression
  from `src/controller/maschine_mk2.cpp` / `mikro_mk1.cpp`; do not invent thresholds. The verified
  map has normal hits around 2511-2881 and light hits around 766-1360; sensitivity 25/100/200 maps
  to thresholds 1600/100/61.
- Emit `PadOn`, `PadPressure` and `PadOff` with the domain slot, not the raw index.
- Invalid length/id/channel is ignored; a short report never panics.

## Acceptance tests

- Golden tests replay the pad fixtures and assert the exact slot, pressure and event order.
- Slot mapping is pinned for all 16 physical pads; the two scans cannot double-report the same
  press.
- Release delay, retrigger guard, peak hold and cross-talk cases have deterministic tests with an
  injected clock.
- Sensitivity thresholds match the original mapping; a test cites `app/pad_sensitivity.py`.
- Malformed and idle reports emit nothing; a fuzz/table test covers arbitrary bytes.

## Outcome

Implemented 2026-12-07. `crates/machinista-controller/src/mk2/pads.rs`: 65-byte `0x20`, two 16-channel
scans, slot tuple, 8 ms release, 25 ms retrigger guard, 60-count contact floor, 80 ms rebound guard,
peak hold and sensitivity scaling (thresholds 1600/100/61). The oracle's Maschine MK2 decoder builds
`MikroMk1Decoder pads_{true}`, which leaves `mikro_mk2_=false`, so the chassis cross-talk/attack
qualification is exposed as `Mk2PadDecoder::with_chassis_filter()` (the Mikro MK2 variant) and the
default follows the golden bytes. Tests: `tests/mk2_pads.rs` replays `fixtures/mk2/pads-0x20.json`
exactly, plus release timing, retrigger, peak hold, cross-talk, dual-scan, sensitivity, malformed and
a 500-report table test. Constants cite `src/controller/mikro_mk1.cpp:8,20,56`.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
