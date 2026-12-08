# Machinista Rust Rewrite — FEATURE.md

**Status:** planning brief for an implementing agent. Not the app README.
**Source project (read-only reference):** [original Machinista checkout](file:///home/riban/Apps/machinista)
**Git:** <https://github.com/photogeen/machinista> · branch `beta` · commit `13f6259`
**Local map:** `/home/riban/Apps/machinista/floorplan/index.html` and `floorplan/architecture.json`
**Original licence:** GNU GPL v3 or later. The Rust rewrite is a derivative and must stay GPLv3-or-later.

> The original checkout may contain uncommitted desktop-development changes. Read the **working tree**, not only the commit. Do not modify the original project while building the rewrite; create a separate Rust workspace.

---

## 0. How to use this document

This file is the contract between the product owner and the implementing agent.

1. Read Sections 1–4 before touching code. They define what exists and what must change.
2. Read Section 5 for the target shape, then Sections 6–10 for the domain and protocols.
3. Read Section 12 for the milestone order. **Do not start with the song model or DSP.** Start with the MK2 probe.
4. Read Section 14 before writing the first pull request. It contains the planning and definition-of-done rules.
5. Treat every protocol constant and project field as a fact to be verified against the original code. When in doubt, run the original tools and capture real bytes; never guess.

The owner wants a working, installable Linux application — not a code-conversion exercise. A smaller, tested vertical slice is always worth more than a wide, unverified port.

---

## 1. Mission, goals and non-goals

### Mission

Rewrite Machinista in Rust so it runs on mainstream Linux distributions, not only Raspberry Pi OS, while preserving the music-making workflow, the Maschine controller experience, and existing user projects.

### Goals

- One Rust application, one release binary, no Python runtime, no C++ audio engine, no Python subprocesses.
- First-class support for **Maschine MK2** (hardware-validated in the MVP) and **Maschine MK3** (implemented in the MVP, hardware-validated when a unit is available).
- Existing project JSON, presets and sample folders remain readable and writable.
- Audio works on a normal desktop Linux system with PipeWire, and on a bare ALSA system.
- Installable on x86_64 and aarch64, glibc 2.35+ (Ubuntu 22.04, Fedora 36, current Arch), with a single binary plus udev rule and optional systemd user unit.
- Hardware controller is the primary interface; the browser page remains the file-management and detailed-editing surface.
- Eventual feature parity for music making: sampler, synth, sequencer, scenes, clips, mixer, effects, autosampler, LV2, stem separation, browser UI and controller family.

### Non-goals (for the rewrite)

- Building Raspberry Pi images, first-boot provisioning, SD-card partitioning, Samba shares, manual/PDF generation, release signing and the APT-based updater.
- A native desktop GUI. The controller and the browser page are the UI.
- A mobile app.
- Rewriting the browser page's HTML/JS/CSS into Rust/WASM in the MVP.
- Supporting non-glibc distributions (Alpine/musl) in the MVP. Source builds can be attempted, but they are not a release target.
- Running LV2 plug-in UIs. Audio hosting only.
- Sandboxing or security isolation for native LV2 plug-ins in the MVP.

---

## 2. Decisions already made

These are settled. Do not reopen them without asking the owner.

| # | Decision | Consequence |
|---|---|---|
| D1 | Eventual music-making parity, phased | Do not build a toy forever; do not port peripheral release tooling. |
| D2 | Pure Rust audio engine | No C++ engine, no C++ build in the new app. Port DSP in stages with golden tests. |
| D3 | Milestone 0 = hardware spike; MVP = spike + one WAV pad + test tone | Prove HID, displays, LEDs, MIDI and audio before the song model. |
| D4 | MK2 controls/screens are **USB HID**, not MIDI | MIDI is only external keyboards, gear and clock. |
| D5 | No desktop GUI | Controller is primary; existing browser page is served by Rust later. |
| D6 | Read/write existing Machinista format from day one | `schema_version: 1` compatibility and round-trip tests. |
| D7 | Packaging baseline: x86_64 + aarch64, glibc 2.35+, AppImage and `.deb`/`.rpm` first | Flatpak later; raw HID and low-latency audio are awkward in a sandbox. |
| D8 | MVP controllers: **MK2 and MK3** | MK3 is implemented and golden-tested; only MK2 is hardware-validated now. |
| D9 | Defer LV2, stems, autosampler, updater and image tooling | Keep the engine boundary open for LV2. |
| D10 | LV2 host must be **pure Rust** | Do not link `lilv`. Load LV2 shared objects at runtime and implement the host ABI in Rust. |
| D11 | Audio backend: `cpal`/ALSA first, native PipeWire/JACK later | MVP must work on both bare ALSA and PipeWire-through-ALSA. |
| D12 | MIDI notes in/out in the MVP; MIDI clock later | Start/stop/24-PPQ sync belongs to sequencing. |

### Licensing and dependency policy

- The rewrite is GPLv3-or-later. Keep the licence, copyright notices and source availability.
- The application code is Rust. Linux system boundaries are unavoidable and allowed: libc, ALSA, udev, libusb, D-Bus, and the C ABI of LV2 plug-ins.
- Do **not** add a Python runtime, a C++ build step, Node.js at runtime, or a `lilv` dependency.
- Optional later dependencies must be feature-gated and documented: `ort`/`tract` for stem separation, an MP3 encoder library, D-Bus services.
- Run `cargo deny` in CI. Pin versions in `Cargo.lock`. Prefer well-maintained crates with compatible licences.

---

## 3. What exists today

### 3.1 Two programs, several helpers

```
┌────────────────────────────────────────────────────────────────────┐
│ tools/machinista.py                                                │
│ Python control app: project model, controller workflow, display    │
│ rendering, file management, sequencing, settings                   │
└───────────────┬───────────────────────────────┬────────────────────┘
                │ text commands / NDJSON        │ USB HID / raw fds
                │ over stdin/stdout             │
┌───────────────▼───────────────┐   ┌───────────▼────────────────────┐
│ build/audio_engine (C++20)    │   │ Controller readers & displays  │
│ sampler, synth, sequencer,    │   │ MK2/MK1/Mikro monitor, MK3     │
│ effects, LV2 host, recording, │   │ Python reader, renderer process│
│ offline export, ALSA/MIDI     │   │ output workers, HID writes     │
└───────────────────────────────┘   └────────────────────────────────┘
                │
┌───────────────▼────────────────────────────────────────────────────┐
│ tools/web_ui.py → app/web_server.py                                 │
│ Local HTTP page for samples, projects, kits, sounds, synth, stems   │
│ Unix-socket clients to power, updater, network, LV2, sound runtime  │
└────────────────────────────────────────────────────────────────────┘

Additional services: BLE-MIDI (BlueZ/bluealsa), NetworkManager Wi-Fi,
root power/update brokers, LV2 manager/scanner, Samba, systemd units.
```

### 3.2 Process and IPC reality

- The Python app spawns `build/audio_engine` and talks in **one-line text commands** with NDJSON status lines. The engine owns ALSA and renders 256-frame blocks.
- MK2, MK1 and Mikro readers are separate native processes (`mk2_monitor`, `mk1_monitor`, `mikro_monitor`) whose stdout is NDJSON. MK3 uses a Python reader. JAM opens hidraw directly.
- Display rendering runs in a `multiprocessing` child; MK3 also has a persistent frame-encoder subprocess. The parent sends snapshots over a pipe and receives pixel frames.
- The web UI is a separate HTTP server. It talks to root services over AF_UNIX sockets with one-line JSON.
- BLE-MIDI uses the D-Bus system bus, BlueZ, `bluealsa`, `aconnect` and ALSA virtual MIDI.
- The Python layer uses `ctypes` to load `libusb` for MK3 display transport and some MK1 paths.

The Rust rewrite removes the subprocess choreography. One binary owns the controller, audio, MIDI and UI state; audio runs on a real-time thread; display and web work stay off it.

### 3.3 Dependency inventory and portability classification

| Dependency | Where | Portability | Rust solution | Phase |
|---|---|---|---|---|
| Python 3.13 + Pillow 12.3 | control app, display rendering | Pi image pins Python; Pillow wheel/platform coupling | Remove Python. Use `tiny-skia` + `fontdue`/`ab_glyph` + `image` for drawing and PNG assets. | M1 |
| C++20 engine + CMake + pthreads | `src/audio/**`, `tools/audio_engine.cpp` | Needs a C++ toolchain; per-distro build | Pure Rust engine (`cpal`, `rubato`, `symphonia`, `hound`, custom DSP). | M1–M3 |
| ALSA (`libasound2`) | engine, MIDI, recording | Linux-only; present everywhere; conflicts with PipeWire ownership | `cpal` ALSA backend; `alsa` crate for enumeration/raw access; `midir` for MIDI. | M1 |
| hidapi-hidraw | MK2/MK1/Mikro HID | Linux hidraw; udev permissions | `hidapi` crate (hidraw backend) or direct `nix` hidraw. | M1 |
| libusb-1.0 | MK3 display bulk transport, MK1 | Linux; present most places | `rusb` crate for MK3 display interface; hidraw for input/LEDs. | M1 |
| lilv / LV2 C host | plug-in discovery and hosting | C library; not ubiquitous | Pure Rust LV2 host: `libloading` + Turtle parser + LV2 ABI structs. | M5 |
| NumPy + onnxruntime | stem separation | Private venv, ARM64 wheels, memory assumptions | Optional `ort` (C++ runtime) or `tract` (pure Rust) later; not core. | M5+ |
| arecord / amixer | recording, HAT mixer | External binaries; distro differences | `cpal` capture; `alsa` mixer API. Remove external calls. | M2 |
| ffmpeg / rubberband | MP3, time-stretch | External binaries | `symphonia` decode, `signalsmith-stretch`; MP3 encoder crate or optional ffmpeg. | M4 |
| NetworkManager / nmcli | Wi-Fi | Debian/Pi-specific service | Defer. D-Bus via `zbus` if present; manual OS config fallback. | Post-MVP |
| BlueZ / bluealsa / aconnect | BLE-MIDI | Distro-specific Bluetooth stack | Defer. D-Bus `zbus` + ALSA later. | Post-MVP |
| systemd units / APT updater | power, update, first boot | Debian/Pi-specific | Package manager handles install/update; optional user unit. No root brokers. | Post-MVP |
| Samba / smbd | file sharing | Optional service | Drop. Users can share files with their own tools. | Never |
| GPIO / I2S HATs | Pi speaker button, codec levels | Pi-only | Feature-gate behind `platform-pi`; generic ALSA device selection is the default. | Post-MVP |
| JSON project files | all state | Portable | `serde`/`serde_json`, preserve unknown fields, round-trip tests. | M1 |
| Local HTTP server | browser page | Portable | `axum`/`tokio`, embed static assets; bind localhost by default. | M4 |
| Python unittest / CTest / Node tests | test suite | Mixed runtimes | Rust tests + golden fixtures; keep the original suite as an oracle during the port. | M0+ |

### 3.4 Top portability blockers and their resolutions

1. **Bare ALSA ownership.** The C++ engine expects `plughw` and fails when PipeWire owns the card (`EBUSY`). The desktop wrapper sets `MACHINISTA_ALSA_PLAYBACK=pipewire`.
   **Resolution:** `cpal` chooses a device; expose a device picker and a config override. Test bare ALSA and PipeWire. Add native PipeWire/JACK later.

2. **Pi GPIO/HAT layer.** GPIO speaker button, WM8960/HiFiBerry/IQaudio/Allo detection, `amixer` controls, device-tree checks.
   **Resolution:** generic Linux build has no Pi code. `platform-pi` feature adds it behind runtime detection. The default is "pick an ALSA device".

3. **NetworkManager, BlueZ, Samba, systemd, APT.** These are distribution and image assumptions.
   **Resolution:** none are in the MVP. Later, use D-Bus when the service exists and otherwise tell the user what to configure. Never make the core depend on a distro.

4. **Fixed identities and paths.** `/home/machinista`, `plugdev`/`audio` groups, `/run/machinista-*`, `/var/lib/machinista/lv2`.
   **Resolution:** XDG directories (`$XDG_CONFIG_HOME`, `$XDG_DATA_HOME`, `$XDG_STATE_HOME`, `$XDG_CACHE_HOME`), per-user config, udev `uaccess` tag. No fixed user.

5. **hidraw permissions.** The device node is root-owned by default.
   **Resolution:** ship a udev rule with `TAG+="uaccess"` for `17cc:1140` (MK2) and `17cc:1600`/`17cc:1820` (MK3/Plus). Detect permission failure and print the exact rule and reload command.

6. **Pillow-based display pipelines.** Monochrome and colour renderers, bitmap fonts, artwork, dirty rectangles.
   **Resolution:** pure Rust drawing (`tiny-skia` for colour, explicit pixel buffers for mono), `fontdue` for bitmap text, golden-frame comparisons against the original renderer.

7. **Text-pipe subprocess architecture.** Controller, renderer and engine are separate processes with pipes, timeouts and custom parsing.
   **Resolution:** one binary, typed channels, dedicated threads, latest-wins queues. No subprocess for controller/audio/render. The only runtime `dlopen` is LV2.

8. **LV2 install and hosting.** Root service, `/var/lib`, `ldconfig`, ELF inspection, C host.
   **Resolution:** user-level plug-in directories, pure Rust host, no root scanner. Defer until after MVP; spike the loader early.

9. **Stem separation.** Private venv, ONNX Runtime, Spleeter models, cgroup/proc memory tuning.
   **Resolution:** optional later module; no cgroups in core; if kept, use `tract` or `ort` behind a feature and a model-pack installer.

10. **Update mechanism.** APT/Raspberry Pi OS flow.
    **Resolution:** the distro package manager, AppImage updates, or manual download. No in-app apt. Not in the MVP.

---

## 4. Domain glossary

Use these words consistently in code, tests, UI and documents.

| Term | Meaning |
|---|---|
| **Controller** | The Maschine hardware surface: pads, buttons, encoders, touch strip, displays, LEDs. |
| **HID report** | A raw USB HID packet from or to the controller. |
| **Control event** | A decoded button edge, encoder delta, pad on/off/pressure, strip or pedal change. |
| **Display frame** | A pixel buffer for one controller screen: 256×64 mono for MK2, 480×272 RGB565 for MK3. |
| **LED state** | The button, group, transport and pad light values for one controller. |
| **Pad** | One of 16 velocity/pressure-sensitive pads. |
| **Encoder** | One of the endless knobs, including the master encoder. |
| **Sound** | A playable instrument: sampler zones, synth patch, plug-in or audio loop. |
| **Group** | A 16-pad bank and its pattern/automation/routing state. |
| **Pattern** | A repeating sequence of steps/events for one group. |
| **Scene** | One pattern index (or empty) per group. |
| **Song** | An ordered list of scenes. |
| **Clip** | An independent pattern instance placed on a timeline. |
| **Project** | The complete song, sounds, samples, patterns, scenes, arrangement, routing and settings. |
| **Preset** | A saved Sound or Group, stored separately from the project. |
| **Transport** | Play/stop, tempo, position, count-in and clock state. |
| **Engine** | The real-time audio renderer and its DSP graph. |
| **Control thread** | The non-real-time thread that owns app state and talks to the engine. |
| **Audio callback** | The real-time function that renders audio blocks; no allocation, locks, I/O or logging. |
| **MK2** | Maschine MK2, USB `17cc:1140`. Monochrome dual displays. |
| **MK3** | Maschine MK3, USB `17cc:1600`; Maschine+ controller mode is `17cc:1820`. Colour displays. |
| **HIL** | Hardware-in-the-loop test: the real controller attached to the test machine. |
| **Oracle** | The original Python/C++ implementation used to generate expected bytes/audio. |
| **MVP** | Milestone 1 in Section 12: MK2 hardware validation plus a minimal playable audio path. |

---

## 5. Target architecture

### 5.1 Repository layout

Create a new workspace, for example `~/Apps/machinista-rs` or a new repository. Do **not** add Rust crates inside the original tree.

```
machinista-rs/
├── Cargo.toml                # workspace
├── rust-toolchain.toml       # pinned stable, edition 2024
├── README.md
├── PLAN.md                   # milestone plan produced in Phase 0
├── FEATURE.md                # this document
├── crates/
│   ├── machinista-core/      # project model, validation, migrations, presets
│   ├── machinista-controller/# Controller trait, MK2, MK3, transport, display encoding
│   ├── machinista-audio/     # cpal engine, sampler, synth, effects, mixer, export
│   ├── machinista-seq/       # 96-PPQ clock, patterns, scenes, clips, automation
│   ├── machinista-midi/      # midir input/output, clock later
│   ├── machinista-web/       # axum server + embedded static assets (later)
│   ├── machinista-lv2/       # pure Rust LV2 host (later)
│   ├── machinista-testkit/   # fixtures, simulators, report replayers, golden helpers
│   └── machinista-app/       # binary: CLI, wiring, config, lifecycle
├── assets/                   # fonts, bitmap assets, test WAVs (synthetic)
├── fixtures/                 # protocol/audio/project golden files
├── packaging/
│   ├── udev/                 # 71-machinista-*.rules
│   ├── systemd/              # optional user unit
│   ├── appimage/
│   └── deb-rpm/
└── docs/
    ├── adr/                  # optional, if the owner later wants separate ADRs
    └── hardware-test-log.md
```

Start with `machinista-core`, `machinista-controller`, `machinista-audio`, `machinista-testkit`, `machinista-app`. Add the rest when their milestone starts. Do not create empty crates for future work.

### 5.2 One binary, focused threads

```
main / control thread
  ├─ project state, config, CLI, hotplug supervision
  ├─ controller input thread  ── bounded channel ──► control
  ├─ controller output thread ◄─ latest-wins ────── control
  ├─ display render thread    ── latest frame ─────► output
  ├─ audio callback thread    ◄─ SPSC command ring ─ control
  │                             └─ SPSC meter ring ─► control
  ├─ MIDI input/output thread
  └─ web server (tokio, later)
```

Rules:

- The audio callback never allocates, locks, logs, opens files, waits on a channel or touches the controller.
- Preload samples and compile sequences on the control thread; publish immutable buffers to audio by `Arc` swap or a bounded command queue.
- Controller output is **latest-wins**: drop stale frames rather than queueing them; never block input on a USB write.
- Display rendering runs off the audio thread. Skip identical frames. Target a 20–30 Hz update cadence, not audio-rate.
- Every worker has a bounded queue and a clear shutdown path. Ctrl-C/SIGTERM must stop audio, flush the project and close the device.
- One process, one instance. Keep the existing single-instance lock behaviour: a second launch should report "Machinista is already running", not crash.
- Use `crossbeam-channel` for control events; `rtrb` or a lock-free SPSC ring for audio commands/meters. No unbounded queues in the real-time path.
- Use `tracing` with a file/console subscriber. Audio-thread errors are counters reported to the control thread, not log calls.

### 5.3 Error handling and configuration

- `thiserror` for library errors; `anyhow` only in the binary/CLI.
- No `unwrap`/`expect` on device, file or user input. A missing controller is a normal state, not a panic.
- Config: TOML in `$XDG_CONFIG_HOME/machinista/config.toml`, with environment overrides for tests. Document every key.
- CLI: `machinista run`, `machinista probe mk2`, `machinista probe mk3`, `machinista devices`, `machinista import-project`, `machinista render-fixture`. Use `clap`.
- Logs: `$XDG_STATE_HOME/machinista/logs/`; rotate; never log secrets or personal paths beyond the project root.
- Exit codes: 0 success, 1 user/config error, 2 device error, 3 audio error, 4 internal error. Document them.

### 5.4 Controller abstraction

```rust
pub trait Controller {
    fn kind(&self) -> ControllerKind;             // Mk2, Mk3
    fn poll(&mut self, timeout: Duration) -> Result<Vec<ControlEvent>>;
    fn submit_frame(&mut self, frame: DisplayFrame) -> Result<()>;
    fn submit_leds(&mut self, leds: LedState) -> Result<()>;
    fn set_display_settings(&mut self, settings: DisplaySettings) -> Result<()>;
    fn health(&self) -> ControllerHealth;
}

pub enum ControlEvent {
    Button { name: Button, pressed: bool },
    Encoder { index: u8, delta: i16 },
    PadOn { slot: u8, velocity: u8 },
    PadPressure { slot: u8, pressure: u8 },
    PadOff { slot: u8 },
    Strip { value: u16 },
    Pedal { index: u8, value: u16 },
    Touch { control: TouchControl, active: bool },
    Disconnected,
}
```

- `DisplayFrame` is either `Mono { width, height, pixels: Vec<u8> }` or `Rgb565 { width, height, pixels: Vec<u8> }`.
- `LedState` is controller-specific but exposes named logical lights, not raw report bytes.
- `ControllerTransport` separates real HID from simulation: `HidTransport` and `ReplayTransport`/`SimTransport`. Tests use the same driver code.
- Hotplug: enumerate `/sys/class/hidraw/*/device/uevent` for the VID/PID; retry every 1–2 seconds; a disconnect never kills the audio engine.
- Keep protocol constants in one module per model, with comments citing the original file and line. Encode golden tests beside them.

### 5.5 Why no separate engine process?

The original text pipe exists because Python and C++ are separate runtimes. In Rust, an in-process engine with a lock-free command queue is simpler, lower-latency and easier to test. Reintroduce a process boundary only if a specific isolation or crash-recovery requirement appears. The LV2 host is in-process; plug-ins are native shared objects loaded by the Rust host.

---

## 6. Controller protocols

### 6.1 Maschine MK2 — the MVP hardware target

Reference files:

- `app/mk2_protocol.py` — constants, report layouts, display packing.
- `app/mk2_session.py` — connection, reader process, polling, output cadence.
- `app/mk2_output.py` — coalesced output worker.
- `app/mk2_display.py` — dual-screen layout and rendering snapshots.
- `app/mk2_encoders.py` — encoder travel.
- `app/mk2_settings.py` — brightness/contrast feature reports.
- `app/pad_sensitivity.py` — sensitivity commands to the native reader.
- `src/controller/maschine_mk2.cpp/.hpp` — native decoder.
- `tools/mk2_monitor.cpp` — reader/replay tool.
- `tools/mk2_sim.py` — browser simulator and report shape.
- `captures/maschine-mk2-hardware-map.json` — verified hardware map (2026-10-10).
- `tests/maschine_mk2_test.cpp`, `tests/test_mk2_protocol.py`, `tests/test_mk2_output.py`, `tests/test_mk2_session.py`, `tests/pad_sensitivity_test.cpp`.

Verified device facts:

| Item | Value |
|---|---|
| USB ID | `17cc:1140` (HID interface, hidraw) |
| Initialisation | No vendor init sequence. Open, configure displays, draw. |
| Input report | `0x01`, 25 bytes |
| Buttons | Bytes 1..7, 48 bits little-endian, fixed `BUTTONS` order |
| Master encoder | Byte 8 low nibble, 0..15 |
| Knobs | Bytes 9..24, eight little-endian `u16`, modulo 1000 |
| Pad report | `0x20`, 65 bytes; two 16-channel scans; `1 + scan*32 + index*2` |
| Pad fields | `pressure = b0 \| ((b1 & 0x0f) << 8)`, `channel = b1 >> 4` |
| Pad slot order | `(12,13,14,15,8,9,10,11,4,5,6,7,0,1,2,3)` |
| Button LEDs | `0x82`, 32 bytes; bytes 1..31 map to `LED_BUTTONS`, 0..127 |
| Group/transport LEDs | `0x81`, 57 bytes; eight groups × RGB duplicated, then transport |
| Pad LEDs | `0x80`, 49 bytes; 16 pads × RGB in `PAD_SLOTS` order |
| Left display | `0xe0`, 265 bytes |
| Right display | `0xe1`, 265 bytes |
| Display header | `[report, 0, 0, chunk*8, 0, 32, 0, 8, 0]`, then 256 data bytes |
| Display chunks | 0..7; each carries 8 rows |
| Display pixels | 16384 per screen, row-major, MSB-first |
| Display packing | Original packs 16384 ASCII `'0'`/`'1'` as one big-endian integer into 2048 bytes |
| Brightness/contrast | Feature reports `0xf8`/`0xf9`, 11 bytes; byte 8 brightness, byte 9 contrast; `HIDIOCGFEATURE`/`HIDIOCSFEATURE` |

Port notes:

- Validate encoder deltas modulo 16/1000; ignore half-wrap.
- Emit button edges only, not repeat states.
- Pad handling needs pressure, release delay (8 ms), retrigger guard (25 ms), peak hold and MK2 cross-talk suppression. Port from `src/controller/mikro_mk1.cpp`/`maschine_mk2.cpp`; do not guess thresholds. The verified map has normal hits around 2511–2881 and light hits around 766–1360; sensitivity 25/100/200 maps to thresholds 1600/100/61.
- The display bytes are **not** a generic image format. Keep a `FrameEncoder` unit with byte-exact golden tests.
- The simulator's JSON event shape is a useful test contract: `{elapsed_ns, kind, raw_control, name, value, monotonic_ns}`.
- Open the hidraw node read-write, non-blocking, and use `HIDIOCGFEATURE`/`HIDIOCSFEATURE` for settings. Do not claim audio/MIDI interfaces.

MVP MK2 acceptance: Section 11.2.

### 6.2 Maschine MK3 — implemented in MVP, hardware-tested later

Reference files:

- `app/mk3_protocol.py` — input decoder, display packet framing, LEDs, feature reports.
- `app/mk3_output.py` — output worker and display transport.
- `app/mk3_usb.py` — libusb display interface claim and bulk transfer.
- `app/mk3_frame_encoder.py` — persistent native frame encoder (original process model).
- `src/mk3_frame_encoder.cpp`, `src/mk3_pixels.cpp` — encoder and pixel compression.
- `app/mk3_display.py`, `app/mk3_graphics.py`, `app/mk3_regions.py`, `app/mk3_state.py`, `app/mk3_style.py`, `app/mk3_theme.py`, `app/mk3_waveforms.py` — colour UI.
- `tests/test_mk3_*` and the CI MK3 encoder integration.

Verified protocol facts to port:

| Item | Value |
|---|---|
| USB IDs | `17cc:1600` (MK3), `17cc:1820` (Maschine+ controller mode) |
| Input report | `0x01`, 42 bytes |
| Buttons | 10 little-endian bytes at 1..10; 48+ bits in `BUTTON_BITS` order |
| Encoders | Byte 11 low nibble + eight `u16` at 12..27; modulo 16/1000 |
| Touch strip | `u16` at offset 30, 0..1024 |
| Pedals | Three `u16` at offset 36 |
| Pad report | `0x02`, 64 bytes; 3-byte entries `(raw, kind/value-high, value-low)` |
| Pad slots | Same physical order tuple; raw channel 0..15 |
| LED reports | `0x80` (first 62 LEDs) and `0x81` (remaining 41), values 0..127 |
| Display | 480×272 RGB565, two displays |
| Display packet | `0x84`; 8-byte header + `u16 x,y,w,h` + data + trailer; bulk endpoint 4 |
| Display transport | libusb claim interface 5 for MK3 (`0x1600`), interface 6 for Plus (`0x1820`) |
| Display settings | `0xf8`/`0xf9`, 11 bytes; same brightness/contrast concept |
| Compression | `app/mk3_pixels.py`; full-frame fallback is used until rectangle framing is physically verified |

Port notes:

- MK3 input/LEDs go through **hidraw**; displays go through **libusb bulk** on a separate interface. Both transports are needed in one driver. Use `hidapi` + `rusb`.
- Never claim the audio/MIDI/DFU interfaces.
- Implement the frame encoder in Rust and compare against `src/mk3_frame_encoder.cpp` output for fixed frames. The original keeps rectangle framing disabled in hardware fallback; do the same until verified.
- MK3 has a 480×272 canvas and colour roles. Port the renderer on top of `tiny-skia`, but do not block the MVP on pixel-perfect colour UI. The MVP needs the protocol + a test card.
- MK3 hardware acceptance is deferred. Do not claim it works on hardware without a unit. Unit tests and golden frames are the bar for the MVP.

### 6.3 Controller family

- Design the trait for MK1, Mikro MK1/MK2, MK3, Maschine+ and JAM, but implement only MK2/MK3 in the MVP.
- The original has separate sessions and protocols; use them as references when a model is added.
- Do not copy the Python process-per-controller model. One driver instance per connected controller, all in the same binary.

---

## 7. Audio engine plan

### 7.1 MVP audio path

The MVP must prove the full chain without porting the whole DSP:

- `cpal` output stream, default device, 48 kHz, 256-frame blocks, stereo.
- Device selection from config; print available devices with `machinista devices`.
- A 440 Hz sine test tone for 2 seconds, gain-limited.
- One bundled synthetic WAV (created for tests, not a personal sample) mapped to pad 1.
- Pad hit starts playback; pad off or panic stops it.
- A meter/status event back to the control thread.
- No allocation, lock or file I/O in the callback; samples are preloaded.

Exit criterion: on both bare ALSA and PipeWire, a pad press plays the WAV and the test tone runs without xruns or dropouts.

### 7.2 Sampler

Port the sampler model from `app/sampler.py`, `app/sample_edit.py`, `app/slicing.py`, `app/audio_loop.py`, `src/audio/voice_dsp.hpp`, `src/audio/recorder.hpp`.

- 16 pads, layered zones, start/end frames, gain, pitch, velocity, loop modes, one-shot/hold.
- WAV decode on the control thread with `hound`; MP3/other import with `symphonia` or the optional ffmpeg path.
- Resampling with `rubato`; precompute pitch ratios; do not resample in the callback.
- `.f32` caches can be regenerated; never rewrite source WAVs.
- Slice detection and non-destructive chopping later, matching `app/slicing.py`.
- Audio loops and bounce-to-pad later, matching `app/audio_loop.py`.
- Recording: `cpal` input or `alsa` capture; WAV writer; monitoring; no `arecord` subprocess.

### 7.3 Sequencer and transport

Port from `app/timing.py`, `app/sequencer_clock.py`, `app/native_sequence.py`, `app/pattern_editor.py`, `app/clip_arranger.py`, `src/audio/sequence.hpp`, `src/audio/transport.hpp`.

- Internal resolution 96 PPQ; tempo 40–240; swing, count-in, quantization.
- Sample-accurate event scheduling in the audio callback; no per-event allocation.
- Patterns, scenes, song order, clip arrangement and automation lanes.
- Transport commands from the control thread via the command ring; status back via the meter/status ring.
- MIDI clock conversion 24 PPQ → 96 PPQ later. MVP only sends/receives notes.

### 7.4 Synth, effects, mixer, routing

Port from `src/audio/synth.hpp`, `synth_specs.inc`, `synth_waves.hpp`, `native_effects.hpp`, `native_effect_specs.inc`, `live_fx.hpp`, `ducktor.hpp`, `latency_compensation.hpp`, `render_pool.hpp`, plus `app/mixer.py`, `app/routing.py`, `app/layout.py`, `app/performance.py`, `app/live_fx.py`, `app/ducktor.py`.

- Port one algorithm at a time, each with an offline golden test.
- Keep the 256-frame DSP block and the original bus/slot identities.
- Preserve the 16 groups + master layout, two sends, pre/post routing, sidechain Ducktor.
- The built-in synth: 4 oscillators, 32 voices, envelopes, filters, LFOs, pressure, pitch bend, pedal. Port `synth_specs.inc` as generated Rust constants or a build script from the same source of truth.
- Effects: EQ, compressor, limiter, transient, reverbs, delay, modulation, live effects. Use golden renders for each.

### 7.5 Offline export

Port from `app/export_audio.py`, `app/export_mp3.py`, `app/export_midi.py`, `app/export_formats.py`, `src/audio/offline_process.hpp`, `offline_wav.hpp`.

- Render the same graph offline, faster than real time, without opening audio devices.
- WAV/AIFF first; MP3 later with a pure Rust or optional encoder.
- Normalise, clip-protect, preserve stereo balance, support loop lengths.
- The original has `audio_engine --offline-render`; use it to generate golden WAVs for comparison before deleting the C++ engine from the build.
- Compare with a tolerance (peak/RMS/sample difference), not byte-for-byte across compilers.

### 7.6 Pure Rust LV2 host (later, but design now)

This is the highest-risk deferred subsystem. It must be a real host, not a `lilv` wrapper.

- Load plug-in shared objects with `libloading`; find `lv2_descriptor`.
- Parse `manifest.ttl` and plug-in Turtle with `oxttl`/`rio_turtle` (or `oxrdf`).
- Implement the LV2 C ABI structs in Rust: descriptor, handles, ports, features, options.
- Host features: URID map/unmap, options, bounded/fixed block length, log, worker schedule, state.
- Support audio, control, MIDI and atom ports first. No plug-in UIs.
- URID map, atom forge, time information, latency reporting, state save/restore.
- Run the plug-in on the audio thread only for `run()`; all discovery/loading on the control thread.
- Test with the repo's LV2 fixtures (`tests/lv2_time_fixture.cpp`) and optional `swh-lv2`/`mda-lv2` packages.
- Do a small spike in M0/M1: parse one manifest, `dlopen` one plug-in, enumerate ports, run silence. Do not build the full host before the engine exists.
- Security: native plug-ins are trusted code. Document that. No sandbox in the MVP.

---

## 8. Project and data compatibility

The original format is plain JSON with `schema_version: 1` (`app/model.py`). Read it directly; do not invent a new format for the MVP.

Top-level fields to support:

- `name`, `tempo`, `groups`, `scenes`, `song`, `timing`, `groove`, `gain`, `routing`, `bus_layout`.
- `scene_created`, `scene_lengths`, `arp`, `repeat_presets`, `sampling`.
- `master_automation`, `arrangement_automation`, `arrangement` (clip mode).
- Group: `pads[16]`, `patterns`, sparse `events`, `extra_events`, `pattern_lengths`, `pattern_created`, `automation`, `performance`, `plugins`, `macros`, `routing`.
- Pad/track: sample path, start/end frames, gain, mute, solo, name, source, note, channel, plug-ins (including LV2 state paths), sampler, routing, audio loop.
- Scenes: one pattern index or `null` per group. Song: scene-index list. Clips: `{id, group, pattern, start, length, offset}`.
- Automation lanes: key `"pattern:bus:kind:slot:key"`; lane `{base, points, enabled}`.

Rules:

- `serde` structs with `#[serde(default)]`; preserve unknown fields (use `#[serde(flatten)] extra: serde_json::Map<String, Value>` where needed) so a newer app does not destroy data.
- Read and write the same format through the MVP. Add `schema_version` migrations only when the model genuinely changes.
- Samples are WAV paths relative to the project. Do not copy or rewrite them on load. Regenerate `.f32` caches in the cache directory.
- Presets: `Preset.json` wrappers `{format:"Machinista-preset", version:1, kind, name, project}`; bank sounds are `.sound` JSON. Read them with the same structs.
- Round-trip test: load every project fixture, save, reload, compare semantically (not byte order). Run the original Python model tests as an oracle where useful.
- Do not silently drop `plugins`, `automation`, `arrangement` or unknown fields. If a field is not implemented, preserve it and report "loaded but not editable yet".

---

## 9. Browser page and system services

The browser page is **not** in the MVP. Keep the original `web/` assets and port the server later.

- Serve `web/` with `axum`/`tower-http`; keep the existing HTML/JS/CSS.
- Bind `127.0.0.1` by default; LAN access is opt-in with a token or password.
- Port the request set from `app/web_server.py`, `app/web_*.py`: files, projects, sets, sounds, soundfonts, stems, synth, plug-in banks/controls, virtual JV.
- Use the same token header (`X-Machinista-Token`) and path validation rules.
- Do not run the web server in the MVP. No network listener on first launch.
- Defer Wi-Fi, Bluetooth MIDI, power, updater, stem jobs and LV2 management. When added, use D-Bus only if the service exists; otherwise print clear manual instructions.
- The web server must never import or mutate the audio thread directly. It sends commands through the control thread.

---

## 10. Packaging and distribution

### Targets

- x86_64 and aarch64.
- glibc 2.35+ baseline: Ubuntu 22.04+, Fedora 36+, current Arch.
- No musl/Alpine promise in the MVP; document the limitation.

### Artifacts

MVP:

- `cargo build --release` single binary.
- `install.sh` that installs the binary, desktop entry, udev rule and optional user unit.
- udev rules for `17cc:1140` (MK2) and `17cc:1600`/`17cc:1820` (MK3/Plus) with `TAG+="uaccess"`.

After MVP:

- AppImage.
- `.deb` via `cargo-deb`.
- `.rpm` via `cargo-generate-rpm`.
- Flatpak later, with a clear explanation of raw HID and audio permissions.

### Install behaviour

- Install to `/usr/local/bin` or a user prefix; do not require a `machinista` user.
- Use XDG directories for config, data, state and cache.
- `machinista devices` lists ALSA playback/capture and MIDI ports.
- `machinista doctor` checks: udev rule, hidraw permissions, ALSA/PipeWire, controller presence, config paths.
- Never install root daemons in the MVP. Optional systemd **user** unit only.
- GPLv3 source offer and licence file in every artifact.

---

## 11. Testing and validation

### 11.1 Test pyramid

1. **Unit tests** — protocol encode/decode, display packing, project serde, timing, DSP math.
2. **Golden tests** — report bytes and display frames compared with fixtures generated from the original implementation.
3. **Replay tests** — feed recorded input reports through the real driver and assert the event stream.
4. **Offline audio tests** — render a known project/test tone and compare with the C++ oracle within tolerance.
5. **Integration tests** — engine + controller + project in one process, no hardware.
6. **HIL tests** — the real MK2 attached; interactive checklist and soak.
7. **CI matrix** — Ubuntu 22.04, Ubuntu 24.04, Fedora, Arch container; x86_64 build; aarch64 cross-build.

Use `insta` for snapshots, `proptest` for parser/fuzz-ish cases, and `criterion` for timing-sensitive benchmarks. No hardware in CI.

### 11.2 MK2 hardware acceptance (the MVP gate)

Preconditions:

- MK2 connected as `17cc:1140`.
- udev rule installed, or the user has read/write access to the hidraw node.
- No original app or diagnostic HID tool is running.
- PipeWire and bare ALSA paths both tested (at least one each on the test machine).

Procedure:

1. **Enumerate**
   `machinista devices` and `machinista probe mk2 --info`.
   Expected: device found, report IDs/lengths printed, no open failure.

2. **Displays**
   `machinista probe mk2 --displays`.
   Expected: both 256×64 screens show a readable test card: "MACHINISTA RUST", "MK2 OK", a checkerboard, left/right labels. Brightness/contrast change and persist across a reconnect.

3. **Controls**
   `machinista probe mk2 --controls`.
   Expected: every one of the 48 buttons, all 9 encoders and all 16 pads is logged exactly once per press/turn; no stuck or duplicate edges; encoder direction correct; pad pressure visible.
   Acceptance: the operator marks every control seen.

4. **LEDs**
   `machinista probe mk2 --leds`.
   Expected: each button/group/pad light is identified in turn; colours match the original mapping; no flicker storm.

5. **MIDI**
   Connect an external keyboard; `machinista probe midi`.
   Expected: note on/off, velocity and channel are shown; output notes reach the keyboard/gear.

6. **Audio**
   `machinista probe audio`.
   Expected: 440 Hz test tone, then a bundled synthetic WAV on pad 1; stop/panic works; no xruns over 10 minutes; audio remains responsive while displays update.

7. **Project round-trip**
   `machinista import-project <fixture>` then save to a temp path; reload.
   Expected: song name, tempo, groups, patterns, scenes, samples and unknown fields survive.

8. **Soak and hotplug**
   `machinista probe mk2 --soak 30m`.
   Unplug and replug during the run.
   Expected: no panic, no stuck note, controller reconnects within 2 seconds, audio survives, memory stable.

9. **Capture fixtures**
   Record the raw input stream to `fixtures/mk2/session-YYYYMMDD.jsonl` (no personal data).
   Add it to the replay suite. Compare with `captures/maschine-mk2-hardware-map.json` and `tools/mk2_sim.py`.

10. **Original oracle**
    Run the original `build/mk2_monitor`/`tools/mk2_sim.py` on the same machine to confirm the device and report shapes while developing. The Rust app must not depend on them at runtime.

Pass criteria: all ten steps pass, and the Rust binary is the only thing needed at runtime.

### 11.3 MK3 validation

- Unit/golden tests must pass for the 42-byte input report, 64-byte pad report, LED reports and 480×272 frame packets.
- Compare frame bytes with `src/mk3_frame_encoder.cpp` for fixed frames; compare a full-frame fallback with the Python encoder.
- Hardware acceptance is deferred until an MK3 is available. Record it as an open risk; do not claim MK3 support in release notes before it is tested.
- The MVP code path must compile and be selectable with `machinista probe mk3`; it should fail with a clear "no MK3 found" message, not a panic.

### 11.4 Audio validation

- Generate golden WAVs from the original C++ engine with `--offline-render` for: test tone, one sample, synth patch, one effect chain, one live-FX chain.
- Compare Rust renders: peak, RMS, max sample difference, and a spectrogram sanity check.
- Test both 48 kHz and 44.1 kHz; 256-frame blocks; mono and stereo; device open/close; underrun counters.
- Test on bare ALSA and PipeWire-through-ALSA. Record latency and xruns.
- Stress: hold 16 pads, run the sequencer, update displays, for 30 minutes; no audio-thread allocations (verify with a counter/telemetry) and no xruns.

### 11.5 Project and preset validation

- Use every original project fixture under `tests/` and the sample project in `projects/` if present.
- Round-trip semantics, not formatting.
- Preserve unknown fields.
- Reject invalid values with the same limits as the original (tempo 40–240, pad counts, pattern lengths, schema version).
- Test reading a project saved by the original app, and reading a project saved by Rust back in the original Python app (until the Python app is retired). This is the strongest compatibility check.

---

## 12. Milestones and MVP

Do not implement milestones in parallel. Each milestone must be demoable and leave the repository green.

### Phase 0 — Plan and oracle (before code)

Deliverables:

- `PLAN.md` with the milestone breakdown, task list, risks and acceptance criteria.
- A built original app/native engine and a way to run its tests (Python unittest + CTest).
- A protocol fixture plan and a hardware test log template.
- A crate skeleton with CI, `cargo fmt`, `clippy -D warnings`, `cargo test`, `cargo deny`.
- A decision record for any new question that arises.

Exit: the owner can see the plan, the oracle builds, and the first PR is scoped to "probe".

### Milestone 0 — Hardware spike

Deliverables:

- Rust workspace and `machinista` binary.
- MK2 enumeration and open/close, with clear permission errors.
- Input decode for report `0x01` (buttons/encoders) and `0x20` (pads).
- Display test card on both screens (`0xe0`/`0xe1`).
- LED test patterns (`0x82`/`0x81`/`0x80`).
- `probe mk2` commands; replay fixture from a real MK2.
- MK3 protocol module + unit/golden tests (no hardware claim).
- MIDI note in/out via `midir`.
- Unit tests for every report encoder/decoder; no audio yet.

Exit: displays and every MK2 control are demonstrated on the real device. This is the risk-retirement milestone.

### Milestone 1 — MVP

Deliverables:

- Milestone 0 plus:
- `cpal`/ALSA output, test tone, one synthetic WAV on pad 1, panic.
- Hotplug recovery and 30-minute soak.
- Project read/save round-trip for `schema_version: 1` (CLI, no editor).
- `machinista devices`, `doctor`, `probe audio`, `probe midi`.
- Release binary + `install.sh` + udev rule + optional user unit.
- Documentation: build, install, device permissions, test log.

Exit: Section 11.2 passes on the MK2; the binary runs on at least Ubuntu 22.04, Fedora and Arch (VM/container is fine for the latter two).

### Milestone 2 — Song model and sequencing

- Full project model, patterns, scenes, song, clips, automation, presets.
- 16-pad sampler with velocity, pitch, zones, loops; sample import.
- 96-PPQ sequencer, transport, count-in, swing, metronome.
- MIDI clock in/out; external keyboard.
- Browser page server starts (read-only library first).
- `.deb`/`.rpm`/AppImage packaging.

Exit: load an original project, play its patterns, save it, reopen it, and the original app still reads the saved file.

### Milestone 3 — Mixer, synth, effects

- Mixer/routing, groups, sends, master.
- Built-in synth and factory patches.
- Native effects, live effects, Ducktor.
- Offline export WAV/AIFF; golden audio tests.
- Performance and latency budget documented.

Exit: a song with synth, samples and effects renders offline within tolerance of the C++ engine.

### Milestone 4 — Recording, export, browser editing

- Audio recording and monitoring.
- MP3 export (or optional encoder).
- Full browser page: files, projects, kits, sounds, synth editor.
- Autosampler, slicing, audio loops.
- Optional stem separation behind a feature flag.

Exit: a user can record, arrange, mix, export and manage files without the original app.

### Milestone 5 — LV2, MK3 hardware, remaining controllers

- Pure Rust LV2 host and plug-in browser/editor data.
- MK3 hardware validation and colour UI parity.
- MK1, Mikro MK1/MK2, Maschine+, JAM as the hardware becomes available.
- Flatpak, aarch64 release, Pi feature-gated build.
- Parity audit against the original feature list.

Exit: the parity matrix is signed off, or the remaining gaps are explicitly accepted.

### MVP definition (short)

A user on a mainstream Linux desktop can install the Rust binary, plug in a Maschine MK2, see both screens, use every pad/button/encoder, see the LEDs, play one sample from pad 1, hear a test tone, use an external MIDI keyboard, load and save an existing project, and run for 30 minutes without a crash. MK3 is implemented and unit-tested but not hardware-claimed.

---

## 13. Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Pure Rust LV2 host is large and subtle | Blocks parity; could destabilise audio | Spike early; isolate crate; port one plug-in fixture at a time; no UI; keep behind a feature until proven. |
| DSP parity with C++ | Sound differences, regressions | Golden renders from the C++ oracle; port one algorithm at a time; tolerance-based tests. |
| MK3 has no test unit | Silent protocol errors | Port from original code; golden frame tests; mark hardware acceptance deferred; do not claim support. |
| PipeWire/ALSA latency differences | Crackles, device conflicts | `cpal` device picker; test both; expose buffer/queue settings; native PipeWire later. |
| HID permissions and hotplug | "Device not found" | udev `uaccess` rule; `doctor` command; enumerate `/sys`; clear errors; reconnect loop. |
| Real-time safety mistakes | Dropouts, hangs | No alloc/lock/log in callback; bounded queues; stress tests; telemetry counters. |
| Project compatibility drift | Users lose songs | Serde defaults, unknown-field preservation, round-trip fixtures, original-app read-back. |
| Scope creep | No MVP | Milestone gates; defer LV2/stems/web/updater; one vertical slice at a time. |
| Rust dependency/licence churn | Build breaks, licence conflict | Pin `Cargo.lock`; `cargo deny`; prefer mature crates; document optional C deps. |
| aarch64 cross-build issues | No Pi/ARM release | CI cross-build; native build on a Pi later; feature-gate Pi code. |
| AppImage/Flatpak permissions | Install friction | Tarball + install script first; AppImage includes a udev installer; Flatpak later. |
| GPL compliance | Legal | Keep GPLv3, notices, source offer; audit third-party assets and crates. |

---

## 14. Instructions for the implementing agent

### 14.1 Plan first

Before the first line of application code:

1. Read this document fully.
2. Read the original files in Appendix A.
3. Build the original C++ engine and run the Python/C++ tests. You need the oracle.
4. Write `PLAN.md`: milestones, tasks, dependencies, risks, acceptance commands, hardware test log template.
5. Create the workspace skeleton and CI. Make `cargo test`, `clippy` and `fmt` pass with a trivial crate.
6. Implement `probe mk2 --info` and `--displays` first. Do not start with the song model, the synth or LV2.
7. Get the owner to run the MK2 acceptance checklist before expanding scope.

### 14.2 Working rules

- **Original code is the specification.** Every protocol constant, project field and DSP formula must be traceable to a file in the original checkout. Cite it in a comment or test.
- **Never guess bytes.** Run the original tool, capture the report, and add a fixture.
- **Vertical slices.** Each PR must be demoable: a command the owner can run, an expected output, and a test.
- **No Python/C++ in the new app.** System C libraries at the Linux boundary are allowed. The LV2 host is Rust; LV2 plug-ins are loaded at runtime.
- **No fixed Pi paths or identities.** XDG dirs, per-user config, udev `uaccess`.
- **No root daemons in the MVP.** Optional systemd **user** unit only.
- **No network listener by default.** The browser page binds localhost and is opt-in.
- **No secrets or personal assets.** Test samples are synthetic or explicitly cleared.
- **Real-time discipline.** Audio callback: no allocation, locks, file I/O, logging, controller access or `println!`.
- **Error messages are product.** A missing controller, permission denied, or missing audio device must say what to do next.
- **Tests are the contract.** Protocol golden tests, project round-trip tests and offline audio comparisons are not optional.
- **Keep the licence.** GPLv3-or-later, notices, source offer.

### 14.3 Definition of done per milestone

- Acceptance commands in this document pass.
- Unit/integration/golden tests pass in CI.
- `cargo fmt --check`, `clippy -D warnings`, `cargo deny check`, `cargo test` pass.
- The hardware log is filled in (or explicitly marked "deferred" with a reason).
- The README has build, install, run and troubleshooting instructions.
- No known regression in project compatibility.
- The owner has seen a demo and signed off.

### 14.4 What not to do

- Do not port the Python process architecture, the text command pipe, or the multiprocessing renderer.
- Do not start with LV2, stem separation, the updater, Wi-Fi, Bluetooth or the browser page.
- Do not copy the C++ DSP wholesale without golden tests.
- Do not invent a new project format in the MVP.
- Do not claim MK3 hardware support without an MK3 test unit.
- Do not add a native desktop GUI.
- Do not make the app require systemd, NetworkManager, Samba, APT or a `machinista` user.
- Do not add unbounded queues, blocking I/O or logging to the audio callback.

---

## 15. Open questions and assumptions

Resolve these before the milestone that depends on them.

| # | Question / assumption | Needed by | Current assumption |
|---|---|---|---|
| O1 | Is a separate `machinista-rs` repository acceptable? | Phase 0 | Yes; keep the original read-only as the oracle. |
| O2 | Is GPLv3-or-later acceptable for the rewrite? | Phase 0 | Yes; legally required for a derivative. |
| O3 | When will an MK3 unit be available? | M1/M5 | Implement and golden-test now; hardware acceptance later. |
| O4 | Are Ubuntu 22.04, Fedora 36+ and Arch the required distro set? | M1 | Yes; glibc 2.35+; no Alpine/musl promise. |
| O5 | Should the browser page stay HTML/JS/CSS, or be rewritten in Rust/WASM later? | M4 | Keep the existing assets; Rust serves them. |
| O6 | Is stem separation required at all? | M4/M5 | Optional; keep behind a feature; decide after core parity. |
| O7 | Should Pi GPIO/I2S/HAT support be preserved? | M5 | Yes, behind `platform-pi`; generic Linux is the default. |
| O8 | Should the original Python app remain runnable for read-back compatibility tests? | M1 | Yes, as a test oracle only; never a runtime dependency. |
| O9 | Is 48 kHz the default sample rate, with 44.1 kHz supported? | M1 | Yes; configurable; test both. |
| O10 | Should the release binary be named `machinista`? | M1 | Yes. |

---

## 16. Decision log (inline ADRs)

### ADR-001 — Pure Rust audio engine
**Status:** accepted. **Context:** the C++ engine is the largest component and the main build/portability cost. **Decision:** rewrite in Rust; no C++ build in the new app. **Consequences:** long DSP port; golden tests required; one toolchain and one binary. **Alternatives:** keep C++ behind FFI (faster, two runtimes), hybrid (transitional).

### ADR-002 — Controller is HID; MIDI is external gear
**Status:** accepted. **Context:** the MK2/MK3 control surface is USB HID; MIDI is a separate protocol. **Decision:** implement a controller HID layer and a separate MIDI layer. **Consequences:** correct protocol; MIDI clock is a sequencing concern. **Alternatives:** treating the controller as MIDI (wrong).

### ADR-003 — One process, focused threads
**Status:** accepted. **Context:** the original uses subprocesses because of Python/C++. **Decision:** one binary; audio/control/display threads; typed channels. **Consequences:** simpler deployment, stricter real-time discipline. **Alternatives:** keep a separate engine process (isolation, but more IPC).

### ADR-004 — Preserve the existing project format
**Status:** accepted. **Context:** users have existing songs, presets and samples. **Decision:** read/write `schema_version: 1` in the MVP; preserve unknown fields. **Consequences:** serde compatibility work; no new format until the model stabilises. **Alternatives:** new format with an importer (cleaner, but strands users).

### ADR-005 — cpal/ALSA first, PipeWire later
**Status:** accepted. **Context:** desktops use PipeWire; bare Pi uses ALSA. **Decision:** cpal/ALSA with a device picker; native PipeWire/JACK later. **Consequences:** works everywhere first; latency tuning later. **Alternatives:** PipeWire-first (better desktop, less universal).

### ADR-006 — MK2 hardware gate, MK3 code-complete
**Status:** accepted. **Context:** only an MK2 is available for testing. **Decision:** MVP hardware sign-off is MK2; MK3 is implemented and golden-tested, hardware-deferred. **Consequences:** honest claims; MK3 risk tracked. **Alternatives:** MK2-only MVP (smaller), MK3 must be validated (needs hardware).

### ADR-007 — Pure Rust LV2 host
**Status:** accepted. **Context:** the owner wants no `lilv` dependency. **Decision:** implement the LV2 host in Rust; load plug-in `.so` files at runtime. **Consequences:** highest-risk subsystem; isolate and defer; spike early. **Alternatives:** `lilv` wrapper (mature, faster), no LV2 (drops parity).

### ADR-008 — No desktop GUI
**Status:** accepted. **Context:** the controller is the instrument; the browser page handles files/editing. **Decision:** no native GUI; later serve the existing web assets from Rust. **Consequences:** fewer toolkit dependencies; browser page is the desktop surface. **Alternatives:** native GUI (more work, another UI).

### ADR-009 — Packaging baseline
**Status:** accepted. **Context:** "any Linux" needs a concrete target. **Decision:** x86_64 + aarch64, glibc 2.35+, AppImage/deb/rpm first, Flatpak later. **Consequences:** clear support matrix; musl and Flatpak deferred. **Alternatives:** Flatpak-first, source-only, one distro.

### ADR-010 — GPLv3-or-later
**Status:** accepted. **Context:** the original is GPLv3. **Decision:** the rewrite stays GPLv3-or-later. **Consequences:** source offer, notices, compatible dependencies. **Alternatives:** none lawful for a derivative.

---

## Appendix A — Original files to read first

Read these before implementing the related milestone.

**Architecture and behaviour**
- `README.md`, `docs/ARCHITECTURE.md`, `docs/BUILD.md`, `docs/INSTALL.md`, `docs/HARDWARE_TARGETS.md`, `LOCAL-X86.md`.
- `FEATURE.md` (this file), `floorplan/architecture.json`, `floorplan/index.html`.

**MK2**
- `app/mk2_protocol.py`, `app/mk2_session.py`, `app/mk2_output.py`, `app/mk2_display.py`, `app/mk2_encoders.py`, `app/mk2_settings.py`, `app/pad_sensitivity.py`.
- `src/controller/maschine_mk2.cpp`, `src/controller/maschine_mk2.hpp`, `tools/mk2_monitor.cpp`, `tools/mk2_sim.py`.
- `captures/maschine-mk2-hardware-map.json`, `tests/maschine_mk2_test.cpp`, `tests/test_mk2_protocol.py`, `tests/test_mk2_output.py`, `tests/test_mk2_session.py`, `tests/pad_sensitivity_test.cpp`.

**MK3**
- `app/mk3_protocol.py`, `app/mk3_output.py`, `app/mk3_usb.py`, `app/mk3_frame_encoder.py`, `app/mk3_display.py`, `app/mk3_graphics.py`, `app/mk3_regions.py`, `app/mk3_state.py`, `app/mk3_style.py`, `app/mk3_theme.py`, `app/mk3_waveforms.py`.
- `src/mk3_frame_encoder.cpp`, `src/mk3_pixels.cpp`, `tests/test_mk3_*`.

**Audio engine and DSP**
- `tools/audio_engine.cpp` (commands, `--offline-render`, `--plugins`, `--synth-prepare`).
- `src/audio/synth.hpp`, `synth_specs.inc`, `synth_waves.hpp`, `voice_dsp.hpp`, `native_effects.hpp`, `native_effect_specs.inc`, `live_fx.hpp`, `ducktor.hpp`, `sequence.hpp`, `transport.hpp`, `audio_loop.hpp`, `recorder.hpp`, `offline_process.hpp`, `offline_wav.hpp`, `render_pool.hpp`, `latency_compensation.hpp`, `lv2_host.hpp`, `lv2_worker.hpp`, `midi_output.hpp`, `audio_device.h`.
- `app/audio.py`, `app/runtime_audio.py`, `app/native_sequence.py`, `app/timing.py`, `app/sequencer_clock.py`, `app/sampler.py`, `app/sample_edit.py`, `app/slicing.py`, `app/audio_loop.py`, `app/export_audio.py`, `app/export_mp3.py`, `app/export_midi.py`, `app/midi.py`, `app/midi_sync.py`, `app/devices.py`, `app/routing.py`, `app/layout.py`.

**Project and presets**
- `app/model.py`, `app/storage.py`, `app/presets.py`, `app/sound_library.py`, `app/banks.py`, `app/sample_set_editor.py`, `app/relink.py`, `app/assets.py`.
- Project/preset fixtures under `tests/`, `projects/`, `presets/`.

**Web and services (for later)**
- `tools/web_ui.py`, `app/web_server.py`, `app/web_*.py`, `web/`.
- `tools/power_service.py`, `tools/update_service.py`, `tools/ble_midi_service.py`, `app/network_manager.py`, `app/lv2_manager.py`, `app/lv2_client.py`.

**Build and tests**
- `CMakeLists.txt`, `requirements-dev.txt`, `.github/workflows/ci.yml`.
- `tests/` (244 source files: 218 Python, 22 C++, 4 Node, plus fixtures).

---

## Appendix B — Known constants and commands

### MK2 quick reference

```
USB ID:            17cc:1140
Input buttons:      report 0x01, 25 bytes; bytes 1..7 = 48 bits LE
Master encoder:     byte 8 low nibble, 0..15
Knobs:              bytes 9..24, eight u16 LE, modulo 1000
Pads:               report 0x20, 65 bytes; two scans; slot order
                    (12,13,14,15,8,9,10,11,4,5,6,7,0,1,2,3)
Button LEDs:        0x82, 32 bytes
Group/transport:    0x81, 57 bytes
Pad LEDs:           0x80, 49 bytes
Left display:       0xe0, 265 bytes; header + 256 bytes per chunk
Right display:      0xe1, 265 bytes
Display chunks:     0..7; 8 rows each; 16384 pixels, MSB-first
Brightness/contrast:0xf8/0xf9, 11 bytes; byte 8 brightness, byte 9 contrast
```

### MK3 quick reference

```
USB IDs:            17cc:1600 (MK3), 17cc:1820 (Maschine+ controller mode)
Input:              report 0x01, 42 bytes; 48+ buttons; 9 encoders;
                    touch strip at 30; three pedals at 36
Pads:               report 0x02, 64 bytes; 3-byte entries
LEDs:               0x80 + 0x81, 103 values, 0..127
Display:            480x272 RGB565; packet 0x84; 8-byte header +
                    u16 x,y,w,h + data + trailer; bulk endpoint 4;
                    interface 5 (0x1600) / 6 (0x1820)
Display settings:   0xf8/0xf9, 11 bytes
Transport:          input/LEDs via hidraw; display via libusb bulk
```

### Useful original commands

```sh
# Original build and tests
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Debug
cmake --build build --parallel 4
ctest --test-dir build --output-on-failure
python3 -m unittest discover -v -s tests

# Original offline audio oracle
build/audio_engine --offline-render ...   # see tools/audio_engine.cpp and app/export_audio.py
build/audio_engine --plugins              # LV2 inventory
build/audio_engine --synth-prepare ...    # wave preparation

# Original controller tools (do not run at the same time as the app)
build/mk2_monitor --live /dev/hidrawN
build/mk2_monitor --replay ...
python3 tools/mk2_sim.py                  # browser simulator

# New Rust app (target)
cargo run -p machinista-app -- devices
cargo run -p machinista-app -- doctor
cargo run -p machinista-app -- probe mk2 --info
cargo run -p machinista-app -- probe mk2 --displays
cargo run -p machinista-app -- probe mk2 --controls
cargo run -p machinista-app -- probe mk2 --leds
cargo run -p machinista-app -- probe audio
cargo run -p machinista-app -- probe midi
cargo run -p machinista-app -- probe mk2 --soak 30m
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
```

---

## Appendix C — Starter task list

Use this as the first `PLAN.md` backlog. Adapt, do not blindly copy.

**Phase 0**
- [ ] Read Appendix A files and write a one-page architecture summary.
- [ ] Build original engine/tests; record the exact commands and versions.
- [ ] Create `PLAN.md`, risk register and hardware test log.
- [ ] Create workspace, CI, `rust-toolchain.toml`, `cargo deny`.
- [ ] Write the protocol fixture plan (MK2 input, displays, LEDs; MK3 frames).
- [ ] Create synthetic test WAV and test project fixtures.

**Milestone 0**
- [ ] `machinista devices` and `doctor`.
- [ ] MK2 enumerate/open/close; permission error text.
- [ ] MK2 input report `0x01` decoder + golden tests.
- [ ] MK2 pad report `0x20` decoder + pressure tests.
- [ ] MK2 display encoder `0xe0`/`0xe1` + test card + golden tests.
- [ ] MK2 LED encoder `0x82`/`0x81`/`0x80` + tests.
- [ ] `probe mk2` commands; replay transport; real-hardware log.
- [ ] MK3 protocol module + golden frame tests (no hardware claim).
- [ ] MIDI note in/out via `midir`.
- [ ] Hotplug/reconnect loop.

**Milestone 1 (MVP)**
- [ ] cpal output, device picker, test tone.
- [ ] WAV preload + pad 1 playback + panic.
- [ ] 30-minute soak and xrun counters.
- [ ] Project serde read/save round-trip with unknown-field preservation.
- [ ] `probe audio`, `probe midi`, `probe mk2 --soak`.
- [ ] Release binary, `install.sh`, udev rule, optional user unit.
- [ ] Build/install/run/troubleshooting docs.
- [ ] MK2 acceptance checklist signed off.

**Later**
- [ ] 16-pad sampler, sample import, slicing, audio loops.
- [ ] 96-PPQ sequencer, scenes, song, clips, automation.
- [ ] MIDI clock, external gear.
- [ ] Mixer/routing, synth, effects, Ducktor.
- [ ] Offline export, WAV/AIFF/MP3.
- [ ] Browser page and file management.
- [ ] Recording, autosampler, stem separation (optional).
- [ ] Pure Rust LV2 host.
- [ ] MK3 hardware validation; MK1/Mikro/Plus/JAM.
- [ ] AppImage/deb/rpm/Flatpak; aarch64; Pi feature-gated build.

---

*End of FEATURE.md. When this document and the original code disagree, the original code wins for behaviour; this document wins for scope and direction. Record every new decision in the decision log and every new protocol fact as a fixture.*
