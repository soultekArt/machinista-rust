# 0135 - MIDI notes in and out

Status: done
Phase: implement
Blocked by: 0126
Blocks: 0136
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

External MIDI keyboards and gear talk to the binary; MIDI clock stays for the sequencing milestone.

- `midir` input and output; enumerate ports; a config-selected input/output device with a clear
  "no MIDI ports" message.
- `machinista probe midi`: list ports, print note on/off with note name, velocity and channel, and
  send a short note on/off to the selected output.
- Note off, note on with velocity 0, running status and channel separation are handled correctly.
- MIDI work runs on its own thread; it never blocks controller input or display output.
- No clock, no sync, no MPE in this ticket.

## Acceptance tests

- Port enumeration is tested with a fake backend; no ports is a normal state, not an error.
- A virtual/loopback test (or a fake backend) round-trips note on/off, velocity and channel.
- Note on with velocity 0 is treated as note off; running status is accepted.
- `probe midi` lists ports and exits 0 without a device, with a clear message.
- The MIDI thread stops cleanly on Ctrl-C.
- The hardware log records the external-keyboard step as deferred if no keyboard is attached.

## Outcome

Implemented 2026-12-07. `probe/midi.rs`: a streaming parser (note on/off, velocity 0 as off, running
status, channel separation, realtime bytes, split messages) and `midir` port enumeration; `probe midi
--list` exits 0, without `--list` it listens and sends a C4 note on/off to the chosen output. Config
gains optional `midi.input`/`midi.output`. Tests: parser unit tests and a CLI list test. The
external-keyboard round trip stays deferred in the hardware log.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
