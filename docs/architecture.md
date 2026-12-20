# Architecture (Milestone 2 + Phase 2.5 controller core)

The native product is the `machinista` binary. The Dioxus/PocketBase app in this repository is the
review harness and is not shipped (ADR 0010). This note records the thread model, the display
pipeline and the crate boundary the next run inherits.

## Crates

| Crate | Owns | Must not depend on |
| --- | --- | --- |
| `machinista-core` | XDG paths, TOML config, exit codes, logging | any device or UI code |
| `machinista-controller` | `Controller` trait, MK2/MK3 protocol codecs, hidraw/libusb transports, replay, MK2 Fokus V2 screen renderer (`mk2/screens.rs`, `fonts.rs`) | `web`, `shared` |
| `machinista-audio` | cpal host, offline renderer, sampler preload/zones, real-time sequencer clock, plan/MIDI rings | `web`, `shared` |
| `machinista-seq` | 96-PPQ timing/groove, scene/song/clip plan compiler, 24↔96 MIDI clock math | `web`, `shared`, `machinista-audio`, `machinista-controller` |
| `machinista-testkit` | fixture paths and JSON/hex helpers | `web`, `shared` |
| `machinista-app` | the `machinista` binary: CLI, probe/run/serve wiring, hotplug supervision, live controller core (`src/controller/{state,session,leds,persist}.rs`) | `web`, `shared` |
| `machinista-web` | embedded read-only library page + loopback HTTP server (`serve`) | `web`, `shared`, any audio/controller crate |
| `crates/web`, `crates/shared` | the review harness (prototypes, comments, `/manage`) | any `machinista-*` crate |

`crates/machinista-testkit/tests/boundary.rs` enforces both directions. `run` and the other product
commands open no network listener; the sole exception is the opt-in `machinista serve` command
(ADR 0012), which binds loopback only in Milestone 2 and exposes read-only routes. No desktop GUI.

## Threads (the contract later milestones keep)

| Thread | Work | Never does |
| --- | --- | --- |
| control | owns `ControllerState`/`ControllerSession`, decodes HID reports, routes events, services display/LED stages and periodic autosave, runs hotplug supervision | allocate/lock/log inside the audio callback; stop playing on a controller disconnect |
| input | reads hidraw reports and decodes buttons/encoders/pads into `ControlEvent` (the live `run` loop does this on the control thread; the probe/soak path can have its own reader) | render or write displays |
| display render | `ControllerSession::service` projects state to `ScreenState`, renders both 256x64 MK2 frames with the ported Fokus renderer and publishes the newest frame to a `LatestSlot` | wait for input or keep unbounded frame queues |
| display output | encodes/sends 265-byte MK2 chunks (or a MK3 0x84 packet) and skips unchanged frames per display | resend stale frames or write while input is blocked |
| MIDI | `midir` input/output for external gear and clock | block controller input or display output |
| audio | renders 256-frame f32 blocks from preloaded samples and the tone; consumes fixed command/plan/sampler rings | allocate, lock, log, read files or touch USB |

The MK2 live session runs one control loop: HID input, controller logic, `service` (display/LED
render and output, with latest-wins slots and unchanged-frame skipping) and MIDI/clock handling
share the control thread, while the audio callback owns only the preallocated renderer rings.
A controller disconnect releases held notes, clears output caches and stops only the controller
output; audio keeps playing and reconnect resends full frames. The hotplug supervisor retries
every 1-2 s (`controller.retry_ms`, default 1500) and never busy-spins
(`crates/machinista-app/src/probe/session.rs`).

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
log under `target/`. By default it also runs the preview web app host-natively (debug/dev built by
`scripts/build-preview.sh`); `--container` and `--build` keep the container preview for parity,
which uses `network_mode: host` so it reaches that loopback server and PocketBase on `127.0.0.1`;
the prod service remains bridge-networked. Pod, container, image and volume names derive from
`COMPOSE_PROJECT_NAME` in `.env` (ADR 0017). The committed `fixtures/library/` tree (samples,
`projects/current.json`, Sound/Group presets) makes the Library page populated for manual review.

## Controller core session and persistence (Phase 2.5)

`crates/machinista-app/src/controller/` is transport-agnostic; real HID/audio wrappers live in the
binary and integration/replay tests drive the same public seams:

- `state.rs` - `ControllerState`: owned project, selection, transport/record fields, screen
  snapshots for every core screen, pattern/event editing, bounded 16-entry undo/redo snapshots,
  real-time recording transactions (quantized start, pressure/fixed velocity, hold-derived gate,
  overdub/replace, count-in and panic cancellation), scene/song/clip mutations, project screen and
  save/reload/error messages.
- `session.rs` - `ControllerSession`: routes `ControlEvent`s to state/audio commands, compiles
  immutable sequence plans (`Scenes`, `Song`, `Clips`) and publishes them through the plan ring,
  reloads samplers and swaps them through the sampler swap/retire path, drives display/LED
  stages via bounded `LatestSlot`s with unchanged-frame/LED skipping, and performs explicit save
  plus periodic autosave on the control thread. `AudioSink` and `ControllerOutput` are the test
  seams (`FakeAudio`/`FakeOutput`); real hardware uses `RunningStream` and `Mk2Hid`.
- `leds.rs` - MK2 button, transport, group and pad LED rules (current group palette, mute/solo
  dimming, scene/pattern/step pad masks, count-in blink, REC/PLAY/SHIFT/ERASE feedback).
- `persist.rs` - explicit atomic source save is `ProjectDocument::save` (temp + fsync + rename +
  directory fsync). Bounded autosave checkpoints live at
  `<project dir>/.autosave/<CURRENT|PROJECT-NNNN>.json` with a source mtime baseline;
  `recover_project` only accepts a checkpoint whose baseline still matches and that validates as a
  project, and explicit save clears it. Startup runs recovery in `session::load_session` and
  `run::load_run_session`; malformed/stale checkpoints are ignored and missing samples become
  warnings plus `MISSING SAMPLES` on the controller.
- `crates/machinista-controller/src/mk2/screens.rs` + `fonts.rs` - ported Fokus V2 renderer and
  bitmap fonts used by `service`. `fixtures/generate_controller.py` runs the read-only original
  Python renderer and writes 35 state JSON + left/right frame pairs under `fixtures/controller/`;
  `crates/machinista-controller/tests/screens_golden.rs` compares every frame byte-for-byte and
  checks malformed states. `crates/machinista-app/tests/controller_session.rs` replays all core
  workflows; `crates/machinista-audio/tests/realtime.rs` guards 48 kHz/44.1 kHz render, plan-swap
  and sampler-swap paths against allocation.

The live session supports the core MK2 workflow: status/transport, group/pad/scene selection,
transport/tempo/count-in/metronome, BROWSE sample assignment and Sound/Group preset apply,
STEP/EVENT/PATTERN GRID editing with undo/redo, real-time recording, SCENE/SONG/CLIP ARRANGER,
and PROJECT save/load with autosave recovery. `SHIFT+ALL` saves from any screen; failures
(`PROJECT INVALID`, `SAVE FAILED`, `SAVE FAILED: READ-ONLY`, `AUTOSAVE FAILED`) keep in-memory
edits and the old file intact.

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
hidraw (input) -> mk2::input / mk2::pads / mk3::input -> ControlEvent -> controller::session/state
state -> mk2::screens::render -> LCD pixels -> mk2::display encoder -> HID reports
state -> controller::leds -> mk2::leds -> HID reports
state -> machinista_seq::compile -> immutable plan -> plan ring -> renderer
state -> sampler reload -> sampler swap/retire ring -> renderer
state -> controller::persist -> atomic project save / .autosave checkpoint
config.toml -> machinista-core -> logging + probe settings
control -> rtrb command ring -> renderer -> cpal -> speakers
renderer -> peak/xrun atomics -> control/probe summary
fixtures/ -> machinista-testkit + screens_golden + controller_session -> golden/replay tests
```

## What this milestone does not have

Phase 2.5 exposes the core MK2 controller workflow; mixer, built-in synth, native/live effects,
LV2 host, audio recording/monitoring, `stems`, editable browser page, automation playback, MP3
export, Flatpak and desktop GUI remain for Milestones 3-5. LAN authentication and the editable
browser editor arrive with Milestone 4; the MK2 hardware pass and the six deferred Milestone 2
rows await the owner. MK3 hardware is still not validated; its protocol remains golden-tested
only.
