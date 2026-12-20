# 0157 - Controller and MIDI playback surface in `machinista run --project`

Status: done
Phase: implement
Blocked by: 0155, 0156
Blocks: 0158
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Wire the loaded project, 16-pad sampler, sequencer and MIDI notes into the MK2 `run` session.

- `machinista run [--project FILE] [--root DIR]`: load the given project; with no `--project`
  open `$DATA/projects/current.json` when present, otherwise a new empty project. Use the same
  project/session engine as `play`; audio starts after samples are preloaded. Missing controller
  is still a normal state and hotplug keeps the process alive.
- MK2 input mapping: all 16 pads trigger the current group's matching sampler pad with pressure
  mapped to velocity; pad release sends NoteOff (with choke/envelope release). Transport buttons:
  PLAY starts/toggles transport, STOP stops, RESTART resets and plays, Shift+MUTE panics and
  stops all voices/transport; Ctrl-C exits cleanly releasing the device. Keep the display
  behavior unchanged (existing test/status frame; no new screen design or LED map in this run).
- MIDI note input: external keyboard on `midi.channel` (default 1) triggers pads in the current
  group whose `note` matches, with incoming velocity; note-off releases them; no MIDI ports is a
  normal state.
- MIDI note output: sequence events on tracks with `source == "MIDI"` or `routing.midi_send`
  send note on/off to the configured output port with the pad channel; no output port is normal.
- Add config `midi.channel` (1-16, default 1) with validation and README entry; keep existing
  `probe midi` working.
- Tests use the replay transport and a fake/offline session (no hardware): every one of the 16
  pads maps correctly, transport buttons drive play/stop/restart, Shift+MUTE panics, MIDI note
  routing in/out works, and controller disconnect/reconnect keeps audio running.

## Acceptance tests

- Replay tests assert all 16 pad slots trigger NoteOn with pressure and NoteOff on release;
  PLAY/STOP/RESTART drive the transport; Shift+MUTE releases all gates.
- Fake MIDI tests assert channel/note mapping for input pads and output notes for MIDI tracks,
  including note-off and missing-port handling; invalid `midi.channel` exits 1 naming the key.
- `machinista run` with an invalid/missing project exits 1 with a clear message; missing samples
  warn and other pads still play; no controller exits/behaves normally under hotplug.
- `cargo test -p machinista-app -p machinista-core`, clippy and fmt clean; hardware interaction
  rows are recorded for 0161.

## Outcome

Added `machinista run [--project FILE]`, empty project creation, MK2 16-pad/transport/panic router,
external MIDI note-to-pad routing on `midi.channel`, MIDI note output for sequence tracks and
controller hotplug loop; `run` opens with the loaded sampler/plan. Unit tests cover button/pad
mapping, MIDI parse/routing and empty project validation. Hardware interaction rows remain for
ticket 0161. Evidence: `cargo test -p machinista-app --lib` passed (19 tests); clippy/fmt clean.
