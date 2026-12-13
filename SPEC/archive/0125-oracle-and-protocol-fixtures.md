# 0125 - Oracle build and protocol fixture capture

Status: done
Phase: implement
Blocked by: 0124
Blocks: 0127, 0128, 0129, 0130, 0131
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

Build the original Machinista app and native tools as the oracle, then capture the protocol bytes
the Rust port must match. The original checkout at `/home/riban/Apps/machinista` is read-only: no
edits, no commits, no writes into its tree.

- Record the exact commands, versions and outputs for `cmake -S . -B build -G Ninja`,
  `cmake --build build`, `ctest`, `python3 -m unittest discover`, and the `build/mk2_monitor` /
  `tools/mk2_sim.py` tools in `docs/oracle.md`.
- Capture fixtures under `fixtures/`:
  - **MK2:** one `0x01` input report set (buttons, master encoder, knobs), one `0x20` pad report set
    (light, normal, release, retrigger), LED reports for a known state, and `0xe0`/`0xe1` display
    frames for the test card.
  - **MK3:** one `0x01` input report set, one `0x02` pad set, `0x80`/`0x81` LED reports and a
    `0x84` full-frame packet for a fixed 480x272 image.
  - A replay session in the simulator's JSON event shape
    (`{elapsed_ns, kind, raw_control, name, value, monotonic_ns}`) with no personal data.
- Cite the original file and line for every captured constant in `fixtures/README.md`.
- Create `docs/hardware-test-log.md` from FEATURE.md section 11.2, with rows for enumerate,
  displays, controls, LEDs, MIDI, audio (deferred), project (deferred), soak, fixtures and oracle.
- Cross-check the capture with `captures/maschine-mk2-hardware-map.json`; note any disagreement
  instead of "fixing" the fixture.

## Acceptance tests

- `docs/oracle.md` lets a fresh machine build and run the original tools; the commands are exact.
- Every fixture file is small (no sample audio, no personal paths), committed and described in
  `fixtures/README.md` with its source file/line.
- The MK2 report captures cover report ids `0x01`, `0x20`, `0x80`, `0x81`, `0x82`, `0xe0`, `0xe1`.
- The MK3 captures cover `0x01`, `0x02`, `0x80`, `0x81`, `0x84`.
- `git -C /home/riban/Apps/machinista status --short` is unchanged by the capture work.
- `docs/hardware-test-log.md` exists with every step and an explicit `deferred` reason where the
  hardware is not available.

## Outcome

Implemented 2026-12-07 (off-device; the MK2 hardware rows stay deferred).

- `docs/oracle.md`: prerequisites, pinned versions, the canonical in-tree build commands plus the
  out-of-tree build used for the read-only verification, CTest and Python results, the three
  protocol tools, the fixture command and the oracle's pre-existing dirty state.
- Oracle evidence: configure 0.8 s, build `[60/60]`, CTest `100% tests passed ... out of 22` in
  10.02 s, `Ran 1573 tests ... failures=6, skipped=13` (the six are LV2 tests that need optional
  LV2 fixtures and a metadata scanner; no MK2/MK3 protocol test failed).
- `fixtures/`: `mk2/` (`input-0x01`, `pads-0x20`, `replay-session`, `leds`, `display-testcard`,
  `hardware-map-check`) and `mk3/` (`input-0x01`, `pads-0x02`, `leds`, `frame-0x84`), with
  `fixtures/README.md` citing the source file and line for every constant and
  `fixtures/generate.py` to regenerate them. Every file is small (the largest is 41 KB).
- MK2 decode expectations come from `build/mk2_monitor --replay`; MK3 from
  `app.mk3_protocol.Decoder`; the hardware map cross-check agrees (display geometry/ids/length,
  48-button order, 39 LED order split by report id, 16 pads) and records `disagreements: []`.
- `docs/hardware-test-log.md` holds all ten FEATURE.md 11.2 steps; rows 1-8 are `deferred` with
  the blocking ticket or milestone, row 9 is a synthetic off-device session, row 10 is the oracle
  build.
- `git -C /home/riban/Apps/machinista status --short` is unchanged (11 entries, the same
  pre-existing modifications and untracked files as before the capture).

## Review

Developer confirmed on 2026-12-07 when invoking `implement`; accepted as done.
