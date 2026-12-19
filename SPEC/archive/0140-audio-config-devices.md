# 0140 - Audio configuration and device enumeration

Status: done
Phase: implement
Blocked by: none
Blocks: 0141
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Give the native binary an audio configuration and honest device reporting before any stream exists.

- `machinista-core::config`: add `[audio]` with `device` (empty or absent = default device),
  `sample_rate` (default 48000), `buffer_frames` (default 256) and `gain` (default -6.0 dB).
  Validate sample rate 8000-192000, buffer 64-4096 and gain -60..0; keep `deny_unknown_fields` and
  the existing dotted-key error messages. Tests cover 44100 and 48000.
- Create `crates/machinista-audio` and add it to the workspace. It depends on `machinista-core` and
  `machinista-controller`, never on `web`/`shared`. For this ticket it owns device enumeration over
  `cpal`: playback and capture device names, the default output, and the supported sample
  rates/formats per device.
- `machinista devices`: keep the controller line, then list the audio playback devices (default
  marked), capture devices, and the MIDI ports. A missing audio or MIDI device is a clear normal
  state, not an error.
- `machinista doctor`: report the default output device, whether the configured rate and an f32
  stereo stream are supported, and the existing PipeWire/ALSA status. A missing device is a warning.
- `README.md`: document every `[audio]` key, its default and its accepted range.

No stream is opened in this ticket; that is 0141.

## Acceptance tests

- Config: defaults when the table is absent; each valid value; invalid sample rate, buffer and gain
  exit 1 naming the dotted key; unknown `audio` keys are rejected.
- `machinista devices` exits 0 with no audio hardware (headless CI) and prints a clear "no playback
  devices" line; on this host it names the default output and the MIDI ports.
- `machinista doctor` prints `audio:` with the default output and the configured rate support; no
  panic when the device list is empty.
- The audio crate has no dependency on `web` or `shared` (boundary test).
- `cargo test -p machinista-core -p machinista-audio -p machinista-app`, clippy and fmt clean.

## Outcome

Added `[audio]` to `machinista-core::config` (device, 48 kHz, 256
frames, -6 dB, validated 8000-192000 / 64-4096 / -60..0), created `crates/machinista-audio` with
`cpal` device enumeration, and taught `devices` to print playback/capture/MIDI devices and `doctor`
to print the default output and configured-rate support. Tests: core 14 config tests, audio 5 device
tests, app CLI suite; clippy and fmt clean. The dev machine reports PipeWire playback devices and
the USB and HDMI audio devices.
