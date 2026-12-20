# Plan 0148 - Milestone 2: song model, sampler, sequencing and library

Status: code complete (2026-12-20); tickets 0149-0161 archived; M2 software delivered and verified; interactive MK2 acceptance rows deferred pending owner sign-off (see plan 0169)
Date: 2026-12-19
Branch: `run/0148-song-model-sampler-sequencer`
Source: `FEATURE.md` sections 7.2, 7.3, 8, 9, 10, 11.2, 11.4, 11.5 and 12 (Milestone 2); developer
interview 2026-12-19.
Previous run: plan 0138, Milestone 1 MVP, merged as `e72f25b` (PR #2).
ADR: 0012 (amends ADR 0010: opt-in loopback read-only library server in the native binary).

## Goal

Deliver Milestone 2 on top of the Milestone 1 MVP: a full typed lossless `schema_version: 1`
song model and presets, a 16-pad sampler, a 96-PPQ sequencer with transport, MIDI clock in/out and
external keyboard play, a read-only browser library served by the native binary, and deb/rpm/AppImage
packaging.

The milestone is demoable when a user can load an original project, play its pads and patterns
from the MK2 and an external MIDI keyboard, save it, reopen it, and the original Python app still
reads the saved file; and when `machinista serve` shows the read-only library in a browser.

## Decisions

1. **Whole milestone in one run.** All six Milestone 2 deliverables and the exit criterion are
   ticketed here (developer choice, 2026-12-19).
2. **Typed, lossless project model.** `machinista-core` gains typed structs for the section 8
   fields (groups, 16 pads, patterns, events/extra_events, pattern lengths/created, scenes, song,
   timing, groove, arrangement clips, automation lanes, routing/plugins/sampling as far as they
   are validated). Every struct keeps `#[serde(flatten)]` extras so unknown fields survive at
   every depth. Validation mirrors `app/model.py::validate_project` and the related oracle
   validators (schema 1, tempo 40-240, name, groups 8-16, 16 pads, patterns 16-1024, pattern
   lengths, scenes, song, clip arrangement, timing, groove, automation). `tempo` keeps the JSON
   number form. Presets are a typed `PresetDocument` (`Preset.json` wrapper and `.sound` JSON
   link), validated, round-tripped and listed; there is no preset apply command or controller UI
   in this run.
3. **XDG library root.** Default root is `$XDG_DATA_HOME/machinista` (`~/.local/share/machinista`)
   with the original layout `projects/`, `samples/`, `presets/`. `--root <DIR>` (and
   `library.root` in config) overrides it, so an original Machinista checkout can be pointed at
   read-only. Project sample paths stay as stored JSON relative to the project file
   (`app/assets.py::resolve_assets` rules, no rewriting on load/save); preset assets resolve
   relative to the preset directory. Source WAVs are never rewritten.
4. **Sample import.** `machinista import-sample <FILE>` puts audio in the library: WAV is copied
   verbatim into `samples/` after validation, and MP3/AIFF/FLAC/OGG are decoded on the control
   thread with `symphonia` (no `ffmpeg` subprocess) and written as PCM WAV. Existing files are
   never overwritten; the command prints the relative path.
5. **Sampler playback core now; per-pad FX later.** The renderer plays all 16 pads and layered
   zones with key/velocity ranges, start/end trim, loop points + crossfade, tune/root (pitch ratio
   precomputed on the control thread), gain/pan, polyphony, ONESHOT/AHD/ADSR attack/decay/release
   and velocity scaling. The per-pad filter, drive, sample-rate/bit-depth, LFO, mod envelope and
   wheel modulation fields stay in the model and round-trip, but their DSP is Milestone 3 work
   (developer choice).
6. **New `machinista-seq` crate.** It owns 96 PPQ timing, quantization, swing and hierarchical
   groove (`app/timing.py`, `app/groove.py`), pattern/event compilation for scenes, song order
   and clip arrangement (`app/clip_arranger.py`, `app/native_sequence.py`), and the 24↔96 PPQ
   MIDI clock conversion. It depends on `machinista-core` only and never on `web`/`shared`.
   Automation lanes and arrangement automation are validated and round-tripped, not executed
   until Milestone 3 provides the mixer/synth/effects targets (developer choice).
7. **Real-time sequencer boundary.** The control thread compiles an immutable sequence plan and
   sends it through a bounded SPSC ring; the previous plan returns over a retire ring so the
   audio callback never drops the last `Arc`, allocates, locks, logs or does I/O. The callback owns
   a fixed-capacity `SequenceClock` for sample-accurate event gates, probability, note lengths,
   count-in and metronome; overflow is a telemetry counter. Both 48 kHz and 44.1 kHz are tested.
8. **Playback surfaces.** `machinista play FILE [--seconds N] [--offline OUT.wav]` is the
   headless/CI path (real-time device, or a raw mixed WAV without opening a device; not the
   Milestone 3 normalising exporter). `machinista run [--project FILE] [--root DIR]` opens a
   project (default `$DATA/projects/current.json`, or a new empty project when absent) and wires
   the MK2: all 16 pads trigger the current group's pads, PLAY/STOP/RESTART drive transport,
   Shift+MUTE panics. No new controller screen design or LED map is promised in this run; the
   existing display test/status frame remains.
9. **MIDI routing and clock.** `midi.channel` defaults to 1. External keyboard notes on that
   channel trigger pads by matching the current group's pad `note`; sequence events on `MIDI`
   tracks or pads with `routing.midi_send` go to the configured output port. `midi.clock` is
   `"off" | "in" | "out"` (default `"off"`): `"in"` slaves transport to incoming 24-PPQ clock
   converted to 96 PPQ; `"out"` sends 24-PPQ clock plus start/stop while playing.
10. **Read-only browser library in the native binary.** A new `machinista-web` crate owns an
    `axum` server and the translated page. `machinista serve [--bind 127.0.0.1] [--port 8080]
    [--root DIR]` serves `SPEC/html/library.html`'s translated read-only page (tabs Samples,
    Projects, Presets) and read-only endpoints (list sources/folders/files, preview/download with
    Range, list/download project JSON, list/download presets). It refuses non-loopback binds in
    this milestone (LAN auth is Milestone 4), has no upload/edit/delete routes, and `run` still
    opens no listener. It embeds the shared `/static` assets from `SPEC/assets`. ADR 0012 amends
    ADR 0010.
11. **Packaging.** `packaging/deb`, `packaging/rpm` and `packaging/appimage` hold the recipes;
    `scripts/package.sh` builds `.deb`, `.rpm` and `.AppImage` when the tools are present and
    prints the missing tool's install command otherwise. CI installs `cargo-deb`,
    `cargo-generate-rpm` and `appimagetool` and uploads x86_64 artifacts (aarch64 metadata is
    present but the aarch64 release stays Milestone 5). Local host has none of these tools today
    (developer choice).
12. **Evidence.** Fixtures extend `fixtures/generate.py`/`generate_project.py` with timing,
    groove and sequence-plan cases; the optional Python oracle check grows a read-back of the
    Rust-saved project. `docs/hardware-test-log.md` gains the Milestone 2 rows (16 pads, transport,
    external MIDI keyboard, clock, browser library); MK3 hardware remains deferred.

## Tickets

| Id | Title | Phase | Blocked by |
| --- | --- | --- | --- |
| 0149 | Read-only library page prototype (`SPEC/html/library.html`) | prototype | none |
| 0150 | Typed lossless song model and validation | implement | none |
| 0151 | XDG library root, relative assets and preset model/store | implement | 0150 |
| 0152 | Sample import CLI (WAV + symphonia formats) | implement | 0151 |
| 0153 | 16-pad sampler voice core | implement | 0150 |
| 0154 | `machinista-seq`: 96-PPQ timing, groove and plan compiler | implement | 0150 |
| 0155 | Sample-accurate sequencer clock and transport in the audio callback | implement | 0153, 0154 |
| 0156 | Headless `machinista play` command | implement | 0151, 0155 |
| 0157 | Controller and MIDI playback surface in `machinista run --project` | implement | 0155, 0156 |
| 0158 | MIDI clock in/out (`midi.clock = off\|in\|out`) | implement | 0157 |
| 0159 | Read-only library server and `machinista serve` | implement | 0149, 0150, 0151 |
| 0160 | deb/rpm/AppImage packaging recipes and CI artifact job | implement | none |
| 0161 | Milestone 2 docs, hardware log, oracle read-back and acceptance evidence | implement | 0152, 0157, 0158, 0159, 0160 |

## Risks

| Risk | Mitigation |
| --- | --- |
| The typed model drops or reformats fields in existing projects | Flattened extras on every struct, semantic round-trip of minimal/full fixtures and a richer synthetic song fixture, and the Python `validate_project` read-back check. |
| Sampler/sequencer breaks real-time safety | Preload samples/plans before the stream; fixed-capacity clock; retire ring for old plans; no allocation/lock/log in callback; the existing real-time allocation guard plus a stress test over both rates. |
| Missing or huge samples | Resolve relative paths without rewriting; report missing samples clearly on load and skip that voice; decode/resample on the control thread only. |
| MIDI clock jitter or stuck transport | Convert 24-PPQ to 96-PPQ with explicit start/stop/continue handling; fake-clock tests cover start, tempo changes, stop and reconnect; clock is off by default. |
| Path traversal or symlink escape in the read-only server | Descriptor-relative traversal with `O_NOFOLLOW` in the style of the original `app/web_server.py`/`web_files.py`, loopback bind only, no write routes, refusal tests for `..`, absolute paths and symlinks. |
| Prototype and native page drift | The native page renders the same tokens/classes from `SPEC/html/library.html` and embeds `SPEC/assets`; a browser check runs against the live `machinista serve` and the raw prototype. |
| Packaging tools absent locally and cross-distro differences | Recipes checked in, CI installs the packaging tools in a job and uploads the artifacts; the local script fails with the exact install command, while the host-only checks stay `check-install.sh`. |
| MK2 hardware time for the new interaction | Replay and offline tests cover the logic; `docs/hardware-test-log.md` has one row per new control so the owner can sign the interactive pass. |

## Acceptance commands

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test -p web --no-default-features --features server
cargo test -p web --all-features
npm run css:check
npm run check
npm run prototype
./scripts/check-install.sh
./scripts/check-project-oracle.sh fixtures/project/full.json
./scripts/package.sh --check
```

Milestone 2 demo (hardware): `machinista import-project <project>`, `machinista run --project
<project>`, all 16 pads, PLAY/STOP/RESTART, external MIDI keyboard, MIDI clock in/out, `machinista
save-project <in> <out>`, original app reads the saved file, `machinista serve` shows the read-only
library on `127.0.0.1:8080`.

## Outcome

Delivered and closed 2026-12-20 with tickets 0149-0161 archived. The typed lossless song model and
presets, XDG library root, sample import (`WAV` copy and `symphonia` decoding), 16-pad sampler,
`machinista-seq` 96-PPQ timing/groove/plan compiler, real-time sequencer clock/transport, headless
`play`, controller/MIDI playback and clock sync, loopback read-only library server and translated
page, deb/rpm/AppImage recipes and CI packaging job, docs, hardware log, oracle read-back and
fixture generators are implemented. The preview image build now targets `--package web` and the
MK2 `ioctl` request is portable to musl; the stack is redeployed with the rebuilt image.

Evidence: `./scripts/commit-gate.sh --full` exit 0 (fmt, clippy `-D warnings`, prod web 42/42,
preview web 59/59, toolchain/skills, shellcheck/shfmt, lint, install check, `npm run check` 12/12 +
35/35); `cargo test --workspace` exit 0; `./scripts/check-library.sh` exit 0 (14/14); `npm run
css:check` exit 0; `./scripts/check-project-oracle.sh` exit 0 (full + rich valid);
`./scripts/package.sh --check` exit 0 (builders absent locally, reported). `docs/hardware-test-log.md`
records the localhost read-only library as pass (software); the interactive MK2 rows (16-pad
sampler, transport, panic, external MIDI keyboard, MIDI clock in/out, hotplug during playback) and
MK3 hardware remain deferred pending owner sign-off.
