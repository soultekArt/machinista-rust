# 0150 - Typed lossless song model and validation

Status: done
Phase: implement
Blocked by: none
Blocks: 0151, 0153, 0154
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Replace the Milestone 1 header-plus-JSON envelope in `machinista-core::project` with the full
typed `schema_version: 1` song model, still lossless.

- Model the top-level fields from `FEATURE.md` section 8: `schema_version`, `name`, `tempo`
  (keeping the JSON number form), `groups` (8-16), each group's 16 `pads`, `patterns`
  (16-1024, each 16 boolean lanes of 1-4096 steps), `pattern_lengths`, `pattern_created`,
  `events`, `extra_events`, `automation`, `groove`, `performance`, `plugins`, `macros`, `routing`;
  `scenes` (16-1024, one nullable pattern index per group), `song`, `timing`,
  `scene_created`, `scene_lengths`, `groove`, `gain`, `routing`, `bus_layout`, `sampling`,
  `arrangement` (mode SCENES/CLIPS and clips `{id, group, pattern, start, length, offset}`),
  `master_automation`, `arrangement_automation`, `arp`, `repeat_presets`, `file_id`.
- Model pad/track fields needed by Milestone 2 playback and presets: `sample`, `start`, `end`,
  `gain`, `mute`, `solo`, `name`, `source`, `note`, `channel`, `zones` (mapped with key/velocity
  ranges, trim, loop, tune, pan, envelope), `sampler`, `audio_loop`, `routing`, `plugins`, `macros`,
  `slice_source` and slices. Every struct uses `#[serde(default)]` and a flattened extra map so
  unknown fields survive at every depth.
- Validation mirrors the oracle validators in `app/model.py`, `app/timing.py`, `app/groove.py`,
  `app/automation.py`, `app/clip_arranger.py` and the sampler/pad limits: schema, tempo 40-240,
  name pattern, group/pad/pattern/scene/song/event/extra-event/clip/automation/timing/groove
  bounds, and routing/plugin shapes where validated by the oracle. Errors name the project/file
  and field and exit 1.
- Keep the existing `import-project <in>` summary and `save-project <in> <out>` atomic save
  working through the typed model. Saving must keep unknown fields and numeric tempo form.
- Fixtures: extend the fixture generator with a compact rich song fixture (16-pad group, patterns,
  events and extra events, scenes, song, a clip arrangement, automation lane, sampler zones and
  loop, timing/groove values) validated by the oracle, alongside the existing minimal/full
  fixtures. Add semantic round-trip tests that load, save and reload equal JSON values and check
  unknown fields at top, group, pad, plugin and event level.
- `scripts/check-project-oracle.sh` continues to show the original Python `validate_project`
  accepts a Rust-saved fixture when the oracle checkout is present.

## Acceptance tests

- Minimal, full and the new rich fixture load, validate, save and reload to a semantically equal
  `serde_json::Value`; every unknown field survives and tempo formatting is unchanged.
- Each invalid limit (schema, name, tempo, group count, pad count, pattern shape/length, scene
  shape/count, song index, clip overlap/range, automation key/point, timing/groove) exits 1 and
  names the offending field.
- Saving is atomic: a failure leaves the target untouched and no temp file behind.
- Rust-saved full and rich fixtures pass the oracle's `validate_project` when the oracle is present.
- `cargo test -p machinista-core -p machinista-app`, clippy and fmt clean.

## Outcome

Typed lossless model in `machinista-core::project` with flattened extras at every level,
oracle-shaped validation for groups/pads/patterns/scenes/song/events/timing/groove/clips/
automation/zones/sampler, rich fixture generated and validated by the Python oracle, and
semantic round-trip tests for minimal/full/rich plus invalid-field cases. Evidence:
`cargo test -p machinista-core` passed (12 unit + 16 config + 5 project tests);
`./scripts/check-project-oracle.sh fixtures/project/full.json` exited 0; clippy/fmt clean.
