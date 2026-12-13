# 0124 - Workspace, harness reset, CI and licence

Status: done
Phase: implement
Blocked by: 0123
Blocks: 0125, 0126
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/home.html`
Comments: none

## Scope

Make the repository build both layers with one gate, and translate the approved review home into
the Dioxus harness.

- **Workspace:** add `crates/machinista-core`, `crates/machinista-controller`,
  `crates/machinista-testkit` and `crates/machinista-app` to the root workspace, each a real crate
  with a minimal public surface (no empty placeholder crates; `machinista-audio` waits for M1).
  Pin the toolchain in `rust-toolchain.toml`; the native crates use edition 2024, the harness keeps
  its current edition.
- **Binary:** `cargo run -p machinista-app -- --version` prints `machinista <version>` and exits 0.
- **Harness reset:** replace the Soultek identity and home page with the review dashboard from 0123
  (`crates/shared/src/site.rs`, `crates/web/src/app.rs`, `crates/web/src/layout.rs`,
  `crates/web/src/pages/home.rs`, `SPEC/assets/manifest.webmanifest` and the PWA copy). Remove or
  archive Soultek-only assets and the subscribe form if the dashboard does not use them. Do not
  edit the template-owned `preview/`, `manage/`, `serve.rs` or `content.rs`.
- **Checks:** point `e2e/checks.json` at the `home` prototype and the dashboard ids; keep
  `npm run css:check`. Rewrite `e2e/prototype.mjs`'s fixed Soultek checks (ids, card, subscribe
  states, `EXPECTED_PROTOTYPE`) for the dashboard and `probe.html`, and remove or replace the
  app-specific `card-video.mjs`, `content-editing.mjs` and `subscribe-states.mjs` scripts so no
  check is measured against the previous app (the app-reset rule). Make the local `dx build --web`
  path work without the missing `x86_64-linux-musl-gcc` (choose a client-only build, document the
  `musl` package in `check-toolchain.sh`, or keep a local wrapper on `PATH`); the browser checks
  must run on this machine. The 2026-12-06 workaround is a user-level extraction of Arch's `musl`
  package at `~/.local/musl` with `~/.local/bin/x86_64-linux-musl-gcc` on `PATH`; `dx build --web`
  then completes. Make this reproducible in the repo (`check-toolchain.sh` guidance or a
  client-only dx build) so a fresh clone does not depend on that machine-local shim.
- **Licence:** replace `LICENSE` with GPL-3.0-or-later, add `THIRD_PARTY_NOTICES.md` with the
  template MIT notice and the original Machinista source offer, and set `license` in every native
  package.
- **Gate:** `cargo deny` config and CI entry; `README.md` gains native build/run sections.
- **Boundary:** a test or script asserts that no `machinista-*` crate depends on `web`/`shared` and
  no harness crate depends on `machinista-*`.

## Acceptance tests

- `cargo build -p machinista-app` and `cargo run -p machinista-app -- --version` succeed.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`,
  `cargo test --workspace`, `cargo deny check` pass.
- The dashboard renders at `/` and matches `SPEC/html/home.html`; `npm run check` passes,
  `npm run prototype` passes, `npm run css:check` passes.
- `./scripts/check-toolchain.sh` and `./scripts/check-skills.sh` pass.
- `cargo build -p web --features preview` and `dx build --web` succeed on this machine.
- No Soultek identity remains in `crates/shared/src/site.rs`, the home page or the manifest.
- The two dependency directions are enforced by a test.
- `LICENSE` is GPLv3, `THIRD_PARTY_NOTICES.md` exists, and packages declare
  `GPL-3.0-or-later`.


## Outcome

Implemented 2026-12-07:

- Native workspace: `machinista-core`, `machinista-controller`, `machinista-testkit` and
  `machinista-app` (binary `machinista`). `cargo run -p machinista-app -- --version` prints
  `machinista 0.1.0`; the boundary test keeps the native crates and the review harness apart.
- Licence/notices: GPL-3.0-or-later, `THIRD_PARTY_NOTICES.md`, `deny.toml`, CI workflow and the
  musl-gcc toolchain check.
- Harness reset: the dashboard is the Dioxus home (`crates/web/src/pages/home.rs`, `layout.rs`,
  `app.rs`), the six dashboard fields are in `crates/shared/src/site.rs`, Soultek assets, the
  subscribe form and the old `index` prototype are gone, the PWA/manifest/service worker identify
  Machinista Rust, and the wasm frame keeps `?__preview_frame=1` after hydration.
- Gate evidence: `npm run check` on the rebuilt stack passes `shots` 12/12 and `prototype` 35/35;
  `cargo test -p web --no-default-features --features server` 42/42; `cargo test -p web
  --all-features` 59/59; `cargo test --workspace` exit 0; `cargo fmt --check`, clippy with
  `-D warnings`, `npm run css:check`, `./scripts/check-skills.sh` pass.
- `cargo deny check` was not run: `cargo-deny` is not installed on this machine. `deny.toml` and
  the CI action are in place; install `cargo-deny` before the release gate.

## Review

Developer sign-off 2026-12-07: accepted as done. The unrun `cargo deny check` is carried forward to
the release gate (0137), not reopened here.
