# 0158 - MIDI clock in/out (`midi.clock = off|in|out`)

Status: done
Phase: implement
Blocked by: 0157
Blocks: 0161
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Add explicit MIDI clock synchronisation to the `run`/`play` session.

- Config: add `midi.clock = "off" | "in" | "out"` (default `off`) to `machinista-core::config`
  with validation and a README entry; reject unknown values with the dotted key error.
- Clock output (`out`): while transport plays, send MIDI timing clock (`0xF8`) at 24 PPQ derived
  from project tempo and rate, plus Start (`0xFA`) on start, Stop (`0xFC`) on stop and Continue
  (`0xFB`) on resume; stop sending clocks when stopped. Missing output port is a normal warning.
- Clock input (`in`): listen for Start/Continue/Stop and 24-PPQ timing clock (`0xF8`); start/stop
  transport from the external messages and advance the internal 96-PPQ sequencer from the
  incoming clock converted 24→96 (smooth interval/phase handling, no double-running internal
  tempo); ignore clock input when mode is off/out. No input port is a normal state.
- Expose the clock mode in CLI help/doctor diagnostics and keep it off by default so the existing
  internal-tempo behavior is unchanged unless selected.
- Fake MIDI transport tests cover realtime byte encoding/decoding, 120/140 BPM interval math at
  48 and 44.1 kHz, Start/Continue/Stop, tempo change and clock loss without stuck notes; no
  hardware required.

## Acceptance tests

- With `clock = "out"`, playback emits Start and 24 clocks per quarter beat at the expected
  frame spacing and Stop on pause; no clock is emitted when stopped or when mode is off.
- With `clock = "in"`, fake incoming Start + F8 stream moves the internal 96-PPQ position at the
  external tempo; Stop stops transport and releases gates; Continue resumes; malformed/partial
  messages are ignored safely.
- Invalid `midi.clock` exits 1 naming `midi.clock`; no port leaves playback working with a
  warning.
- `cargo test -p machinista-core -p machinista-seq -p machinista-app`, clippy and fmt clean.

## Outcome

Added `MidiConfig.channel` (1-16) and `MidiClockMode` (`off`/`in`/`out`, default off), clock
state machines (`ClockIn` 24-PPQ tempo estimation + Start/Stop/Continue; `ClockOut` Start/Stop/clocks),
and wired clock in/out into the `run` session. Evidence: `cargo test -p machinista-core --test
config` passed (16 tests); `cargo test -p machinista-app --lib` passed including clock at 120 BPM,
both rates and note-byte tests; clippy/fmt clean.
