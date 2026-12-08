# Architecture (Milestone 0)

The native product is the `machinista` binary. The Dioxus/PocketBase app in this repository is the
review harness and is not shipped (ADR 0010). This note records the thread model, the display
pipeline and the crate boundary the next run inherits.

## Crates

| Crate | Owns | Must not depend on |
| --- | --- | --- |
| `machinista-core` | XDG paths, TOML config, exit codes, logging | any device or UI code |
| `machinista-controller` | `Controller` trait, MK2/MK3 protocol codecs, hidraw/libusb transports, replay | `web`, `shared` |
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
| audio (Milestone 1) | renders audio blocks | allocate, lock, log or touch USB |

A disconnect stops only that controller's workers and releases the fd; the process keeps running.
The hotplug supervisor retries every 1-2 s (`controller.retry_ms`, default 1500) and never
busy-spins (`crates/machinista-app/src/probe/session.rs`).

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
fixtures/ -> machinista-testkit -> golden tests (no hardware needed)
```

## What this run does not have

No audio engine, no song model, no LV2, no browser product page, no package (no install.sh, deb,
rpm, AppImage or Flatpak) and no desktop GUI. MK3 hardware is not validated; its protocol is
golden-tested only. Those arrive in Milestones 1-5 of plan 0121.
