# 0142 - WAV pad 1, panic and meter

Status: done
Phase: implement
Blocked by: 0141
Blocks: 0143, 0145
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Turn the test tone into a playable sampler pad, with the emergency stop the original calls "CHOKE
ALL NOTES".

- Synthetic asset: `assets/audio/pad1-440.wav`, 48 kHz, 16-bit mono, 1 s, 440 Hz sine. Extend
  `fixtures/generate.py` (or add a small committed generator) so the file is reproducible; commit
  the WAV. No personal sample and no copied project sample path.
- `machinista-audio`: `wav` decode with `hound` on the control thread (PCM 16-bit, mono or stereo,
  reject unsupported layouts with a clear error); `rubato` resample to the device rate; a preloaded
  `Arc<SampleBuffer>` set before the stream opens. No sample load or swap happens in the callback.
- Sampler: pad 1 is slot 0. A voice starts on `PadOn { slot: 0 }`, stops on `PadOff`/panic, applies
  velocity and gain, and is one-shot for the MVP. Panic stops every voice and resets the meter.
- Commands and meter: `NoteOn`, `NoteOff`, `Panic`, `SetGain` over the existing `rtrb` ring; peak
  and xrun counters back by atomics. No allocation, lock, file I/O or logging in the callback.
- `machinista probe audio` (without `--tone`): print the device, play the 2 s tone, then listen to
  the MK2; pad 1 plays the WAV and release stops it; Shift+MUTE panics; Ctrl-C stops. Without a
  controller, print the discovery hint and exit 0 after the tone. `--replay <file>` feeds the
  recorded MK2 session through the same decoder so the flow is testable without hardware.
- `machinista run`: open the audio engine and use the existing hotplug supervisor; wait for the
  MK2, map pad 1, panic on Shift+MUTE and Ctrl-C, and reconnect after a disconnect. Missing
  controller is a normal waiting state, not a crash.
- `README.md`: document `probe audio`, `run`, the panic gesture and the bundled WAV.

## Acceptance tests

- WAV decode: mono and stereo 16-bit fixtures decode to the expected frames; an unsupported layout
  or missing file is a user error naming the file.
- Resample: 44.1 kHz source to 48 kHz output has the expected frame count and preserves the 440 Hz
  peak within tolerance.
- Offline render: note on at a known frame reproduces the sample (tolerance), note off fades to
  silence, panic silences immediately, and the peak meter matches the rendered peak.
- `probe audio --replay fixtures/mk2/replay-session.json` logs the pad event and plays the WAV
  without hardware; `probe audio` with no controller exits 0 with the hint after the tone.
- `run` reconnects after a simulated disconnect (supervisor test) and exits 0 on Ctrl-C.
- No allocation/lock/file I/O in the callback; clippy and fmt clean.

## Outcome

Added `assets/audio/pad1-440.wav` (48 kHz, 16-bit mono, 1 s,
synthetic; regenerated with `make_pad_wav`), `hound` decode and `rubato` resample on the control
thread, a preloaded sample voice on slot 0, `NoteOn`/`NoteOff`/`Panic` over the ring, and Shift+MUTE
plus Ctrl-C panic. `probe audio` plays the tone then the pad; `run` uses the same loop and hotplug
supervisor; `--replay fixtures/mk2/audio-session.json` exercises pad 1 and panic without hardware.
Tests cover WAV decode, 44.1->48 resample, pad on/off, panic, velocity 0 and the CLI replay.
