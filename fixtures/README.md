# Protocol fixtures

Golden captures of the original Machinista protocol, produced from the read-only oracle
checkout at `/home/riban/Apps/machinista` (branch `beta`, commit `13f6259`, GPLv3-or-later).
They are the contract for tickets 0127-0131: the Rust encoders and decoders must reproduce
these bytes, and no constant is guessed.

Regenerate everything from the oracle:

```sh
MACHINISTA_ORACLE=/home/riban/Apps/machinista \
  /home/riban/Apps/machinista/.venv/bin/python fixtures/generate.py
```

The script needs the oracle's built `build/mk2_monitor` and `build/mk3_frame_encoder`
(build them with `docs/oracle.md`). It writes only into this directory. It never writes,
edits or commits anything inside the oracle checkout.

| Fixture | Direction | Report | Oracle source |
| --- | --- | --- | --- |
| `mk2/input-0x01.json` | decode | `0x01`, 25 bytes | `app/mk2_protocol.py:59` (`ButtonsDecoder`), `src/controller/maschine_mk2.cpp:17` |
| `mk2/pads-0x20.json` | decode | `0x20`, 65 bytes | `src/controller/mikro_mk1.cpp:56`, `app/mk2_protocol.py:17` |
| `mk2/replay-session.json` | replay | decoded events | `tools/mk2_monitor.cpp:21`, `tools/mk2_sim.py:34` |
| `mk2/leds.json` | encode | `0x82`/`0x81`/`0x80` | `app/mk2_protocol.py:41` (`led_reports`) |
| `mk2/display-testcard.json` | encode | `0xe0`/`0xe1`, 265 bytes | `app/mk2_protocol.py:35` (`display_reports`) |
| `mk3/input-0x01.json` | decode | `0x01`, 42 bytes | `app/mk3_protocol.py:56` (`Decoder.decode`) |
| `mk3/pads-0x02.json` | decode | `0x02`, 64 bytes | `app/mk3_protocol.py:72` (`Decoder.decode`) |
| `mk3/leds.json` | encode | `0x80`/`0x81` | `app/mk3_protocol.py:49` (`led_reports`) |
| `mk3/frame-0x84.json` | encode | `0x84` full frame | `app/mk3_protocol.py:40` (`display_packet`), `app/mk3_frame_encoder.py:10` |
| `mk2/hardware-map-check.json` | cross-check | - | `captures/maschine-mk2-hardware-map.json` |

## Constants and their citations

**MK2** (USB `17cc:1140`):

- Report lengths and ids: `0x80` 49 bytes, `0x81` 57, `0x82` 32, `0xe0`/`0xe1` 265
  (`app/mk2_protocol.py:28-31`).
- Button order, 48 bits (`app/mk2_protocol.py:9-13`); names in the same order in
  `src/controller/maschine_mk2.cpp:3-12`.
- Encoder layout: master counter is the low nibble of byte 8 and wraps at 16; the eight knobs
  are little-endian `u16` at bytes 9-24 and wrap at 1000 (`app/mk2_protocol.py:70-82`,
  `src/controller/maschine_mk2.cpp:21-31`).
- Pad scan layout: two 16-entry scans of `(pressure low, channel nibble | pressure high nibble)`
  (`src/controller/mikro_mk1.cpp:57-82`), pads are 12-bit (`0..2047`).
- Pad slot order `12,13,14,15,8,9,10,11,4,5,6,7,0,1,2,3` (`app/mk2_protocol.py:17`).
- Release delay 8 ms, retrigger guard 25 ms (`src/controller/mikro_mk1.cpp:8`), contact
  threshold 60 counts (`src/controller/mikro_mk1.cpp:98`), rebound contact floor from
  `threshold(150)` for 80 ms after release (`src/controller/mikro_mk1.cpp:133-134`), sensitivity
  100 maps to thresholds 1600/100/61 at settings 25/100/200
  (`src/controller/mikro_mk1.cpp:9-21`).
- LED report split: `0x82` mono button lights (31 entries, `LED_BUTTONS`), `0x81` group RGB
  (8 groups × 6 bytes, RGB doubled) plus 8 transport lights at offsets 49-56
  (`app/mk2_protocol.py:15-16,41-55`). Brightness is `0..127`.
- Displays: 2 × 256×64 1-bit, 8 chunks of 265 bytes each, payload `report[9:265]`, row-major MSB
  first (`app/mk2_protocol.py:35-38`). Chunk header carries `chunk*8` at byte 3.

**MK3** (USB `17cc:1600`/`17cc:1820`):

- Display geometry 480×272 RGB565 (`app/mk3_protocol.py:8`), RGB565 packing
  `hi = (r & 0xf8) | (g >> 5)`, `lo = ((g & 0x1c) << 3) | (b >> 3)`
  (`app/mk3_graphics.py:56-65`).
- `0x01` input report: 42 bytes, 10 button bytes LE at 1-10, master nibble at 11, eight `u16`
  knobs at 12-27, strip `u16` at 30, three pedal `u16` at 36-41
  (`app/mk3_protocol.py:56-71`).
- `0x02` pad report: 64 bytes, triples `(raw pad, kind nibble | value high, value low)` from
  byte 1; the decoder stops at the first all-zero triple after the first entry
  (`app/mk3_protocol.py:72-90`). Pressure is 12-bit and scaled by `(value/4095)**0.55`.
- `0x80`/`0x81` LEDs: 103 values `0..127`, split 62 (`LED_NAMES`, `app/mk3_protocol.py:11`) and
  41 (`app/mk3_protocol.py:49-51`).
- `0x84` frame packet: 16-byte header (report `0x84`, display, `0x60`), `>HHHH` origin and size,
  run-length stream, trailer `03 00 00 00 40 00 00 00` (`app/mk3_protocol.py:40-47`,
  `app/mk3_frame_encoder.py:15-38`).

## What each fixture contains

- **Decode fixtures** (`mk2/input-0x01`, `mk2/pads-0x20`, `mk3/input-0x01`, `mk3/pads-0x02`)
  list reports as hex plus the events the oracle produced. MK2 expectations come from
  `build/mk2_monitor --replay`; MK3 expectations come from `app/mk3_protocol.Decoder`. Event
  `elapsed_ms` is the report's own timestamp.
- **Encode fixtures** (`mk2/leds`, `mk2/display-testcard`, `mk3/leds`, `mk3/frame-0x84`) list the
  input state and the exact report bytes. `mk2/display-testcard.json` also carries the expected
  packed framebuffer, `mk3/frame-0x84.json` the SHA-256 of the expected RGB565 pixels.
- **`mk2/replay-session.json`** is a decoded session in the simulator event shape
  `{elapsed_ns, kind, raw_control, name, value, monotonic_ns}`; it is synthetic, contains no
  personal data, and is the replay-transport input for ticket 0133.
- **`mk2/hardware-map-check.json`** records the cross-check against
  `captures/maschine-mk2-hardware-map.json`: display count/geometry/report ids/length, the
  48-button order, the 39 button-LED order split by report id (`0x82` 31 + `0x81` 8 transport)
  and 16 pad entries. All agree; the map's flat `button_leds` list spans two reports, which is
  why it is compared per `report_id` rather than as one list.

## The MK2 test card

`mk2/display-testcard.json` uses a fixed pattern generated in `fixtures/generate.py`
(`mk2_test_card()`), drawn with the oracle's `bold7` face (`app/mk2_font.py`): a one-pixel frame,
`MACHINISTA RUST` at the top, `MK2 OK` under it, a 16-pixel checkerboard band split at the centre,
and `LEFT`/`RIGHT` captions at the bottom. `machinista probe mk2 --displays` draws the same card
(`mk2::display::test_card`), and both displays carry the same bytes in the fixture; the display id
differs.

## Project and audio fixtures (Milestone 1)

`project/minimal.json` and `project/full.json` are generated by `fixtures/generate_project.py` from
the oracle's `app.model.new_project()`, with compact patterns and unknown top-level/group/pad
fields. `generate_project.py` runs the oracle's own `validate_project` before writing, and the Rust
round-trip tests read both files. Regenerate them with:

```sh
MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate_project.py
```

`../assets/audio/pad1-440.wav` is the bundled synthetic pad sample (48 kHz, 16-bit mono, 1 s,
440 Hz). Regenerate it with:

```sh
cargo run -p machinista-testkit --example make_pad_wav
```

`mk2/audio-session.json` is a synthetic decoded session with a one-second pad-1 hold and a
Shift+MUTE panic, used by `machinista probe audio --replay`; it contains no personal data.
`audio/alsa-null.conf` is the free-running ALSA null device used by the off-hardware soak.

## Sample import fixtures (Milestone 2)

`audio/import/tone-440.{mp3,aiff,flac,ogg}` are synthetic 0.25 s, 44.1 kHz mono 440 Hz sine tones
for the `import-sample` tests. They were generated on 2026-12-19 with ffmpeg from
`sine=frequency=440:sample_rate=44100:duration=0.25` (libmp3lame, pcm_s16be, flac, libvorbis); they
contain no personal audio. The runtime importer never invokes ffmpeg.


## Milestone 2 fixtures

- `project/rich.json`: compact 4-step song fixture generated by `fixtures/generate_project.py` from
  the oracle's `new_project()` and validated with `validate_project` (timing/groove, events and
  extra events, automation, sampler zones/loop, clip arrangement and unknown fields);
  `fixtures/play/project.json` is generated by the same script with the sample and zone paths
  pointing at the bundled synthetic WAV through `../../assets/audio/pad1-440.wav`.
  Regenerate both with
  `MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate_project.py`.
- `seq/timing-groove.json`: 96-PPQ rate table and groove positions generated by
  `fixtures/generate_seq.py` from the oracle's `app/groove.py::shifted`/`settings` for swing,
  project/group/pad grooves and inversion. Regenerate with
  `MACHINISTA_ORACLE=/home/riban/Apps/machinista python3 fixtures/generate_seq.py`.
- `audio/import/`: synthetic 0.25 s 44.1 kHz mono 440 Hz tones in MP3, AIFF, FLAC and OGG for
  `import-sample` tests (ffmpeg command recorded above; never used at runtime).

`cargo run -p machinista-app -- play fixtures/play/project.json --seconds 1 --offline /tmp/out.wav`
renders the synthetic play fixture offline.

## Controller core fixtures (Phase 2.5)

`controller/` holds 35 golden MK2 controller states generated by `fixtures/generate_controller.py`
from the read-only original checkout's Fokus V2 renderer (`app/mk2_display.py`, `app/fokus_mk2.py`).
Each state has a `ScreenState` JSON snapshot and two 256×64 raw frame binaries (`-left.bin`,
`-right.bin`; 0/1 pixels, row-major). Regenerate with:

```sh
MACHINISTA_ORACLE=/home/riban/Apps/machinista \
  /home/riban/Apps/machinista/.venv/bin/python fixtures/generate_controller.py
```

`cargo test -p machinista-controller --test screens_golden` renders every JSON snapshot with
`machinista_controller::mk2::screens` and compares both frames byte-for-byte; malformed states are
covered without panics. `crates/machinista-app/tests/controller_session.rs` replays live sessions
against the same frames and the controller workflows.
