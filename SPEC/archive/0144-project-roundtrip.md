# 0144 - Lossless project read/save round-trip

Status: done
Phase: implement
Blocked by: none
Blocks: 0145, 0146, 0147
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Read and save the existing `schema_version: 1` format without losing anything, through a CLI.

- `machinista-core::project`: `ProjectDocument` with typed `schema_version`, `name`, `tempo` and a
  flattened `serde_json::Map<String, Value>` for every other field. Validation mirrors
  `app/model.py::validate_project`: schema 1, tempo 40-240, name `[A-Za-z0-9 _-]{1,32}`, 8-16
  groups, 16-1024 scenes, song indices in range. Unknown fields at any depth survive untouched.
- Atomic save: write a sibling temp file, fsync, rename, fsync the directory (matching
  `app/storage.py`); pretty JSON with a trailing newline. A failed save leaves the target unchanged
  and removes the temp file.
- Fixtures: extend `fixtures/generate.py` with `fixtures/project/minimal.json` (the `new_project()`
  shape) and `fixtures/project/full.json` (all top-level keys, 8 groups with pads/patterns/plugins/
  automation, plus unknown top-level and nested fields). Keep them compact; do not commit the
  800 KB personal project.
- CLI: `machinista import-project <path>` loads, validates and prints name, tempo, groups, scenes,
  song length and preserved-field count; `machinista save-project <in> <out>` loads, validates and
  saves atomically. Errors exit 1 and name the field and the file. `--help` documents both.
- Optional `scripts/check-project-oracle.sh`: if `MACHINISTA_ORACLE` (default
  `/home/riban/Apps/machinista`) exists, import its `app.model.validate_project` and validate the
  Rust-saved full fixture; it is a manual check, not a CI dependency.
- `README.md`: document both commands and the preserved-field behaviour.

## Acceptance tests

- Minimal and full fixtures load, save and reload to a semantically equal `serde_json::Value`;
  every unknown field and the numeric formatting of tempo survive.
- Invalid schema, tempo, name, group count, scene count and song index each exit 1 naming the field.
- A missing input file exits 1; a save failure leaves no partial output and no `.tmp`.
- `machinista save-project fixtures/project/full.json <tmp>` is accepted by the original Python
  `validate_project` when the oracle is present (recorded in the ticket outcome).
- `cargo test -p machinista-core -p machinista-app`, clippy and fmt clean.

## Outcome

Added `machinista-core::project` (typed header, flattened preserved
JSON map, oracle-shaped validation, atomic temp/fsync/rename save), compact `fixtures/project/`
minimal and full fixtures with unknown fields, `import-project`/`save-project`, and the optional
`scripts/check-project-oracle.sh`. Rust tests round-trip both fixtures semantically and preserve
unknown fields; the Python `validate_project` accepts the Rust-saved full fixture. CLI tests cover
the summary, save/reload and invalid tempo. 18 app CLI tests pass.
