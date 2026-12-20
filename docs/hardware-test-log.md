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
| 16-pad sampler | `machinista run --project <copy of play fixture>`; press all 16 pads with pressure and release | **pass** | Owner ran the live MK2 session (temporary copy of the play fixture with bundled sample on all 16 pads, HDA analog output at 48 kHz, `/dev/hidraw0`); all 16 pads sounded with pressure/release and no stuck notes. | 2026-12-20 |
| Transport buttons | PLAY and RESTART on the MK2 during project playback | **pass** | Owner ran the live session: `PLAY` started playback; `RESTART` reset/played; `PLAY` again stopped playback (`state.playing true→false`, AudioCommand::Stop; MK2 has no separate STOP button, PLAY toggles) and display/LED returned to `STOP`. | 2026-12-20 |
| Panic during playback | Hold SHIFT then press MUTE while the project plays | **pass** | Owner ran the live session: `SHIFT` + `MUTE` stopped the sound and the display showed `CHOKE ALL NOTES`; debug event trace confirmed button 39 then 47 with message update. | 2026-12-20 |
| External MIDI keyboard | `machinista run --project ...` with a MIDI keyboard on `midi.channel` | **not run — deferred** | Not run before run close: no external MIDI keyboard was attached, and ALSA sequencer access reported `/dev/snd/seq` permission denied in this session. Revisit after the post-run pivot. | — |
| MIDI clock in/out | `midi.clock = "in"` and `"out"` with an external clock source | **not run — deferred** | Not run before run close: no external clock source/gear was attached. Hardware clock gear is required for the interactive pass; revisit after the post-run pivot. | — |
| Hotplug during playback | Unplug/replug the MK2 while `machinista run --project` plays | **not run — deferred** | Not run before run close at owner's direction; the live unplug/replug test is frozen with this run and will be revisited after the pivot. | — |
| Localhost read-only library | `./scripts/check-library.sh`; open `http://127.0.0.1:8080` | **pass (software)** | Browser check 14/14 ok against live `machinista serve` and the raw prototype at 1280/768/375, populated and empty states, no overflow; HTTP integration tests cover Range, traversal, symlinks and read-only methods. No MK2 hardware involved. | 2026-12-19 |

`cargo run -p machinista-app -- probe mk2 --displays` display-update sub-check from M1 remains
covered by the Milestone 0 display probe; M2 adds no new controller screen design.

## Phase 2.5 controller core additions (2026-12-20)

The owner ran a live MK2 pass on `/dev/hidraw0` with a temporary copy of the play fixture
(`/tmp/opencode/mk2-pass/project.json`, all 16 pads assigned the bundled sample) and HDA analog
audio at 48 kHz. The run was closed at the owner's direction after the first live batch; rows that
were not reached are logged explicitly as **not run** so the post-run pivot can revise them. No
unrun test is claimed as passed.

| Check | Command / workflow | Status | Evidence / reason | Date |
| --- | --- | --- | --- | --- |
| Live displays and LEDs | `machinista run --project ...`; observe both screens and live LED reports while playing/editing | **pass** | Owner observed the live PAD status display, both screens, transport/tempo/metronome feedback and LED states during pads/groups/transport/tempo/panic tests. | 2026-12-20 |
| Group / pad / scene selection | Select all A-H groups and 16 pads, switch scenes and watch display/LED feedback | **partial** | Owner confirmed all 16 pads and groups A-H select, sound and update LEDs/display. Scene selection/switch was next in the batch and **not run** before run close. | 2026-12-20 |
| Transport / tempo / count-in / metronome | PLAY/STOP/RESTART, TEMPO encoder, SHIFT+PLAY metronome, SHIFT+REC count-in and RECORD SETTINGS | **partial** | Owner confirmed PLAY toggle start/stop, RESTART, TEMPO encoder (coarse/fine), SHIFT+PLAY metronome and RECORD SETTINGS E1/E4/E5/F1–F3. Count-in was not reached; **not run** before run close. | 2026-12-20 |
| BROWSE / sample assign | BROWSE folders, assign a WAV; check playback and LED/display messages | **not run** | Not reached before run close at owner's direction; replay tests pass but no hardware claim. Revisit after pivot. | — |
| Preset apply | Apply Sound and Group presets, cancel and error paths | **not run** | Not reached before run close at owner's direction; replay tests pass but no hardware claim. Revisit after pivot. | — |
| STEP / EVENT / PATTERN GRID editing | Enter steps/notes, edit velocity/pitch/length/probability, erase, undo/redo | **not run** | Not reached before run close at owner's direction; golden/replay tests pass but no hardware claim. Revisit after pivot. | — |
| Real-time recording | Arm REC, record with count-in/metronome, overdub and replace, stop/panic, undo | **not run** | Not reached before run close at owner's direction; replay tests pass at 48/44.1 kHz but no hardware claim. Revisit after pivot. | — |
| Scene / song / clip editing | Change scene slots/duplicate/clear, reorder song, add/edit/delete clips, play Scenes/Song/Clips | **not run** | Not reached before run close at owner's direction; replay/golden tests pass but no hardware claim. Revisit after pivot. | — |
| Save / autosave recovery | `SHIFT+ALL` or PROJECT F1 save; read-only path error; interrupted edit recovery; restart `run` | **partial** | Live autosave recovery was observed: after tempo edits the restarted `run` printed `autosave: recovered` and restored tempo `130.98` from the checkpoint. Explicit save, read-only error and saved-state restart were **not run** before run close. | 2026-12-20 |

Phase 2.5 software evidence (local gate, no MK2 hardware involved): `cargo fmt --check`, `cargo
clippy --workspace --all-targets --all-features -- -D warnings`, `cargo test --workspace`
(including `screens_golden` 3/3, `controller_session` 37/37 and `realtime` 6/6), both web test
modes, `npm run css:check`, `npm run lint`, `npm run check`, `./scripts/package.sh --check`,
`./scripts/check-project-oracle.sh`, `./scripts/commit-gate.sh --full` and `./scripts/prod-smoke.sh`
are recorded in `CONTEXT.md` and ticket 0181 as passing (commit gate `--full` exit 0 including
install check and navigation 17/17, prod smoke exit 0 after pruning unused podman images following
a full host disk; `cargo audit` skipped: not installed; packaging builders absent locally and
reported as skips). The two live `machinista run` sessions on the HDA analog device each ended with
an idle audio stream loss (`errors=1, lost=true`, exit 3) after several minutes; the session was
restarted between batches (and autosave recovered the edit). MK3 hardware remains unclaimed and
code-complete only; no MK3 hardware claim is made.

## What the software proves without hardware

Run `cargo test --workspace`. The golden fixtures in `fixtures/` pin every encode/decode path the
hardware rows exercise: MK2 input/pads/display/LEDs, MK3 input/pads/LEDs/frames, the test card, the
F8/F9 settings read-back and the replay transcript. Fake-sysfs tests cover enumeration, permission
errors and the udev rule; the probe tests cover the report sequences and the soak summary.

## Sign-off

The owner signs after running the procedure above.

- MK2 Milestone 0 acceptance: **pass**  Date: 2026-12-08  (pass / fail)
- MK2 Milestone 1 acceptance: **pass**  Date: 2026-12-17  (pass / fail)
- MK2 Milestone 2 acceptance: **partial — 3 pass, 3 not run** — 16-pad sampler, transport buttons and panic during playback passed on the MK2 (2026-12-20); external MIDI keyboard, MIDI clock in/out and hotplug during playback were not run before run close. The localhost read-only library check passed in software on 2026-12-19.
- MK2 Phase 2.5 controller-core acceptance: **partial — not complete at run close** — live displays/LEDs passed; group/pad/scene and transport/tempo/count-in/metronome rows were partial (scene switch and count-in not run); BROWSE/sample assign, preset apply, STEP/EVENT/grid editing, real-time recording and scene/song/clip were **not run**; save/autosave recovery was partial (live autosave recovery observed, explicit save/read-only error not run). The remaining tests are logged as not run and frozen with this run for the post-run pivot.
- Owner sign-off: **signed 2026-12-20 for the passed/partial live checks listed above**; M2 and Phase 2.5 rows marked **not run** are explicitly deferred to the post-close pivot, not claimed as passed. Prior M0/M1 sign-off: 2026-12-08 / 2026-12-17.
- Deferred items acknowledged (MK3 hardware): yes (code-complete/golden-tested only; no MK3 hardware claim)
- Notes: Milestone 0 rows 1-5 and 8 passed on the connected MK2 (2026-12-08). On 2026-12-17 the
  AG06/AG03 was back, the MK2 was at `/dev/hidraw3`, the 10-minute real-time PipeWire soak passed
  (600.1 s, 112,511 callbacks, 0 xruns, 0 errors), the owner pressed PAD 1 (5 on/off pairs logged)
  and Shift+MUTE (real panic logged). The display-update sub-check of row 6 is deferred to
  Milestone 2 because `machinista run` has no live display renderer in the MVP. The cross-distro
  matrix runs in CI.
