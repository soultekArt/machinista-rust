# Architecture (Milestone 2)

The native product is the `machinista` binary. The Dioxus/PocketBase app in this repository is the
review harness and is not shipped (ADR 0010). This note records the thread model, the display
pipeline and the crate boundary the next run inherits.

## Crates

| Crate | Owns | Must not depend on |
| --- | --- | --- |
| `machinista-core` | XDG paths, TOML config, exit codes, logging | any device or UI code |
| `machinista-controller` | `Controller` trait, MK2/MK3 protocol codecs, hidraw/libusb transports, replay | `web`, `shared` |
| `machinista-audio` | cpal host, offline renderer, sampler preload/zones, real-time sequencer clock, plan/MIDI rings | `web`, `shared` |
| `machinista-seq` | 96-PPQ timing/groove, scene/song/clip plan compiler, 24↔96 MIDI clock math | `web`, `shared`, `machinista-audio`, `machinista-controller` |
| `machinista-testkit` | fixture paths and JSON/hex helpers | `web`, `shared` |
| `machinista-app` | the `machinista` binary: CLI, probe/run/serve wiring, hotplug supervision | `web`, `shared` |
| `machinista-web` | embedded read-only library page + loopback HTTP server (`serve`) | `web`, `shared`, any audio/controller crate |
| `crates/web`, `crates/shared` | the review harness (prototypes, comments, `/manage`) | any `machinista-*` crate |

`crates/machinista-testkit/tests/boundary.rs` enforces both directions. `run` and the other product
commands open no network listener; the sole exception is the opt-in `machinista serve` command
(ADR 0012), which binds loopback only in Milestone 2 and exposes read-only routes. No desktop GUI.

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

## Project document and library

`machinista-core::project` reads the original `schema_version: 1` format into the full typed
Milestone 2 model (groups, pads, patterns, events/extra events, timing, groove, scenes, song, clip
arrangement, automation lanes, presets) with `#[serde(flatten)]` extras at every level so unknown
fields survive. Validation mirrors the oracle's `app/model.py` and related validators; saves are
atomic (temp, fsync, rename, directory fsync).

The library root is `$XDG_DATA_HOME/machinista` (`projects/`, `samples/`, `presets/Sounds|Groups`)
unless `--root DIR` or `[library] root` overrides it. Project sample paths stay as stored JSON and
resolve relative to the project file; presets resolve relative to their directory; source WAVs
are never rewritten. `import-sample` copies WAV bytes verbatim or decodes MP3/AIFF/FLAC/OGG with
`symphonia` into PCM WAV.

## Read-only library server

`machinista-web` embeds `/static/tailwind.css`, `/static/motion.css`, `/static/library.js` and the
icon from `SPEC/assets`, renders the translated page and exposes read-only `GET` endpoints:
`/api/sources`, `/api/list`, `/api/file` (Range 206/416), `/api/projects`,
`/api/projects/file`, `/api/presets`, `/api/presets/file`. All filesystem opens are
descriptor-relative with `O_NOFOLLOW`; traversal, symlinks and invalid ids are refused, JSON
responses are `Cache-Control: no-store`, and no mutating route exists. `serve` refuses non-loopback
binds in Milestone 2; the page's tabs and state blocks mirror `SPEC/html/library.html` and fetch
only same-origin `/api/*`.

## Review app proxy and host library server

The preview review harness adds two preview-only app pages in `crates/web/src/preview/native.rs`:
`GET /probe` reads `SPEC/html/probe.html` and replaces its own header with the shared Dioxus app
bar, while `GET /library` fetches the native `machinista serve` root page, injects that same
shared bar and serves it with the app's `/static` assets. `GET`/`HEAD` `/api/*` are proxied to
`MACHINISTA_SERVE_URL` (default `http://127.0.0.1:8081`), preserving query strings, `Range`,
206/416, range/content headers and `Cache-Control`; write methods are refused. If the upstream is
down, `/library` shows a 503 page inside the shared bar. The proxy is HTTP only: `crates/web`
never depends on `machinista-*` (ADR 0010), and prod builds compile none of these routes.

`scripts/dev-stack.sh` builds `machinista-app` and runs `machinista serve --bind 127.0.0.1 --port
${LIBRARY_PORT:-8081} --root ${LIBRARY_ROOT:-fixtures/library}` as a host process with a PID and
log under `target/`. The preview container uses `network_mode: host` so it reaches that loopback
server and PocketBase on `127.0.0.1`; the prod service remains bridge-networked. The committed
`fixtures/library/` tree (samples, `projects/current.json`, Sound/Group presets) makes the
Library page populated for manual review.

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

## What this milestone does not have

No mixer, synth, effects, LV2 host, recording, `stems`, editable browser page, MP3 export,
Flatpak or desktop GUI. The per-pad sampler filter/drive/SR/LFO/modulation DSP, automation
playback, LAN authentication and the editable browser editor arrive in Milestones 3-5. MK3
hardware is still not validated; its protocol remains golden-tested only.
