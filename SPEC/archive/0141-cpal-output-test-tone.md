# 0141 - cpal output host and 440 Hz test tone

Status: done
Phase: implement
Blocked by: 0140
Blocks: 0142
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Open a real output stream and prove it with the first sound the owner can hear.

- `machinista-audio`: split the graph from the host. `Renderer::render(&mut [f32])` is a pure,
  offline-testable function with a sine phase accumulator, gain and peak metering. `StreamHost`
  opens the configured `cpal` output device, requests 48 kHz / 256 frames / stereo f32, falls back
  to the device default buffer size with a printed warning when 256 is unsupported, and reports the
  actual device, rate, format and buffer size. A stream error or missing device becomes a clear
  error (exit 3), never a panic.
- Command and telemetry seam: an `rtrb` SPSC command ring carries fixed-size commands (tone
  start/stop, gain, panic); peak and xrun counters travel back as atomics. The render function
  performs no allocation, lock, file I/O or logging.
- `machinista probe audio --tone`: open the configured device, play a gain-limited 440 Hz tone for
  2 s, print the device/rate/buffer, stop and exit 0. `--device <name>`, `--gain <db>` and
  `--info` select the device, set the gain, and report without playing. A missing device or stream
  error exits 3 with the next action.
- `machinista run` keeps its current placeholder in this ticket; 0142 wires it to the engine.

## Acceptance tests

- Offline render test: a 2 s buffer at 48 kHz contains 440 Hz energy (Goertzel/zero-crossing check)
  and not 1 kHz; peak and RMS match the configured gain; the buffer is silent after stop.
- The same render test at 44.1 kHz.
- `probe audio --tone` on this host plays 2 s and prints the actual device/rate/buffer; `--info`
  prints the same without playing; a bogus `--device` exits 3.
- A missing `cpal` host/device in a headless test exits 3 with an actionable message.
- No allocation in `Renderer::render` by inspection and the 0143 guard.
- `cargo test --workspace`, clippy and fmt clean.

## Outcome

Added the `Renderer` (sine, gain, peak, atomics) and `StreamHost`
(cpal f32 output, 48 kHz / 256 frames / stereo, fixed-buffer fallback, actionable exit-3 errors).
`probe audio --tone` plays 2 s; `--info`/`--device`/`--gain` work. Offline tests cover 48 kHz and
44.1 kHz (Goertzel), gain/peak and silence. Host smoke: 48 kHz / 2 ch / 256 frames, 418 callbacks,
0 xruns. clippy/fmt clean.
