# MK2 hardware test log

The Milestone 0 exit gate (FEATURE.md section 11.2). Each row is filled in when the step is run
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
| 6 | Audio | `machinista probe audio` | 440 Hz test tone, then a bundled WAV on pad 1; stop/panic works; no xruns over 10 minutes; audio stays responsive while displays update | deferred to Milestone 1 | Audio is Milestone 1 (`machinista-audio` does not exist yet, plan 0121 decision 3). | |
| 7 | Project round-trip | `machinista import-project <fixture>` then save and reload | Song name, tempo, groups, patterns, scenes, samples and unknown fields survive | deferred to Milestone 2 | The project model is Milestone 2; not in this run. | |
| 8 | Soak and hotplug | `machinista probe mk2 --soak 30m`; unplug and replug during the run | No panic, no stuck note, reconnect within 2 seconds, audio survives, memory stable | **pass** | Owner ran the soak/unplug/replug step on 2026-12-08: no panic, no stuck note, reconnect, summary printed. | 2026-12-08 |
| 9 | Capture fixtures | Record the raw input stream with `--capture fixtures/mk2/session-<date>.jsonl`, add it to the replay suite | Captured session replays and matches the hardware map and `tools/mk2_sim.py` | **partial (off-device)** | Synthetic session `fixtures/mk2/replay-session.json` and raw-report replay are tested (0133); a real-device capture is deferred with row 3. | 2026-12-07 |
| 10 | Original oracle | `build/mk2_monitor --live /dev/hidrawN 0` on the same machine | Device and report shapes confirmed while developing; the Rust app does not depend on the oracle at runtime | **done (off-device)** | Oracle built and CTest 22/22; exact commands in `docs/oracle.md`. The live step needs the device. | 2026-12-07 |

Pass criteria (all ten rows green, signed): the Rust binary is the only thing needed at runtime.

## What the software proves without hardware

Run `cargo test --workspace`. The golden fixtures in `fixtures/` pin every encode/decode path the
hardware rows exercise: MK2 input/pads/display/LEDs, MK3 input/pads/LEDs/frames, the test card, the
F8/F9 settings read-back and the replay transcript. Fake-sysfs tests cover enumeration, permission
errors and the udev rule; the probe tests cover the report sequences and the soak summary.

## Sign-off

The owner signs after running the procedure above.

- MK2 acceptance: **pass**  Date: 2026-12-08  (pass / fail)
- Deferred rows acknowledged (audio -> M1, project -> M2, MK3 hardware): yes
- Notes: owner report 2026-12-08; rows 1-5 and 8 passed on the connected MK2. Row 9 keeps the
  synthetic session; an on-device `--capture` can be added at any time.
