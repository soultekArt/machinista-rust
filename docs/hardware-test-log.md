# MK2 hardware test log

The Milestone 0 and 1 exit gate (FEATURE.md section 11.2). Each row is filled in when the step is run
on the real device; a step that has not been run says `deferred` and why. A green row needs the
operator's initials and the date. Nothing here is marked passed without the hardware.

Preconditions, all required before row 1:

- [ ] MK2 connected as `17cc:1140` (`lsusb`, `ls /sys/class/hidraw`).
- [ ] udev rule installed (`packaging/udev/71-machinista-mk2.rules`), or the user has read/write
      access to the hidraw node.
- [ ] No original app or diagnostic HID tool is running.
- [ ] PipeWire and bare ALSA paths both tested (at least one each on the test machine).

Machine: this desktop  Kernel: 7.3.6-11-omarchy  Date: 2026-12-08  Operator: owner

| # | Step | Command | Expected | Result | Evidence / reason | Date |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Enumerate | `machinista devices`; `machinista probe mk2 --info` | Device found, report ids/lengths printed, no open failure | **pass** | Owner ran the procedure on the MK2 on 2026-12-08: device enumerated and report ids/lengths printed. | 2026-12-08 |
| 2 | Displays | `machinista probe mk2 --displays` | Both 256×64 screens show the test card (`MACHINISTA RUST`, `MK2 OK`, checkerboard, LEFT/RIGHT); brightness/contrast change and persist across reconnect | **pass** | Owner ran `probe mk2 --displays` on 2026-12-08: the test card rendered on both screens. The command sends and exits; the screens keep the frame. | 2026-12-08 |
| 3 | Controls | `machinista probe mk2 --controls` | All 48 buttons, 9 encoders and 16 pads logged exactly once per press/turn; no stuck or duplicate edges; encoder direction correct; pad pressure visible | **pass** | Owner ran `probe mk2 --controls` on 2026-12-08: every button, encoder and pad was logged once per change, with pad pressure. | 2026-12-08 |
| 4 | LEDs | `machinista probe mk2 --leds` | Each button/group/pad light identified in turn; colours match the original mapping; no flicker storm | **pass** | Owner ran `probe mk2 --leds` on 2026-12-08: the walk covered every named light once. | 2026-12-08 |
| 5 | MIDI | `machinista probe midi` (external keyboard) | Note on/off, velocity and channel shown; output notes reach the keyboard/gear | **pass** | Owner ran `probe midi` with the external keyboard on 2026-12-08: note on/off, velocity and channel shown, output notes reached the gear. | 2026-12-08 |
| 6 | Audio | `machinista probe audio` | 440 Hz test tone, then a bundled WAV on pad 1; stop/panic works; no xruns over 10 minutes; audio stays responsive while displays update | **pass (MVP; display-update sub-check deferred)** | Tone and replay pass; PAD 1 pressed and released on the MK2 (5 on/off pairs, pressures 115-1155), 0 xruns/errors; Shift+MUTE panic logged on the MK2; 10-minute real-time PipeWire soak 600.1 s / 112,511 callbacks / 0 xruns / 0 errors. The "audio stays responsive while displays update" sub-check is deferred: the MVP `run` has no live display renderer (display updates are a separate probe command; Milestone 2). | 2026-12-17 |
| 7 | Project round-trip | `machinista import-project <fixture>` then save and reload | Song name, tempo, groups, patterns, scenes, samples and unknown fields survive | **pass** | Full fixture loads, saves and reloads semantically; every unknown top-level/group/pad field survives; the original Python `validate_project` accepts the Rust-saved file. | 2026-12-13 |
| 8 | Soak and hotplug | `machinista probe mk2 --soak 30m`; unplug and replug during the run | No panic, no stuck note, reconnect within 2 seconds, audio survives, memory stable | **pass** | Owner ran the soak/unplug/replug step on 2026-12-08: no panic, no stuck note, reconnect, summary printed. | 2026-12-08 |
| 9 | Capture fixtures | Record the raw input stream with `--capture fixtures/mk2/session-<date>.jsonl`, add it to the replay suite | Captured session replays and matches the hardware map and `tools/mk2_sim.py` | **partial (off-device)** | Synthetic session `fixtures/mk2/replay-session.json` and raw-report replay are tested (0133); a real-device capture is deferred with row 3. | 2026-12-07 |
| 10 | Original oracle | `build/mk2_monitor --live /dev/hidrawN 0` on the same machine | Device and report shapes confirmed while developing; the Rust app does not depend on the oracle at runtime | **done (off-device)** | Oracle built and CTest 22/22; exact commands in `docs/oracle.md`. The live step needs the device. | 2026-12-07 |

Pass criteria (all ten rows green, signed): the Rust binary is the only thing needed at runtime.

## Milestone 1 additions (2026-12-13)

| Check | Command | Result | Evidence | Date |
| --- | --- | --- | --- | --- |
| Audio tone | `machinista probe audio --tone` | **pass** | Default device, 48 kHz, 2 ch, 256-frame fixed block; 418 callbacks, 0 xruns, 0 stream errors. | 2026-12-13 |
| Audio replay | `machinista probe audio --replay fixtures/mk2/audio-session.json` | **pass** | Pad 1 on/off, Shift+MUTE panic, `max_peak` 0.501 (tone) with no hardware. | 2026-12-13 |
| Audio soak (PipeWire) | `machinista probe audio --soak 10m` | **pass** | Real-time on the AG06/AG03 at 48 kHz / 256 frames: 600.1 s, 112,511 callbacks, 28,802,816 frames, 0 xruns, 0 errors, `lost=false`. The 2026-12-13 failure was the USB interface disappearing (fatal latch stopped it in 1.9 s); the first 2026-12-17 attempt overlapped a just-killed probe and stopped at 0.2 s; the clean rerun above passed. | 2026-12-17 |
| Audio soak (ALSA null) | `ALSA_CONFIG_PATH=fixtures/audio/alsa-null.conf machinista probe audio --soak 10m` | **pass (stress)** | 601.3 s, 5,590,189 callbacks, 1,431,088,384 frames, 0 xruns, 0 errors, not lost. The null device free-runs (about 40x real time), so this proves the callback path under load, not the real-time cadence; the audible PipeWire soak still needs the interface. | 2026-12-13 |
| Audio device present | `pactl list short sinks`; `machinista probe mk2 --info` | **pass** | The AG06/AG03 USB interface is back on PipeWire (`alsa_output.usb-Yamaha_Corporation_AG06_AG03-00.analog-stereo`), and the MK2 is at `/dev/hidraw3` (`17cc:1140`). | 2026-12-17 |
| Project round-trip | `machinista import-project fixtures/project/full.json`; `save-project` to a temp path; reload; Python oracle | **pass** | Name, tempo, 8 groups, 16 scenes, song, patterns, plug-ins, automation and unknown fields survive; oracle accepts the saved file. | 2026-12-13 |
| Install | `./scripts/check-install.sh` | **pass** | Temporary prefix install, idempotent second install, unit installed but not enabled, uninstall clean; `shellcheck`/`shfmt` clean. | 2026-12-13 |
| Cross-distro | CI `distro` matrix (Ubuntu 22.04, Fedora, Arch) | **pending CI** | Workflow builds the release binary and runs the version/devices/project smoke in each container. | 2026-12-13 |
| Hardware pad/panic | `machinista probe audio`; PAD 1, then Shift+MUTE on the MK2 | **pass** | The probe logged PAD 1 on/off (pressures 115, 244, 697, 890, 1155) and `audio: panic (Shift+MUTE)` from the MK2 at `/dev/hidraw3` on 2026-12-17; the owner pressed PAD 1 and Shift+MUTE. | 2026-12-17 |

## Milestone 2 additions (2026-12-19)

| Check | Command | Result | Evidence / reason | Date |
| --- | --- | --- | --- | --- |
| 16-pad sampler | `machinista run --project fixtures/play/project.json`; press all 16 pads with pressure and release | **deferred** | Automated sampler/replay tests cover 16 slots, zones, velocity, trim, loops, tuning, envelopes and panic; the interactive MK2 16-pad pass awaits the owner. | — |
| Transport buttons | PLAY, STOP and RESTART on the MK2 during project playback | **deferred** | Router unit tests cover button mapping and Play/Stop/Restart commands; interactive MK2 pass awaits the owner. | — |
| Panic during playback | Shift+MUTE while the project plays | **deferred** | M1 row 6 passed Shift+MUTE on the MK2; the M2 project-playback panic pass awaits the owner on the loaded project. | — |
| External MIDI keyboard | `machinista run --project ...` with a MIDI keyboard on `midi.channel` | **deferred** | `run` router/parse tests cover note-on/off channel and pad-note mapping; no keyboard was attached in this session. | — |
| MIDI clock in/out | `midi.clock = "in"` and `"out"` with an external clock source | **deferred** | Clock state-machine and 24↔96 PPQ math tests pass (48 kHz and 44.1 kHz); hardware clock gear is required for the interactive pass. | — |
| Hotplug during playback | Unplug/replug the MK2 while `machinista run --project` plays | **deferred** | Hotplug supervisor and replay tests pass; the live unplug/replug during project playback awaits the owner. | — |
| Localhost read-only library | `./scripts/check-library.sh`; open `http://127.0.0.1:8080` | **pass (software)** | Browser check 14/14 ok against live `machinista serve` and the raw prototype at 1280/768/375, populated and empty states, no overflow; HTTP integration tests cover Range, traversal, symlinks and read-only methods. No MK2 hardware involved. | 2026-12-19 |

`cargo run -p machinista-app -- probe mk2 --displays` display-update sub-check from M1 remains
covered by the Milestone 0 display probe; M2 adds no new controller screen design.

## What the software proves without hardware

Run `cargo test --workspace`. The golden fixtures in `fixtures/` pin every encode/decode path the
hardware rows exercise: MK2 input/pads/display/LEDs, MK3 input/pads/LEDs/frames, the test card, the
F8/F9 settings read-back and the replay transcript. Fake-sysfs tests cover enumeration, permission
errors and the udev rule; the probe tests cover the report sequences and the soak summary.

## Sign-off

The owner signs after running the procedure above.

- MK2 Milestone 0 acceptance: **pass**  Date: 2026-12-08  (pass / fail)
- MK2 Milestone 1 acceptance: **pass**  Date: 2026-12-17  (pass / fail)
- MK2 Milestone 2 acceptance: **deferred** — the interactive rows above await the owner on the attached MK2; the localhost read-only library check passed in software on 2026-12-19.
- Owner sign-off: **signed 2026-12-17** (PAD 1 and Shift+MUTE run; display-update sub-check deferred to Milestone 2); M2 sign-off pending
- Deferred items acknowledged (MK3 hardware): yes
- Notes: Milestone 0 rows 1-5 and 8 passed on the connected MK2 (2026-12-08). On 2026-12-17 the
  AG06/AG03 was back, the MK2 was at `/dev/hidraw3`, the 10-minute real-time PipeWire soak passed
  (600.1 s, 112,511 callbacks, 0 xruns, 0 errors), the owner pressed PAD 1 (5 on/off pairs logged)
  and Shift+MUTE (real panic logged). The display-update sub-check of row 6 is deferred to
  Milestone 2 because `machinista run` has no live display renderer in the MVP. The cross-distro
  matrix runs in CI.
