# 0156 - Headless `machinista play` command

Status: done
Phase: implement
Blocked by: 0151, 0155
Blocks: 0157
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Add the headless/CI playback command that uses the shared project loader, sampler and sequencer.

- `machinista play FILE [--seconds N] [--offline OUT.wav] [--root DIR] [--mode scenes|song|clips]`:
  load and validate the project, resolve its relative samples against the project file/root,
  choose transport mode (default follows `arrangement.mode`: clips play the clip arrangement;
  scenes play the song when non-empty, otherwise scene 0; `--mode` overrides), preload samples and
  the sequence plan, and run the audio device in real time, or render `--seconds` offline with no
  audio device and write a raw stereo 32-bit float WAV to `OUT.wav` for tests/CI (no normalising
  master/export features from Milestone 3).
- Print project name, tempo, mode, device or offline path, duration/position and a final stats
  line (callbacks/frames/events/xruns/overflow); Ctrl-C stops cleanly and exits 0. Invalid project
  exits 1, missing audio device exits 3 when a device is needed, missing samples print a clear
  warning naming the path and skip the affected voice.
- Keep `probe audio` behavior working; share the project/session engine code rather than
  duplicating a second renderer.
- Add a small synthetic project fixture in `fixtures/` referencing the bundled sample through a
  relative path so offline playback tests run in CI; document the command and options in
  `README.md` (including that offline is a test aid, not the Milestone 3 exporter).

## Acceptance tests

- `machinista play <synthetic project> --seconds 1 --offline out.wav` exits 0 with no audio
  hardware and writes a non-silent stereo 32-bit float WAV of the expected frame count; event
  timing/peak matches the expected offline render at 48 kHz and 44.1 kHz.
- `--mode clips` uses clip windows/offsets; scenes/song modes play the right scenes; `--seconds`
  bounds the render and Ctrl-C stops real-time playback cleanly.
- Invalid project exits 1 naming the field; a missing sample prints a warning naming the path and
  still plays other content; a missing device in real-time mode exits 3 with a clear message.
- `cargo test -p machinista-app`, clippy and fmt clean.

## Outcome

Added `machinista play FILE [--seconds N] [--offline OUT.wav] [--mode scenes|song|clips]` with
shared session loader, plan compilation, sampler preload, real-time host path and offline raw
stereo 32-bit float WAV render; missing samples warn and continue. Added
`fixtures/play/project.json`. Evidence: `cargo test -p machinista-app --test cli` passed including
offline WAV header/frames/peak assertions and mode/missing-sample/error cases; clippy/fmt clean.
