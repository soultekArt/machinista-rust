# 0001 - Preview mode is a compile-time cargo feature

Status: accepted (2026-11-02; amended 2026-11-25)

## Context

Review tooling (the shell, the Inspect sidebar, comment routes) must never reach a visitor in
production, and the template must be able to prove it.

## Decision

`preview` is a Cargo feature of `crates/server`, off in the prod image. A binary built without it
has no review routes and refuses `APP_MODE=preview` (`AppMode::for_binary`, exit 2).

## Consequences

- `cargo clippy --all-features` cannot see the prod-only `#[cfg(not(feature = "preview"))]` code,
  so `cargo test -p server` without the feature is the prod path's only guard; both test sets are
  shipped gates (`AGENTS.md`).
- `APP_MODE` is validated once at startup and then ignored.

## Amendment (2026-11-25)

The feature lives on `crates/web`, not `crates/server`. The prod path is
`cargo test -p web --no-default-features --features server`; the preview path is
`cargo test -p web --all-features`. The Dioxus port (ADR 0004) did not change the decision; the
prod router test and `scripts/prod-smoke.sh` are the split's checks.
