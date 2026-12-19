# Architecture (Milestone 1)

The native product is the `machinista` binary. The Dioxus/PocketBase app in this repository is the
review harness and is not shipped (ADR 0010). This note records the thread model, the display
pipeline and the crate boundary the next run inherits.

## Crates

| Crate | Owns | Must not depend on |
| --- | --- | --- |
| `machinista-core` | XDG paths, TOML config, exit codes, logging | any device or UI code |
| `machinista-controller` | `Controller` trait, MK2/MK3 protocol codecs, hidraw/libusb transports, replay | `web`, `shared` |
| `machinista-audio` | cpal host, offline renderer, WAV decode/resample, project command ring | `web`, `shared` |
| `machinista-testkit` | fixture paths and JSON/hex helpers | `web`, `shared` |
| `machinista-app` | the `machinista` binary: CLI, probe wiring, hotplug supervision | `web`, `shared` |
| `crates/web`, `crates/shared` | the review harness (prototypes, comments, `/manage`) | any `machinista-*` crate |

`crates/machinista-testkit/tests/boundary.rs` enforces both directions. The native binary opens no
network listener and has no desktop GUI.

## Threads (the contract later milestones keep)

| Thread | Work | Never does |
| --- | --- | --- |
| control | owns device state and the session lifecycle | block on HID reads |
| input | reads hidraw reports, decodes buttons/encoders/pads | render or write displays |
| display render | draws the latest frame for the model | wait for input |
| display output | writes 265-byte MK2 chunks or an MK3 0x84 packet | keep a queue of stale frames |
| MIDI | `midir` input/output for external gear | block controller input or display output |
| audio | renders 256-frame f32 blocks from preloaded samples and the tone | allocate, lock, log, read files or touch USB |

A disconnect stops only that controller's workers and releases the fd; the process keeps running.
The hotplug supervisor retries every 1-2 s (`controller.retry_ms`, default 1500) and never
busy-spins (`crates/machinista-app/src/probe/session.rs`).

## Audio path

- `machinista-audio::host` picks the configured `cpal` device and requests 48 kHz / 256 frames /
  stereo f32. A device that refuses the fixed block gets its default block with a printed warning;
  a device without a 44.1/48 kHz f32 stereo range is an audio error (exit 3).
- The control thread decodes the WAV with `hound`, resamples it with `rubato` and preloads an
  `Arc<SampleBuffer>` before the stream opens. No file I/O, sample swap or allocation happens in
  the callback.
- Commands (`ToneStart`, `ToneStop`, `NoteOn`, `NoteOff`, `Panic`, `SetGain`) travel over an `rtrb`
  SPSC ring of fixed-size messages. Peak, callback, frame, xrun and error counters come back as
  atomics.
- The renderer mixes the 440 Hz test tone and the pad-1 voice, applies the master gain and clamps
  the result. `tests/realtime.rs` fails if the render path allocates. `probe audio --soak` reports
  the counters after a warm-up and exits 3 on an xrun or stream error. A lost stream latches on
  the first error, so the callback can never become a spin loop; the probe stops and reports
  `lost=true`.
- Panic is Shift+MUTE (the original "CHOKE ALL NOTES") and Ctrl-C. `probe audio` and `run` share
  the same engine and controller loop; only the probe prints every pad edge.

## Project document

`machinista-core::project` reads the original `schema_version: 1` format into a typed header
(`schema_version`, `name`, `tempo`) plus a preserved JSON map. Groups, pads, patterns, plug-ins,
automation and unknown keys survive a load/save untouched; validation mirrors the top-level and
bank limits in the oracle's `app/model.py::validate_project`. Saves are atomic (temp, fsync,
rename, directory fsync). The full typed song model and its migrations stay in Milestone 2.

## Display pipeline

- MK2: a 256x64 1-bit framebuffer, row-major MSB first, packed once into 2,048 bytes and sent as
  eight 265-byte reports (`0xe0` left, `0xe1` right). An identical frame is skipped per display.
  Brightness/contrast are hardware registers (`0xf8`/`0xf9`), read-modify-written and read back.
- MK3: 480x272 RGB565, converted from RGB with the oracle's packing, run-length encoded over
  four-byte pairs and sent as one full-frame `0x84` packet per display over libusb bulk endpoint 4
  on interface 5/6. Rectangle framing stays disabled until it is verified on hardware.
- Display output is latest-wins: the output thread sends the newest frame and drops older ones, so
  a slow display never stalls input. Values are never recalculated from the report bytes: the
  codec modules are the only place that knows a report layout, and every layout is pinned by a
  fixture in `fixtures/`.

## Data flow

```
hidraw (input) -> mk2::input / mk2::pads / mk3::input -> ControlEvent -> app/state
state -> mk2::display / mk2::leds / mk3::display / mk3::leds -> report bytes -> hidraw/libusb
config.toml -> machinista-core -> logging + probe settings
control -> rtrb command ring -> renderer -> cpal -> speakers
renderer -> peak/xrun atomics -> control/probe summary
fixtures/ -> machinista-testkit -> golden tests (no hardware needed)
```

## What this run does not have

No full song model, sequencer, mixer, synth, effects, LV2, recording, browser product page,
deb/rpm/AppImage/Flatpak or desktop GUI. MK3 hardware is not validated; its protocol is
golden-tested only. Those arrive in Milestones 2-5 of plan 0121.
