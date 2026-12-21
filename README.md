# Machinista Rust

The native Linux rewrite of **Machinista**: one Rust binary for the Maschine MK2/MK3 controller,
the audio engine, MIDI and the existing project format. The product is controller-first; the
Dioxus/PocketBase application in this repository is the **review harness** (prototypes, Inspect,
comments and `/manage`), not the shipped product. See ADR 0010.

This file is the entry point for a human: setup, configuration and checks. The project is
documented for agents first: `AGENTS.md` holds the rules, `CONTEXT.md` the project context and
changelog, `SPEC/WORKFLOW.md` the enforceable development workflow, `FEATURE.md` the full contract.

## Repositories

- **Application:** https://github.com/soultekArt/machinista-rust - `origin`, public and
  independent. Application changes (the `machinista-*` crates, `FEATURE.md`, prototypes, plans,
  tickets, packaging and this README) go here on a `run/NNNN-<slug>` branch and PR.
- **Template:** https://github.com/BobProf-Coften/web-app-rust - remote `template`. Generic
  template changes (reusable `.agents/skills/`, `AGENTS.md`/workflow machinery and harness fixes
  with no application behavior) go to a branch and PR in the template repository. This repository
  owns its application review harness and preview surfaces (`crates/web`, `crates/shared`,
  app-specific scripts and browser checks) per ADR 0014; the crate dependency boundary stays
  enforced.

## Native app

```bash
cargo run -p machinista-app -- --version
cargo run -p machinista-app -- run        # live MK2 controller core (displays, LEDs, editing, save)
cargo run -p machinista-app -- devices    # controller, audio and MIDI devices
cargo run -p machinista-app -- doctor     # config, logs, hidraw, audio, udev
cargo run -p machinista-app -- run --project fixtures/play/project.json
cargo run -p machinista-app -- play fixtures/play/project.json --seconds 1 --offline /tmp/out.wav
cargo run -p machinista-app -- presets
cargo run -p machinista-app -- serve        # read-only library at http://127.0.0.1:8080
cargo run -p machinista-app -- import-sample fixtures/audio/import/tone-440.mp3 --root /tmp/library
cargo run -p machinista-app -- probe audio --tone
cargo run -p machinista-app -- import-project fixtures/project/full.json
cargo run -p machinista-app -- save-project fixtures/project/full.json /tmp/saved.json
cargo test --workspace
./scripts/check-project-oracle.sh fixtures/project/full.json   # optional, needs the original checkout
```

Milestone 1 is the MVP: the Milestone 0 hardware spike plus a `cpal`/ALSA output path, a 440 Hz
test tone, a synthetic WAV on pad 1, Shift+MUTE panic, a lossless `schema_version: 1` project
round-trip and an `install.sh`. Milestone 2 adds the typed song model and presets, a 16-pad
sampler, the 96-PPQ sequencer/transport, MIDI notes and clock, sample import and the playback
headless commands below. Phase 2.5 adds the live MK2 controller core: the ported Fokus V2 display
renderer and LED rules, group/pad/scene selection, transport/tempo/count-in/metronome, sample and
preset browsing/assignment, STEP/EVENT/pattern-grid editing, real-time recording, scene/song/clip
editing and atomic project save with autosave recovery. The code and golden/replay evidence are
complete; the interactive MK2 pass and the six deferred Milestone 2 rows are recorded in
`docs/hardware-test-log.md` and await the owner. Milestone 3 (mixer, synth, effects, automation,
export) follows, then the full editable browser page in Milestone 4; MK3 hardware remains
unclaimed. The binary is GPL-3.0-or-later; the review harness keeps the template's MIT notice in
`THIRD_PARTY_NOTICES.md`.

### Probes

```bash
machinista probe mk2 --info                       # path, USB id, report ids/lengths, open status
machinista probe mk2 --displays                   # test card on both screens; exits, screens keep it
machinista probe mk2 --controls                   # one line per button edge / encoder step / pad change (Ctrl-C stops)
machinista probe mk2 --leds                       # walks every named light once
machinista probe mk2 --soak 30s                   # summary: events, frames, write errors, reconnects
machinista probe mk2 --replay fixtures/mk2/replay-session.json --controls
machinista probe mk2 --controls --capture fixtures/mk2/session-$(date +%Y%m%d).jsonl
machinista probe mk3 --info                       # no unit: "no MK3 found", exit 2
machinista probe mk3 --frames                     # 480x272 full frames over libusb (needs a unit)
machinista probe midi --list                      # ports; without --list it listens and sends a C4
machinista probe audio --tone                     # 2 s 440 Hz tone on the configured output
machinista probe audio                            # tone, then MK2 pad 1; Shift+MUTE panics
machinista probe audio --soak 10m                 # tone + pad loop with xrun telemetry
machinista probe audio --replay fixtures/mk2/audio-session.json
```

`--replay` takes either the recorded session shape (`{"events": [...]}`, as in
`fixtures/mk2/replay-session.json`) or JSONL raw reports (`{"elapsed_ns":N,"hex":"..."}`), so a
capture made with `--capture` replays through the same decoders. The MK3 has no unit in this run:
its protocol is golden-tested and `probe mk3 --frames` is marked deferred in the hardware log.

### MK2 controller core

`machinista run [--project FILE]` opens `FILE` (or the library's `projects/current.json`, or a new
empty project) and drives the live MK2 session: both displays, LED reports, pads, encoders, the
softkeys, external MIDI notes/clock and audio all share one control loop while the audio callback
only consumes fixed rings. Startup recovers a matching autosave checkpoint, prints missing-sample
warnings and reports `MISSING SAMPLES` on the display. The default library root is
`$XDG_DATA_HOME/machinista` (`projects/`, `samples/`, `presets/`); a project's checkpoints live in
`<project dir>/.autosave/` (so `projects/.autosave/CURRENT.json` for the default project).

#### Screens and controls

| Screen / mode | Open and use | Keys and encoders |
| --- | --- | --- |
| Status / `PAD` | Control home; pads play `group * 16 + pad` with pressure/release | `F1`/`F2`/`F3` select MASTER/GROUP/SOUND; `PAGE LEFT`/`PAGE RIGHT` page the selected scope; `E1-E8` edit the visible fields (level, pan, routing, MIDI, trim); pads select sounds. |
| `GROUP` / `MUTE` / `SOLO` | Press the mode button (temporary or `PIN`) | `GROUP A-H` selects groups; in `MUTE`/`SOLO` pads toggle sounds and `GROUP A-H` toggles groups; held-note releases keep their original slot. |
| `SCENE` | Press `SCENE`; pads select scenes, `SHIFT+F2` opens `SONG`, `SHIFT+F3` opens `PROJECT` | `F2` asks `DUPLICATE SCENE?`, `F3` asks `CLEAR SCENE CLIPS?`; `F1` reports `LOOP ALL SCENES`; `F7`/`F8` page scene banks; master encoder changes scene length (16 steps, 1 step with `SHIFT`). |
| `PATTERN` | Press `PATTERN`; pads choose the current group's pattern slot for the active scene | `E1` pattern length, `E2` grid; `ENTER` opens `PATTERN GRID`; `PATTERN` or release returns. |
| `STEP` | Press `STEP` or `SHIFT+GROUP`; pads toggle banked 16-step cells for the focused pad row | The event route (second softkey) opens `EVENT`, `F3` `DOUBLE`, `F4` `FIX VEL`, `F5` `FOLLOW`, `F7`/`F8` bank; `E1` length, `E2` grid, `E3` base key, `E4` velocity; master encoder seeks. |
| `EVENT` | Event route from `STEP`; pads pick a step in the bank | `F1`/`F2` previous/next, `F3` `DELETE THIS EVENT?`; master left/right picks STEP/VEL/PROB; master encoder edits the field. |
| `PATTERN GRID` / `GRID EDIT` | `ENTER` from `PATTERN` or `EVENTS`; pads pick sounds/pitches | `F1` select, `F2` edit/add, `F3` follow, `F5`/`F6` row up/down, `F7`/`F8` select all/none; encoders edit position/length/pitch/velocity/probability; `ERASE` deletes selected events after confirm; `SHIFT`+pads undo/redo, clear, nudge, transpose, copy/paste. |
| `BROWSE` / `PRESET LOAD` | Press `BROWSE`; `SHIFT+BROWSE` opens preset load (`PAGE LEFT`/`PAGE RIGHT` switch Sound/Group) | `F1` up/back, `F4` prehear, `F8`/`ENTER` open/load/assign; master encoder or `E8` scrolls; preset load `F2`/`ENTER` confirms `REPLACE SOUND?`/`REPLACE GROUP?`, `F1`/`F3` cancels. |
| `TEMPO` / `RECORD SETTINGS` | Press `TEMPO`; `SHIFT+GRID` opens record settings | `TEMPO`: master/E1 edit tempo (1 BPM, 0.01 with `SHIFT`), `F4`/exiting returns. `RECORD SETTINGS`: `F1` metro, `F2` count-in, `F3` back; `E1` metronome level, `E4` count bars, `E5` record quantize. |
| `SONG` | `SHIFT+F2` from `SCENE`; `F8` opens `CLIP ARRANGER` | Master encoder selects; `SHIFT` + master/E8 moves the selected entry; `F1` inserts current scene after selected (`SHIFT+F1` before), `F2` plays/stops Song mode, `F3` confirms `REMOVE SONG ENTRY?`; engine tick advances the song bar/scene. |
| `CLIP ARRANGER` | `F8` from `SONG` | `E1` group, `E2` clip, `E3` start, `E4` length, `E5` pattern, `E6` offset, `E7` grid, `E8` zoom (`SHIFT` fine 24-tick steps where applicable); master encoder selects clips; master/page left/right move the cursor; `F1` back, `F2` add, `F3` copy, `F4` delete confirm, `F5` play/stop, `F6` follow, `F7` scenes, `F8` from song (`REPLACE ARRANGEMENT?` when clips exist). |
| Recording | `REC` arms/disarms; `PLAY`/`RESTART` start/stop; `SHIFT+REC` count-in; `ERASE` held before `REC` enters replace mode; `SHIFT+MUTE` panics | Pad pressure (or fixed velocity) becomes velocity, hits quantize to the grid (or record an `extra_events` tick when quantize is off), hold time becomes gate length; `STOP`/panic finalize/cancel without stuck notes; one undo transaction per take. |
| `PROJECT` | `SHIFT+F3` from `SCENE`; `SHIFT+ALL` saves from any screen | `F1` SAVE writes atomically and reports `PROJECT SAVED`, `F2` LOAD reloads the saved file (asks `RELOAD SAVED PROJECT?` when dirty), `F3` MANAGE reports `MANAGE VIA CLI`. |

Transport and global: `PLAY` toggles play/stop, `STOP` stops, `RESTART` resets and plays,
`CONTROL` returns to `PAD`, `SHIFT+PLAY` toggles the metronome, `SHIFT+MUTE` panics
(`CHOKE ALL NOTES`), `SHIFT+ALL` saves. `ERASE` while replace recording is armed cancels back
to overdub. Errors such as
`SAMPLE UNAVAILABLE`, `INVALID PRESET`, `NO PRESETS`, `SAVE FAILED`, `PROJECT INVALID` and
`AUTOSAVE FAILED` stay on the controller display and never stop playback.

#### Save, autosave and recovery

`SHIFT+ALL` or `PROJECT` `F1` validates the in-memory project and writes it atomically to its
source path (temp file, fsync, rename, directory fsync), preserving unknown fields and the
`schema_version: 1` shape. A failed validation/IO leaves the old file intact and keeps edits,
dirty state and undo history; success clears undo/redo and shows `PROJECT SAVED`. While dirty, the
control loop writes a bounded checkpoint every 60 seconds to
`<project dir>/.autosave/<CURRENT|PROJECT-NNNN>.json` (the `file_id` or `CURRENT`). The envelope
stores the project and the source file's mtime baseline; `load_session`/`run` restore it only when
the baseline still matches, reporting `AUTOSAVE RECOVERED` and keeping the source file unchanged
until an explicit save. Malformed or stale checkpoints are ignored. `AUTOSAVE FAILED` leaves the
edits dirty and playback running. Missing samples are reported as `MISSING SAMPLES` plus console
warnings and playback continues silently for the missing pad.

#### Golden frames and replay fixtures

`fixtures/generate_controller.py` runs the read-only original Fokus V2 renderer and writes 35
controller states under `fixtures/controller/` (state JSON plus both 256×64 raw frame binaries).
Regenerate with:

```bash
MACHINISTA_ORACLE=/home/riban/Apps/machinista \
  /home/riban/Apps/machinista/.venv/bin/python fixtures/generate_controller.py
```

`cargo test -p machinista-controller --test screens_golden` compares every frame byte-for-byte
and checks malformed states; `cargo test -p machinista-app --test controller_session` replays all
controller workflows through the fake audio/output seams; `cargo test -p machinista-audio --test
realtime` guards both 48 kHz and 44.1 kHz render/plan-swap/sampler-swap paths against allocation.
`./scripts/commit-gate.sh` runs `cargo test --workspace`, which includes these golden/replay
suites.

### udev rule

The controller needs read/write access to its hidraw node. The shipped rules use `uaccess` and
nothing else:

```bash
sudo cp packaging/udev/71-machinista-mk2.rules packaging/udev/71-machinista-mk3.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

`machinista doctor` checks whether a matching rule is installed and `devices` prints the exact
rule and reload commands when the node is present but not readable.

### Troubleshooting

| Symptom | Meaning | Fix |
| --- | --- | --- |
| `permission denied for /dev/hidrawN` (exit 2) | the node exists, the rule does not | install the udev rule above and replug |
| `no controller found` (exit 0 for `devices`/`doctor`) | no `17cc:1140` on hidraw | connect the MK2; a missing device is normal |
| `no MK3 found (17cc:1600 or 17cc:1820)` (exit 2) | no MK3/Maschine+ unit | expected in this run; MK3 hardware is deferred |
| `no MIDI ports found` | no external keyboard | connect one; not an error |
| `audio: warn neither PipeWire nor ALSA found` | no sound stack on the machine | install PipeWire or ALSA |
| `no audio output device` (exit 3) | no playback device or the configured name is wrong | `machinista devices`, then fix `audio.device` or the default sink |
| `audio ... lost=true` (exit 3) | the output device disappeared or was reset during the run | reconnect the interface, then rerun `probe audio` |
| `stale hidraw` after a replug | the old node is gone | `probe mk2` retries every 1-2 s and reconnects |
| `serve is loopback-only in Milestone 2` | `--bind` is not `127.0.0.1`/`::1` | use the default loopback bind; LAN auth arrives with the editable browser page in Milestone 4 |
| `cannot bind ...: Address already in use` | another process owns the port | choose `--port <PORT>` or stop the other listener |
| `PROJECT SAVED` never appears / `SAVE FAILED` or `SAVE FAILED: READ-ONLY` | the source path or its `.tmp` sibling is not writable | fix the project path permissions/read-only mount; the in-memory edits and undo history are kept, then retry `SHIFT+ALL` |
| `PROJECT INVALID` | the in-memory project fails validation before writing | fix the offending value (for example the project name); the source file is untouched |
| `AUTOSAVE FAILED` | the `<project dir>/.autosave/` directory cannot be written | edits remain dirty and playback continues; fix the directory and save with `SHIFT+ALL` |
| `AUTOSAVE RECOVERED` at startup | a matching checkpoint from a previous session was restored | listen/review, then `SHIFT+ALL` to write it; the previous source file stays until then |
| `MISSING SAMPLES` | a pad's sample path does not exist | assign a sample via `BROWSE` or fix the path; playback continues without that pad |
| `NO SAVED PROJECT` / `LOAD FAILED` | `PROJECT` `F2` found no readable source file | save once with `SHIFT+ALL`, or check the `--project` path |
| `PLAN UNAVAILABLE` | a live edit left no compilable arrangement (for example empty Clips) | choose a scene/preset or add a clip; the session stays alive |
| `controller: disconnected; waiting for it to return` | HID read/write failed or the MK2 was unplugged | audio keeps playing; replug the MK2; held notes are released and frames/LEDs resend on reconnect |

The MK2 acceptance procedure and its current state are in `docs/hardware-test-log.md`; the thread
model and crate boundary are in `docs/architecture.md`.

### Install

`install.sh` installs the release binary, the udev rules, a desktop entry and the documentation. It
never runs sudo itself: a non-writable prefix prints the exact sudo command instead. The user unit
is installed only with `--user-unit` and is never enabled or started.

```bash
cargo build --release
sudo ./install.sh                                   # /usr/local, udev rules
./install.sh --prefix ~/.local --no-udev --user-unit
./install.sh --prefix ~/.local --no-udev --user-unit --uninstall

# when installed with --user-unit:
systemctl --user daemon-reload
systemctl --user enable --now machinista.service
```

The binary links the system ALSA (`libasound.so.2`) and libusb (`libusb-1.0.so.0`) shared
libraries. deb, rpm and AppImage recipes are built in CI on x86_64 (`scripts/package.sh`);
Flatpak and aarch64 releases stay in Milestone 5.

## Requirements

- Rust with `clippy` and `rustfmt` (`rustup component add clippy rustfmt`)
- ALSA and libusb development headers: `libasound2-dev libusb-1.0-0-dev` (Debian/Ubuntu),
  `alsa-lib libusb` (Arch) or `alsa-lib-devel libusb1-devel` (Fedora)
- `x86_64-linux-musl-gcc` for the local `dx build --web` server bundle (`pacman -S musl` on Arch,
  `apt install musl-tools` on Debian/Ubuntu); the container image already has it
- Dioxus CLI 0.7.10 (`cargo install dioxus-cli --version 0.7.10 --locked`); the browser checks
  find it under `$CARGO_HOME/bin` even when that directory is not on PATH
- Podman + `podman-compose` (see `SPEC/setup/rust-htmx-pocketbase-blueprint.md` section 2 for
  platform install notes)
- Node.js (the Playwright browser checks)
- GitHub CLI (`gh`), authenticated (`gh auth login`): `close-run` pushes the run branch and opens
  its pull request

On macOS: `brew install podman podman-compose`, `podman machine init && podman machine start`.
`./scripts/check-toolchain.sh` verifies all of them and prints what to install when something is
missing; `./scripts/check-toolchain.sh --setup` additionally installs Playwright + Chromium.

## Quick start

```bash
git clone https://github.com/soultekArt/machinista-rust.git && cd machinista-rust
./scripts/check-toolchain.sh        # tools present? exit 0 means yes (--setup installs Playwright)
npm ci                              # node modules for the browser checks
./scripts/dev-stack.sh              # host preview :3001 (incremental) + PocketBase :8090 + library server :8081
```

Review the app at `http://127.0.0.1:3001`. The shared top menu reaches every preview page:

| Page | URL | What to test |
| --- | --- | --- |
| Dashboard | `http://127.0.0.1:3001/` | status surface, roadmap, checklist, prototype links |
| Manage | `http://127.0.0.1:3001/manage` | first-run setup/sign-in and the content editor |
| Library | `http://127.0.0.1:3001/library` | real read-only library via the native `machinista serve` proxy (fixture samples, project, presets, audio preview/Range) |
| Probe | `http://127.0.0.1:3001/probe` | controller probe spec inside the shared app bar |

Preview shell: **Prototype**, **Inspect**, Desktop/Tablet/Mobile. PocketBase dashboard:
`http://127.0.0.1:8090/_/`. The first run creates `.env` from `.env.example`.
`COMPOSE_PROJECT_NAME=machinista-rust` names the Podman pod `pod_machinista-rust`, its containers,
images and PocketBase volume; each project overrides it in its own `.env`.

By default `./scripts/dev-stack.sh` runs the preview app host-natively on `:3001` in debug/dev
mode, rebuilt incrementally by `scripts/build-preview.sh` (styles, wasm client and server). It
also builds/starts `target/debug/machinista serve --port 8081 --root fixtures/library` on the host
loopback (PID/log under `target/`); `http://127.0.0.1:8081` is the same native library standalone.
Host preview process state lives in `target/preview-web.pid`/`.log`. Set `LIBRARY_ROOT=/path` (or
in `.env`) to point the library at your own data, and `LIBRARY_PORT`/`MACHINISTA_SERVE_URL` if 8081
differs. Checks are in [Tests](#tests).

Container preview stays available for parity: `./scripts/dev-stack.sh --container` runs the
existing preview image, `./scripts/dev-stack.sh --build` builds it and runs it, and
`./scripts/dev-stack.sh --status` shows the state. The container uses host networking on Linux so
it can reach the loopback library server and PocketBase. Run the script from the repo root:
`/static` and the prototypes are cwd-relative. To run stacks side by side, give each project its
own `COMPOSE_PROJECT_NAME` and `PREVIEW_PORT`/`LIBRARY_PORT`/`PB_PORT`/`PROD_PORT` in `.env`.
`podman-compose --profile preview down` stops the project's containers; `kill $(cat
target/machinista-serve.pid target/preview-web.pid 2>/dev/null)` stops the host processes.
The legacy `web-app-rust` containers are retired and its `web-app-rust_pb_data` volume is copied
once into the new project volume, keeping the old volume as a backup.

The default host preview can also be run by hand:

```bash
./scripts/build-preview.sh                                        # stylesheet + wasm client + preview server
APP_MODE=preview DIOXUS_PUBLIC_PATH=target/dx/web/debug/web/public \
  POCKETBASE_URL=http://127.0.0.1:8090 POCKETBASE_ADMIN_TOKEN=<token> \
  ./target/debug/web
```

Set `DX=/path/to/dx` when the CLI is not under `$CARGO_HOME/bin`; `npm run check` uses the same
resolution.

Production image (the `prod` profile drops the review tooling):

```bash
podman-compose --profile prod build app    # build only
./scripts/dev-stack.sh --prod              # build + run on :3000 (PROD_PORT overrides)
./scripts/prod-smoke.sh                    # build, run, assert, stop: the release gate
```

What a host must provide (see [Deploying](#deploying)); `prod-smoke.sh` asserts the split:
`/`, `/static/*` and `/sw.js` answer 200, `/about` and every `/__preview/*` path answer 404, no
response and no stored string in the binary carries review chrome.

The six history folders (`SPEC/plans/ SPEC/tickets/ SPEC/archive/ SPEC/demo/plans/
SPEC/demo/tickets/ SPEC/demo/archive/`) are kept in git with `.gitkeep` files, so a fresh clone
has them and `./scripts/check-skills.sh` does not require recreating them by hand.

## Configuration

Settings come from `.env` (gitignored, created from `.env.example`; example values are comments
in that file):

| Variable | What it is |
| --- | --- |
| `COMPOSE_PROJECT_NAME` | Podman/Compose project name (default `machinista-rust`); names the pod `pod_<name>`, containers, images and `<name>_pb_data` volume. Falls back to the checkout directory name |
| `APP_MODE` | `preview` (review tooling) or `prod`; a prod build refuses `preview` |
| `POCKETBASE_URL` | PocketBase base URL (`http://pocketbase:8090` in the prod container) |
| `POCKETBASE_ADMIN_TOKEN` | server-side bearer token for comments and content writes; `dev-stack.sh` refreshes it. Also required for first-run setup: while `editors` is empty, `/manage` needs it to check the collection and create the account, so without it the sign-in card is shown and `POST /manage/setup` answers 503 |
| `PB_ADMIN_EMAIL`, `PB_ADMIN_PASSWORD` | dev superuser; `dev-stack.sh` upserts it on every start, so a fresh volume works (set your own password in `.env`; the stack refuses to start without it) |
| `LIBRARY_PORT`, `LIBRARY_ROOT` | host loopback native library server port (default `8081`) and root (default `fixtures/library`; absolute paths or relative to the repo root) |
| `MACHINISTA_SERVE_URL` | server-side upstream for the preview `/library` and `/api/*` proxy (default `http://127.0.0.1:8081`) |
| `PREVIEW_PORT`, `PB_PORT`, `PROD_PORT` | host ports for the preview app (default `3001`), published PocketBase (default `8090`) and prod app (default `3000`) |

`SPEC_HTML_DIR` (default `SPEC/html`, `:`-separated list allowed) and `PORT` are read by the app
and set in `compose.yaml`. The container preview runs with host networking (`network_mode: host`)
so it reaches the host-loopback library server and PocketBase; the prod service stays
bridge-networked.

The `newsletter` migration stays in the template for a later browser page; the dashboard has no
subscribe form in this run.

### Native configuration, logs and exit codes

The native binary reads `$XDG_CONFIG_HOME/machinista/config.toml` (`~/.config/machinista/config.toml`
when the variable is unset). A missing file is normal and means the defaults; `--config <PATH>`
reads another file. Every key and its default:

| Key | Default | Meaning |
| --- | --- | --- |
| `log.level` | `"info"` | `error`, `warn`, `info`, `debug` or `trace`; `--log-level` overrides it |
| `controller.retry_ms` | `1500` | Hotplug retry interval, 250-10000 ms |
| `controller.mk2.brightness` | `80` | MK2 display backlight, 0-100 |
| `controller.mk2.contrast` | `60` | MK2 display contrast, 0-100 |
| `midi.input` | unset | Preferred MIDI input port name; the first port when unset |
| `midi.output` | unset | Preferred MIDI output port name; the first port when unset |
| `midi.channel` | `1` | MIDI input channel (1-16) that plays pads by matching the pad note |
| `midi.clock` | `"off"` | `off`, `in` (follow 24-PPQ in, 24→96 conversion) or `out` (send clock + start/stop) |
| `library.root` | `""` | Library root; empty uses `$XDG_DATA_HOME/machinista` (`projects/`, `samples/`, `presets/`) |
| `audio.device` | `""` | Output device name; empty selects the system default |
| `audio.sample_rate` | `48000` | Output rate in Hz, 8000-192000; 44100 and 48000 are tested |
| `audio.buffer_frames` | `256` | Requested block in frames, 64-4096; the device may choose another |
| `audio.gain` | `-6.0` | Master gain in dB, -60 (silent) to 0 (unity) |

```toml
[log]
level = "info"

[controller]
retry_ms = 1500

[controller.mk2]
brightness = 80
contrast = 60

[midi]
input = "Keystation 49"
output = "Keystation 49"
channel = 1
clock = "off"

[library]
root = ""

[audio]
device = ""
sample_rate = 48000
buffer_frames = 256
gain = -6.0
```

Directories follow the XDG base spec: config in `$XDG_CONFIG_HOME/machinista/`, state in
`$XDG_STATE_HOME/machinista/`, cache in `$XDG_CACHE_HOME/machinista/` and the library in
`$XDG_DATA_HOME/machinista/` (`--root DIR` or `[library] root` overrides it); unset variables fall
back to `~/.config`, `~/.local/state`, `~/.cache` and `~/.local/share`. Logs go to
`$XDG_STATE_HOME/machinista/logs/machinista.log` on both stderr and the file; a log that reaches
1 MiB is rotated once to `machinista.log.1` at the next start. The log never carries secrets.

Exit codes, the same for every command:

| Code | Meaning |
| --- | --- |
| 0 | success (including "no controller found") |
| 1 | user, configuration or a command argument |
| 2 | the controller or MIDI device could not be opened |
| 3 | the audio engine failed |
| 4 | internal error |

`machinista devices` and `machinista doctor` exit 0 without a device and say what is not checked
yet. New playback commands:

- `machinista run [--project FILE]` opens the project (default: the library's
  `projects/current.json`, or a new empty project), recovers a matching autosave checkpoint, prints
  missing-sample warnings and starts the live MK2 controller core: 16 pads, displays and LEDs, core
  editing/recording/scene/song/clip screens, SHIFT+ALL atomic save, external MIDI notes on
  `midi.channel`, MIDI note out and `midi.clock`.
- `machinista play FILE [--seconds N] [--offline OUT.wav] [--mode scenes|song|clips]` plays through
  the device or writes a raw stereo 32-bit float WAV for tests/CI without a device.
- `machinista import-sample FILE [--name NAME]` copies WAV byte-for-byte or decodes MP3/AIFF/FLAC/OGG
  with `symphonia` (no ffmpeg subprocess) into the library `samples/` folder; never overwrites.
- `machinista presets` lists Sound/Group presets under the library root and reports invalid ones.

- `machinista serve [--bind 127.0.0.1] [--port 8080] [--root DIR]` serves the read-only library page
  and same-origin `/api/*` endpoints (sources, folder listing, audio preview/download with HTTP
  Range, projects/presets list and JSON downloads). It is loopback-only in Milestone 2: any
  non-loopback `--bind` is refused (LAN auth arrives with the editable browser page in Milestone 4).
  `run` and the other commands open no listener. The page is translated from
  `SPEC/html/library.html`; its stylesheet/script/assets are embedded from `SPEC/assets`.
- The preview app's `/library` route proxies this native page and its GET/HEAD `/api/*` endpoints
  on the same origin (`MACHINISTA_SERVE_URL`, default `http://127.0.0.1:8081`) and injects the
  shared top menu; `/probe` serves `SPEC/html/probe.html` with the same bar. Prod keeps only `/`
  and `/manage`.
- `./scripts/check-library.sh` runs the Playwright check against a live `machinista serve` and the
  raw prototype, recording screenshots at 1280/768/375 and the empty states.

`./scripts/package.sh --check` validates deb/rpm/AppImage recipes and reports missing builders;
`./scripts/package.sh` builds the x86_64 artifacts into `target/packages/` in CI (the host has no
packaging builders by default).

## Editing content

The dashboard's eyebrow, title, lead and the three section headings can be changed without a
deploy.

- Create the editor account once: on an empty `editors` collection, `/manage` offers the first-run
  setup card and the first visitor creates the single account (ADR 0008). That route needs the
  server-held `POCKETBASE_ADMIN_TOKEN` to check and claim the collection; once an account exists the
  card disappears and the write route answers 409. Extra accounts and password resets stay a
  PocketBase admin UI task (`http://127.0.0.1:8090/_/`); no credential lives in the repo.
- Sign in at `/manage`. The six text fields save in place; there are no image or video fields in
  this run.
- Every field falls back to the static value in the code when nothing is saved; `Reset` removes the
  saved value. Saves are live (the read cache is invalidated), and preview and prod can share a
  database, so an Inspect save is a real save.
- In the preview build, Inspect can edit the picked element's text fields too.

## Tests

```bash
npm run setup                              # once: installs Playwright's Chromium
npm run check                              # browser checks (needs the app on :3001)
npm run navigation                         # four shared-menu pages + live Library/Probe/Manage checks
cargo run -p machinista-app -- --version
cargo test --workspace                    # includes controller golden frames, replay, oracle/integration and realtime guards
cargo test -p machinista-controller --test screens_golden
cargo test -p machinista-app --test controller_session
cargo test -p machinista-audio --test realtime
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test -p web --no-default-features --features server   # production feature set
cargo test -p web --all-features                            # preview/review shell
./scripts/check-library.sh                 # live library server vs prototype (Playwright)
./scripts/package.sh --check               # deb/rpm/AppImage recipes and builder availability
./scripts/check-project-oracle.sh          # Rust save -> original Python validate_project (oracle checkout)
npm run css:check                          # built CSS matches the token source
npm run contract                           # prototype ids/data-proto vs DESIGN.md, RSX and SPEC/ids.json
npm run lint                              # JS syntax + shellcheck/shfmt (needs both on PATH)
./scripts/check-skills.sh                 # skills, mirrors, AGENTS.md index, SPEC numbering
./scripts/commit-gate.sh                  # fmt, clippy, workspace tests (golden/replay), both web sets, toolchain/skills, lint, audit
./scripts/prod-smoke.sh                   # build the prod image, assert the review split, stop it
cargo audit                               # RustSec advisories for Cargo.lock (cargo install cargo-audit)
./scripts/commit-gate.sh --full           # also npm run check and npm run navigation (needs the stack on :3001)
```

Run `./scripts/commit-gate.sh` before committing; `implement`'s automated review adds the visual,
prototype-drift and code review that scripts cannot judge and hands the developer a validation
runbook (`SPEC/runbooks/NNNN-<slug>.md`). After the developer signs off, `close-run` archives the
run, writes the next `FEATURE.md`, pushes the run branch and opens its pull request.

`npm run check` builds the preview binary itself and verifies `/__health`'s build id against the
fresh build (`target/preview-build.id`). It restarts a stale host preview that owns
`target/preview-web.pid`, and refuses a prod or unknown server on `:3001` rather than testing old
code. `npm run shots` runs only the screenshots and measured tokens, `npm run prototype` only the
Prototype-button leg (see `e2e/README.md` for their environment variables). `npm run navigation`
checks the shared Dashboard/Manage/Library/Probe menu and a live fixture library through the
preview proxy; it reuses the dev-stack native server on `:8081` or starts one. `npm run contract`
checks prototype ids/data-proto markers against `SPEC/DESIGN.md` section 3, the Dioxus RSX and the
committed `SPEC/ids.json` baseline. `e2e/checks.json` is committed and required.
A failing check blocks a ticket moving to `review`, a `ready for validation` runbook and
`close-run` (`SPEC/WORKFLOW.md`).

## Deploying

The prod image is the contract; everything in it is already built, so a host sets the environment
and mounts the assets.

- **Working directory is the deploy root.** The binary resolves `SPEC/assets` (and, in a review
  build, `SPEC/html`) relative to its cwd, so run it from `/app` (the image's workdir) or from a
  directory that holds the same folders. A wrong cwd returns 404 for `/static/*`, not an error.
- **Environment:** `PORT` (default 3000), `POCKETBASE_URL` (the app's PocketBase), `APP_MODE=prod`
  (a review build set to `prod` starts in review mode; a prod build refuses `preview` and exits 2).
  `POCKETBASE_ADMIN_TOKEN` is the one setting that is not review-only: the first-run setup route
  needs it to claim an empty `editors` collection (ADR 0008), so set it until setup is done and
  unset it after; `compose.yaml` passes `${POCKETBASE_ADMIN_TOKEN:-}`, so a host that never sets it
  keeps the sign-in card. `SPEC_HTML_DIR` is ignored by the prod image. `MACHINISTA_SERVE_URL` is
  preview-only: prod has no `/library` or `/api/*` proxy routes.
- **Assets:** the image bakes `SPEC/assets` in; mounting a host copy at `/app/SPEC/assets:ro` lets
  you change images without rebuilding. `compose.yaml` does exactly that.
- **PocketBase:** the app needs a reachable `POCKETBASE_URL` for the newsletter write, content reads
  and the editor session; pages render their static fallbacks without it. `dev-stack.sh` upserts the
  dev superuser from `PB_ADMIN_EMAIL` / `PB_ADMIN_PASSWORD` on every start (a fresh volume has none);
  for a host, create it out of band and never bake a superuser password into the image. The admin
  token is still needed for the first-run setup only (ADR 0008).
- **Reverse proxy:** terminate TLS in front of the container; the app speaks plain HTTP on `PORT`
  and sets no `Host` allowlist. The service worker only caches `/static/*`, so proxy caching of
  documents is safe but not required.

`./scripts/prod-smoke.sh` is the check to run before promoting an image; `--keep` leaves the
service up for a manual look and `--expect-fail` is its self-test.

## Where things live

- `SPEC/setup/rust-htmx-pocketbase-blueprint.md` - stack, compose and initial code sketch of the setup phase (historical;
  only section 2, platform install notes, is still consulted)
- `SPEC/setup/INIT.md` - the original request that started the template (historical, unedited);
  together with the blueprint these are the setup phase's artefacts stored in `SPEC/setup/`
- `SPEC/setup/FEATURE-2026-11-16.md` and `SPEC/setup/HANDOVER.md` - the historical feature request
  and validation handover, kept unedited; the current state is this README, `CONTEXT.md` and
  `SPEC/issues.md`
- `crates/machinista-core` - configuration, errors, logging, XDG library root and the typed
  project/preset model; `-controller` - the controller trait, models, protocol codecs, frames and
  the MK2 Fokus renderer (`src/mk2/screens.rs`, `fonts.rs`); `-audio` - cpal output host, renderer,
  sampler, sample import and real-time sequencer clock; `-seq` - 96-PPQ timing, groove and
  sequence-plan compiler; `-web` - the native read-only library server and page; `-testkit` -
  fixtures and the boundary test; `-app` - the `machinista` binary, including the live controller
  session (`src/controller/{state,session,leds,persist}.rs`). `-lv2` arrives with Milestone 5.
- `fixtures/controller/` + `fixtures/generate_controller.py` - golden MK2 screen states/frames from
  the original renderer; controller autosave checkpoints live beside the project file under
  `<project dir>/.autosave/` (`projects/.autosave/CURRENT.json` by default).
- `crates/web` - Dioxus review harness (routes, dashboard, vendored rust-ui components, preview
  shell); `crates/shared` - template vocabulary and the application-owned content/identity registry
- `SPEC/html/` - prototypes (the single visual source); `SPEC/assets/` - images, served at `/static`
- `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`,
  `SPEC/archive/features/`, `SPEC/runbooks/` (the run's developer validation runbook);
  `SPEC/issues.md` lists the open template items
- `SPEC/mockups/` - a new project's reference mockups (never served)
- `pocketbase/` - review-phase migrations; `scripts/` - toolchain, skills and stack scripts
- `.agents/skills/` - the agent-neutral skill folder; load a skill with `cat .agents/skills/<name>/SKILL.md`
  (`.claude/skills` and `.gg/skills` link to it). `mattpocock/` holds Matt Pocock's engineering skills,
  vendored unmodified (MIT, see its `LICENSE`) and indexed in AGENTS.md, with their setup notes in
  `docs/agents/`; `design-taste-frontend/` is vendored from Leonxlnx/taste-skill (MIT).
  Start a session with `resume-run`, a new project with `init-app`; after plan approval the run
  proceeds automatically to the validation runbook handoff

## Licence

GPL-3.0-or-later - see `LICENSE`; the template and vendored skills keep their MIT notices in
`THIRD_PARTY_NOTICES.md`.
