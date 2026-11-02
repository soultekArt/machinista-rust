# 0001 - Preview/prod mode switch

Status: done
Blocked by: none
Blocks: 0002, 0003, 0004, 0008

## Scope

- Add `preview` cargo feature to `crates/server` (not default in prod image).
- `AppMode` value object in `crates/shared` with `preview`/`prod`.
- `main.rs` reads `APP_MODE`; in a prod build a `preview` value is rejected with a clear error.

## Acceptance

- `cargo build -p server` and `cargo build -p server --features preview` both compile.
- Test: `AppMode::from_env_value("preview")` parses; unknown value errors.
- Clippy and fmt clean.

## Outcome (2026-11-02)

- `server` gains a `preview` feature (off by default, so prod builds exclude the code).
- `shared::AppMode` parses `APP_MODE`; `for_binary(value, preview)` refuses `preview` in a build without the feature; `main` logs the mode and exits 2 on a bad value.
- Tests cover parsing, rejection and prod default.
