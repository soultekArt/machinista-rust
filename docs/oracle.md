# The oracle: building and running the original Machinista

The rewrite is a derivative of the original [Machinista](https://github.com/photogeen/machinista).
The original checkout is the **oracle** for every protocol constant (plan 0121, decision 10): it
is built and run to capture golden bytes, and it is never edited.

```
/home/riban/Apps/machinista      branch beta, commit 13f6259 (GPLv3-or-later)
```

The checkout is read-only. Do not edit, commit or generate files inside it; the capture tooling
(`fixtures/generate.py`) reads it and writes only into this repository. The checkout already had
local modifications before this run (`app/devices.py`, `app/midi.py`, `app/mk2_session.py`,
`src/audio/synth.hpp`, `tools/machinista.py` modified; `FEATURE.md`, `LOCAL-X86.md`,
`local-setup/`, `run-machinista*.sh`, `tools/mk2_sim.py` untracked). A capture run must leave
`git -C /home/riban/Apps/machinista status --short` byte-for-byte unchanged.

## Prerequisites and versions used

Native development libraries (see the oracle's `docs/BUILD.md`):

```sh
sudo apt-get install build-essential cmake ninja-build pkg-config \
  libhidapi-dev libasound2-dev liblilv-dev libusb-1.0-0-dev \
  python3 python3-venv ffmpeg rubberband-cli
```

The checkout already carries a virtual environment with Ninja and Pillow; use it so the build and
the Python tests see the same tools:

```sh
python3 -m venv /home/riban/Apps/machinista/.venv          # if absent
. /home/riban/Apps/machinista/.venv/bin/activate
python3 -m pip install -r /home/riban/Apps/machinista/requirements-dev.txt
```

Versions on the capture machine (2026-12-07):

| Tool | Version |
| --- | --- |
| cmake (from `.venv`) | 4.4.5 |
| ninja (from `.venv`) | 1.13.2 |
| g++ | 16.2.1 |
| pkg-config | 3.0.11 |
| hidapi-hidraw | 0.15.0 |
| alsa | 1.2.16.1 |
| lilv-0 | 0.28.0 |
| python (from `.venv`) | 3.14.10 |
| Pillow (from `.venv`) | 12.3.0 |

The project pins Python 3.13 and also supports 3.12 (`docs/BUILD.md`); 3.14.10 is what the
existing `.venv` provides and the portable suite runs on it (see the failures below).

## Build the native tools and tests

Canonical commands, run from the checkout root (`docs/BUILD.md`):

```sh
. .venv/bin/activate
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Debug
cmake --build build --parallel 2
ctest --test-dir build --output-on-failure
```

The read-only rule forbids writing into the checkout, so the verification build for the fixture
capture was configured out-of-tree; the generated binaries are equivalent:

```sh
export PATH=/home/riban/Apps/machinista/.venv/bin:$PATH
cmake -S /home/riban/Apps/machinista -B /tmp/machinista-oracle-build -G Ninja -DCMAKE_BUILD_TYPE=Debug
cmake --build /tmp/machinista-oracle-build --parallel 4
ctest --test-dir /tmp/machinista-oracle-build --output-on-failure
```

Observed on 2026-12-07:

- Configure: `Configuring done (0.8s)`, `Generating done (0.0s)`, no warnings. Found
  hidapi-hidraw 0.15.0, alsa 1.2.16.1, lilv-0 0.28.0, Threads.
- Build: `[60/60] Linking CXX executable hardware_profile_test`, exit 0. Produces `mk2_monitor`,
  `mk3_frame_encoder`, `mk3_pixels.so`, `hid_probe` and the 22 CTest binaries.
- CTest: `100% tests passed, 0 tests failed out of 22`, `Total Test time (real) = 10.02 sec`.
  Includes `maschine_mk2_decoder` (the MK2 `0x01`/`0x20` decoder test) in 0.00 s.

## Python regression tests

```sh
cd /home/riban/Apps/machinista
PYTHONDONTWRITEBYTECODE=1 .venv/bin/python -m unittest discover -s tests
```

`PYTHONDONTWRITEBYTECODE=1` keeps the checkout clean (no `__pycache__` writes).

Observed on 2026-12-07: `Ran 1573 tests in 317.142s`, `FAILED (failures=6, skipped=13)`.
The six failures are all LV2 integration tests, which need the optional LV2 test fixtures and a
running metadata scanner/manager that this machine does not have (the oracle's `docs/BUILD.md`
names this requirement and says skips must be reported, not counted as coverage):

- `test_lv2_engine.LV2RenderTests.test_effect_gain_and_state_snapshot`
- `test_lv2_engine.LV2RenderTests.test_plugin_state_survives_group_bus_compaction`
- `test_export_audio.NativeExportTests.test_lv2_effect_state_controls_and_modulation_survive_export`
- `test_master_midi_automation.NativeMasterAutomationTests.test_actual_master_lv2_automation_changes_effect_without_chain_replacement`
- `test_presets.NativePresetTests.test_group_preset_captures_actual_lv2_buses_and_restores_audio_on_other_group`
- `test_sample_memory.NativeSampleMemoryTests.test_idle_worker_restart_keeps_assigned_audio_playable_and_lv2_chain`

No MK2 protocol or MK3 protocol test failed; those suites are the oracle for the fixtures.

## Protocol tools

**`build/mk2_monitor`** — the MK2 HID reader and decoder (`tools/mk2_monitor.cpp`):

```sh
build/mk2_monitor --replay capture.jsonl                     # JSONL {"elapsed_ns", "hex"}
build/mk2_monitor --live /dev/hidrawN 0                        # live, until Ctrl-C
```

Replay input is one JSON object per line: `{"elapsed_ns": 1000000, "hex": "01..."}`. Output is
one event per line in the simulator shape
`{"elapsed_ns":N,"kind":"button","raw_control":8,"name":"CONTROL","value":1,"monotonic_ns":0}`.
Exit codes: 0 replayed, 1 usage, 2 input open/HID init, 3 malformed line, 4 a report was
rejected, 5 read error.

**`tools/mk2_sim.py`** — the virtual MK2 surface (`MACHINISTA_MK2_SIM=1`). It is started by
`tools/machinista.py` exactly like `build/mk2_monitor`, with `--reports-fd` receiving the raw
output reports, and emits the same JSON event lines. It needs no hardware.

**`build/mk3_frame_encoder`** — the bounded display encoder used by
`app/mk3_frame_encoder.FrameEncoder`; it reads a frame request on stdin and writes the `0x84`
packet. `app/mk3_protocol.display_packet` is the pure-Python equivalent.

**`tools/hid_probe.cpp` / `build/hid_probe`** — raw HID report dump used to create
`captures/maschine-mk2-hardware-map.json` on the real device.

## Capture the fixtures

```sh
MACHINISTA_ORACLE=/home/riban/Apps/machinista \
  /home/riban/Apps/machinista/.venv/bin/python fixtures/generate.py
```

The script reads `build/mk2_monitor`, `build/mk3_frame_encoder` and the `app/*` protocol modules,
and writes `fixtures/` (see `fixtures/README.md` for the contents and every cited constant). It
prints the hardware-map cross-check; a disagreement is recorded in
`fixtures/mk2/hardware-map-check.json` and in the README, never "fixed" in the fixture.


## Milestone 2 fixtures

The song-model and sequencing fixtures are also generated from the read-only oracle:

```sh
MACHINISTA_ORACLE=/home/riban/Apps/machinista \
  /home/riban/Apps/machinista/.venv/bin/python fixtures/generate_project.py
MACHINISTA_ORACLE=/home/riban/Apps/machinista \
  /home/riban/Apps/machinista/.venv/bin/python fixtures/generate_seq.py
```

`generate_project.py` validates and writes `fixtures/project/{minimal,full,rich}.json` and
`fixtures/play/project.json` with the oracle's own `validate_project`. `generate_seq.py` imports
`app.groove.shifted/settings` and writes `fixtures/seq/timing-groove.json` (96-PPQ rates and
project/group/pad groove positions for swing and inversion). Phase 2.5 adds
`fixtures/generate_controller.py`, which runs the original Fokus V2 renderer
(`app/mk2_display.py`/`app/fokus_mk2.py`) to write 35 controller states (state JSON plus both
256×64 frame binaries) under `fixtures/controller/`; the Rust golden test and controller replay
suite compare against them. The synthetic import fixtures in `fixtures/audio/import/` are
documented in `fixtures/README.md`; provenance is synthetic tones generated once with ffmpeg and
committed as bytes, never generated at runtime.

The project read-back check now covers both the full and rich fixtures:

```sh
./scripts/check-project-oracle.sh
```

It saves each fixture through the Rust `machinista save-project` and validates the saved JSON with
the original Python `app.model.validate_project`.

## Hardware

No MK2 or MK3 was attached during the capture. The live rows of
`docs/hardware-test-log.md` are marked `deferred` until the owner runs them with the device.
