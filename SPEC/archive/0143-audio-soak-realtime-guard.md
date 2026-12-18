# 0143 - Audio soak, xrun telemetry and real-time guard

Status: done
Phase: implement
Blocked by: 0142
Blocks: 0147
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Prove the audio path survives time and measure the real-time budget instead of claiming it.

- `machinista probe audio --soak <duration>` (e.g. `30s`, `10m`): loop the tone and the pad-1 WAV,
  report the elapsed time, callback count, peak, xrun count and stream errors in one machine-readable
  summary line, and exit 0 only when there were no stream errors and no xruns after a 1 s warm-up.
- Add the counters to the `StreamHost` error callback and the renderer telemetry; a forced stream
  error is reported with the device and the next action, never a panic.
- Real-time guard: a test-only global allocator in `machinista-audio` that counts allocations on
  the marked thread; a test marks the render call and asserts zero allocations. Keep it out of
  production builds.
- Document the measured callback budget (frames, rate, duration) in `docs/architecture.md` and the
  soak procedure in `README.md`.
- Record a 10-minute soak on this host in `docs/hardware-test-log.md` (the 30-minute controller
  soak from 0136 stays separate).

## Acceptance tests

- The soak summary parses as `audio soak: <seconds>s callbacks=<n> xruns=<n> errors=<n> peak=<db>`;
  a clean short run exits 0, a forced error exits 3 and names the device.
- The allocation guard test fails if `Renderer::render` allocates and passes on the real path.
- A 10-minute host run with the tone and pad loop reports zero xruns and the expected callback count
  at 48 kHz / 256 frames.
- `docs/architecture.md` and the hardware log contain the measured run and the procedure.
- `cargo test --workspace`, clippy and fmt clean.

## Outcome

Added `probe audio --soak <duration>` (tone + pad retrigger, warm-up subtraction, machine-readable
summary, exit 3 on xrun/error), a fatal stream latch so a lost device stops the loop instead of
counting an error storm, and `tests/realtime.rs` with a test-only allocator guard (zero allocations
in `Renderer::render`). Evidence: 30 s host run 5640 callbacks / 1,443,840 frames / 0 xruns / 0
errors; the 10-minute ALSA-null run completed 601.3 s / 5,590,189 callbacks / 1,431,088,384 frames
with 0 xruns, 0 errors and `lost=false` (the null device free-runs, so it is a stress result). On
2026-12-17 the USB interface was back and the real-time PipeWire soak passed: 600.1 s, 112,511
callbacks, 28,802,816 frames, 0 xruns, 0 errors, `lost=false` (48 kHz / 256 frames on the AG06/AG03).
The browser review passed 35/35 against the release preview. Developer confirmed and the ticket
was closed on 2026-12-18.
