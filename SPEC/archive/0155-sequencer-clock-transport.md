# 0155 - Sample-accurate sequencer clock and transport in the audio callback

Status: done
Phase: implement
Blocked by: 0153, 0154
Blocks: 0156, 0157
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Run compiled sequence plans sample-accurately in the audio callback and expose transport.

- Audio-side `SequenceClock`: fixed-capacity event heap (no allocation), tick accumulator derived
  from tempo/rate, event gates emitted at the exact frame within a 256-frame block, note releases
  at each event's length, probability using a deterministic PRNG, count-in and metronome clicks,
  overflow telemetry, and stop/panic releasing all gates. Support 48 kHz and 44.1 kHz and blocks
  crossing event boundaries.
- Plan handoff: control thread publishes an immutable `Arc<SequencePlan>` through a bounded SPSC
  ring; the audio thread swaps it in and sends the replaced plan back over a retire ring so the
  callback never drops the last reference, frees memory, locks or logs. Keep plan identity/lane
  remapping so a live edit releases old gates correctly.
- Transport commands over the existing command ring: Play, Stop, Restart, Seek/position, tempo,
  metronome/count-in switches; status back to the control thread by atomics/telemetry (tick,
  bar/beat or scene position, playing, count-in, overflow). Panic remains Shift+MUTE/Ctrl-C.
- Offline tests call the same render function: planned events land on the expected frame at 48 and
  44.1 kHz, releases gate correctly, probability is deterministic under the test seed, and the
  real-time guard proves no allocation/drop on the audio thread over a long render.

## Acceptance tests

- Offline render of a two-lane, 96-PPQ plan at 120/140 BPM places note-ons/releases at the exact
  expected frames at both sample rates, including events straddling 256-frame blocks.
- Start/stop/restart/seek and count-in behave as specified; stop releases held notes; metronome
  clicks occur at the expected beats.
- Plan replacement retires old gates safely and never drops or frees the last `Arc` on the audio
  thread (guard/telemetry test).
- Overflow latches telemetry instead of growing memory; no allocation/lock/I/O in callback.
- `cargo test -p machinista-seq -p machinista-audio`, clippy and fmt clean.

## Outcome

Added fixed-capacity audio-side `SequencePlayer` with sample-accurate event/gate scheduling,
deterministic probability, count-in/metronome click synth, transport commands
Play/Stop/Restart/Seek/SetTempo/SetMetronome, status atomics, bounded plan swap + retire ring and
MIDI note output ring. Evidence: `cargo test -p machinista-audio` passed (including 4 sequencer
tests at 48 kHz and 44.1 kHz and the allocation-free render guard); clippy/fmt clean.
