# 0126 - Core config, errors, logging and CLI skeleton

Status: done
Phase: implement
Blocked by: 0124
Blocks: 0132, 0135
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: none
Comments: none

## Scope

Give the native binary its foundation: configuration, error vocabulary, logging and a CLI that
fails clearly before any device code exists.

- `machinista-core`: config struct loaded from `$XDG_CONFIG_HOME/machinista/config.toml` (defaults
  when absent), XDG state/cache/log paths, `thiserror` error types, the documented exit codes
  (0 success, 1 user/config, 2 device, 3 audio, 4 internal), and a `tracing` subscriber writing to
  the state log directory plus the console. Environment overrides for tests.
- `machinista-app`: `clap` CLI with global `--config`, `--log-level`, `--version`; `devices` and
  `doctor` implemented against the config paths (device enumeration arrives in 0132; the commands
  must not pretend); `probe` subcommands can be present but report a clear not-yet-implemented
  message until their ticket lands.
- No `unwrap`/`expect` on user input, device paths or files. A missing config is normal.
- `README.md` documents every config key and the exit codes.

## Acceptance tests

- Config tests: missing file -> defaults; valid TOML -> values; invalid TOML -> exit 1 with a
  message naming the file and key; `XDG_CONFIG_HOME`/`XDG_STATE_HOME` overrides are honoured.
- `machinista --version` prints the binary name and version; `machinista devices` and
  `machinista doctor` run without a device and exit with the documented code (0 with a clear
  "no controller" status, not a panic).
- Logging writes to `$XDG_STATE_HOME/machinista/logs/` and never logs secrets or the user's home
  path beyond the config root.
- Exit-code mapping is unit-tested; clippy and fmt clean.
- README lists every config key, the log location and the exit codes.

## Outcome

Implemented 2026-12-07.

- `machinista-core` gained four modules: `paths` (`Xdg::resolve`/`from_env`, config/state/cache
  roots and the log file), `config` (`Config`, `LogConfig`, `ControllerConfig`, `Mk2Config`,
  `LogLevel`, `ConfigError` with `Read`/`Parse`/`Invalid`, range validation, `deny_unknown_fields`,
  dotted keys from `serde_path_to_error`), `exit` (`ExitCode` 0-4 and the config/path mappings) and
  `logging` (stderr + append-only file, one-file rotation at 1 MiB, `LogError`).
- `machinista-app`: `--config`, `--log-level`, `--version` (global) and `run`/`devices`/`doctor`/
  `probe`. `devices` and `doctor` exit 0 without hardware and print what is not checked yet;
  `probe mk2|mk3|midi|audio` prints the not-yet-implemented ticket and exits 1; an unknown surface
  exits 1. A bad config exits 1 naming the file and the dotted key. Logging failure warns and the
  command continues. No `unwrap`/`expect` outside test code.
- `README.md` documents the four config keys with defaults, the XDG roots, the log location and
  rotation, and the exit-code table; the stale `probe mk2 --displays` quick-start line is gone.
- Tests (real exit codes): `cargo test -p machinista-core` 5 unit + 12 integration, all pass;
  `cargo test -p machinista-app` 11 CLI + 2 version tests, all pass; `cargo test --workspace`
  exit 0; `cargo test -p web --no-default-features --features server` 42/42;
  `cargo test -p web --all-features` 59/59; `cargo fmt --check` clean; clippy with `-D warnings`
  clean. Browser gates unchanged by this ticket: `npm run check` 35/35, `npm run prototype` 35/35,
  `npm run css:check` clean, `./scripts/check-skills.sh` clean.
- `cargo deny check` was not run: `cargo-deny` is still not installed on this machine.

## Review

Developer confirmed on 2026-12-07 when invoking `implement`; accepted as done.
