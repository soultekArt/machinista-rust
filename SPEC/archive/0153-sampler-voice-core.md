# 0153 - 16-pad sampler voice core

Status: done
Phase: implement
Blocked by: 0150
Blocks: 0155
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Turn the Milestone 1 one-sample pad-1 renderer in `machinista-audio` into a 16-pad sampler for a
loaded project, keeping the audio callback real-time safe.

- Control-thread loading: resolve and decode all project pad samples/zones with `hound`,
  resample with `rubato` where the source rate differs, precompute pitch ratios/loop points on the
  control thread, and preload immutable buffers before the stream opens. Cache decoded buffers by
  path + mtime + size; a missing/unreadable sample is a clear warning and the pad is skipped, not
  a panic.
- Renderer: 16 pad slots with layered zones selected by key/velocity ranges, start/end trim,
  forward loop with `loop_start`/`loop_end`/`xfade`, tune/root pitch, pad and zone gain/pan,
  polyphony per pad (including one-voice/legato handling), ONESHOT/AHD/ADSR attack/decay/sustain/
  release envelopes, zone attack/decay, and velocity scaling matching the original pad pressure
  curve and `vel_volume`.
- Commands over the existing `rtrb` ring: NoteOn `{slot, velocity, note/key}` and NoteOff for all
  16 slots plus Panic; no allocation, locks, logging, file or USB I/O in the callback. Keep the
  440 Hz tone and existing `probe audio`/pad-1 paths working.
- The per-pad filter, drive, sample-rate/bit-depth, LFO, mod-envelope and wheel fields remain in
  the model and are preserved/ignored by this renderer; their DSP is Milestone 3.
- Offline tests render zones, velocity layers, trim, loop points, tune/root, gain/pan, polyphony
  and envelopes; add a golden comparison for a synthetic project sample against the original C++
  offline oracle where available, and keep the real-time allocation guard covering the new paths
  at 48 kHz and 44.1 kHz.

## Acceptance tests

- A project with two zones, velocity splits, loop and tuning renders each expected region and
  pitch/velocity change in offline tests; NoteOff releases according to the envelope.
- The 16-pad renderer never allocates in the callback (existing guard extended); no panic with
  missing sample, empty zone, zero-length sample or out-of-range note/velocity.
- 48 kHz and 44.1 kHz offline renders are stable and match expected duration/peak/frequency;
  original-engine golden comparison is recorded when the oracle is present.
- `cargo test -p machinista-audio -p machinista-testkit`, clippy and fmt clean; native crates do
  not depend on `web`/`shared`.

## Outcome

Added `machinista-audio::sampler` project preload (all groups/pads/zones, missing warnings) and
extended the renderer to 16+ pad slots with zones, key/velocity ranges, trim, loops/xfade,
tuning/root, gain/pan, polyphony, ONESHOT/AHD/ADSR envelopes and velocity curves; extended WAV
decoding to 8/16/24/32-bit PCM and 32-bit float. Legacy pad-1 API still passes. Evidence:
`cargo test -p machinista-audio` passed (25 unit + 3 import + 2 realtime + 3 sampler_profile +
4 sequencer tests); allocation guard passed; clippy/fmt clean.
