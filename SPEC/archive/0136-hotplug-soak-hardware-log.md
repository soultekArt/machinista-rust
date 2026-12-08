# 0136 - Hotplug, soak and hardware test log

Status: done
Phase: implement
Blocked by: 0133, 0134, 0135
Blocks: 0137
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

Make a disconnected controller a normal, recoverable state and give the owner a repeatable
acceptance run.

- Supervise hidraw enumeration every 1-2 seconds; on connect open and start input/display/output;
  on disconnect stop only that controller's workers and release the fd. A disconnect never kills
  the process and never panics.
- Reconnect within 2 seconds after replug; no stuck worker, no leaked fd, no duplicate session.
- `machinista probe mk2 --soak 30m`: run the probe (displays/controls/LEDs) for a duration, count
  input events, display frames, write errors and reconnects, and print a summary. Ctrl-C stops it
  and prints the partial summary.
- `docs/hardware-test-log.md`: fill the MK2 rows for enumerate, displays, controls, LEDs, MIDI,
  soak/hotplug and fixtures; mark audio/project as `deferred to Milestone 1` with the reason.
- The soak output and log never contain personal paths or secrets.

## Acceptance tests

- A fake transport/session test simulates unplug/replug and asserts: process alive, session
  restarted once, no duplicate events, no panic.
- The reconnect loop backs off at 1-2 s and does not busy-spin (a counter test).
- `probe mk2 --soak 30s` (short test duration) prints a summary and exits 0; Ctrl-C prints the
  partial summary and exits 0.
- The hardware log has every FEATURE.md section 11.2 step, each `pass`, `fail` or `deferred` with a
  reason; no row is silently blank.
- The log template is linked from `README.md`.

## Outcome

Implemented 2026-12-07. `probe/session.rs`: `Supervisor` (one connect/disconnect transition per change,
retry clamped to 250-10000 ms, default 1500, never busy-spins), `Soak` counters with a summary that
contains no paths, and `parse_duration` (`30s`, `30m`, `1500ms`). `probe mk2 --soak <duration>` runs
the replay session or the live supervisor loop and prints the summary on completion or Ctrl-C. The
hardware log now names every FEATURE.md 11.2 row with `deferred`/`partial`/`done` and a reason, and
is linked from the README. Tests: supervisor/replug, backoff clamp, duration parsing, summary and a
CLI soak run.

## Review

Developer confirmed on 2026-12-08 that the MK2 acceptance procedure passed; ticket accepted as done.
