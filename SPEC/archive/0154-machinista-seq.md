# 0154 - `machinista-seq`: 96-PPQ timing, groove and plan compiler

Status: done
Phase: implement
Blocked by: 0150
Blocks: 0155
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Create `crates/machinista-seq`, the independent timing and sequence-planning crate.

- Timing: internal resolution 96 PPQ, base 24, rate table and defaults from `app/timing.py`,
  grid/quantize/swing/count-in settings and validation matching `validate_timing`; tempo 40-240.
- Groove: hierarchical project/group/pad groove from `app/groove.py` (amount, cycle, inversion)
  with `shifted` tick computation and validation.
- Sequence compiler: compile a `Project` and transport mode into an immutable `SequencePlan`.
  Support scene/song mode (active scene per group, or ordered `song` scenes with scene lengths)
  and clip-arrangement mode (`arrangement.mode == "CLIPS"`, clip windows, offsets, starts and
  lengths); patterns and `events`/`extra_events`, note/velocity/probability/length, poly/chord
  voices as separate gates, pad/group mute and solo, and metronome/count-in clicks. Group/pad
  mute/solo and clip windows are applied on the control thread.
- MIDI clock conversion helper: convert 24-PPQ MIDI clock to 96-PPQ internal tick spacing and back
  (tempo/rate math), with tests for 120/140 BPM at 48 kHz and 44.1 kHz.
- The crate depends on `machinista-core` only; add it to the workspace and extend the
  `machinista-testkit` boundary guard so it cannot depend on `web`/`shared` or audio/host crates.
- Golden tests/fixtures: add timing/groove planned-position fixtures generated from the oracle's
  `app/timing.py`/`app/groove.py`; unit tests cover pattern lengths, extra events, probability
  bounds, clip window/offset arithmetic, scene/song expansion and metronome clicks.

## Acceptance tests

- Timing/groove positions match the oracle fixtures for sample ticks, swing and groove settings.
- Compiling the rich project fixture yields the expected lane/event counts, active clip windows,
  offsets and muted events in scene/song and clip modes; clip overlaps/ranges are rejected.
- 24↔96 PPQ clock conversion tests pass for at least 120 and 140 BPM at 48 and 44.1 kHz.
- No allocation or I/O is needed by the compiled plan accessors; boundary tests pass for the new
  crate.
- `cargo test -p machinista-seq -p machinista-testkit`, clippy and fmt clean.

## Outcome

Added workspace crate `machinista-seq` with 96-PPQ constants/rates, timing/groove helpers
matching oracle fixtures (`fixtures/seq/timing-groove.json`), scene/song/clip plan compiler with
events/extra events, mute/solo, poly/chord voices, metronome/count-in metadata and 24↔96 PPQ clock
conversion; dependency boundary extended. Evidence: `cargo test -p machinista-seq` passed (5
tests); `cargo test -p machinista-testkit --test boundary` passed; clippy/fmt clean.
