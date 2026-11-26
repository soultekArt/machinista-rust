# 0108 - Local browser checks find the Dioxus CLI

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
Found by: the 0097 run (`npm run check` failed with `spawn dx ENOENT` on 2026-11-25)

## Scope

`npm run check` builds the wasm client with the cargo-installed `dx` before running Playwright. The
toolchain gate did not check `dx`, the README did not list it, and `e2e/lib.mjs` only used `dx` from
PATH (or `DX`). On a machine where cargo's bin directory is not on PATH the browser check failed
with a bare `ENOENT`.

- Resolve `dx` once in `e2e/lib.mjs`: `DX` when set, else `$CARGO_HOME/bin/dx`, else
  `~/.cargo/bin/dx`, else `dx`; use it for both `ensureServer` and `buildPreview`.
- Add a Dioxus CLI check to `scripts/check-toolchain.sh` (accept the resolved cargo path), with the
  install action `cargo install dioxus-cli --version 0.7.10 --locked`.
- Add the CLI to `README.md` Requirements and fix the local command (`npm exec dx` is not the
  cargo-installed CLI); mention `DX` as the override when `dx` lives elsewhere.
- Do not change the container build: `Containerfile` already installs the same pinned CLI.

## Acceptance tests

- `./scripts/check-toolchain.sh` reports the Dioxus CLI as present when it is at the cargo path and
  missing with an install line when it is not.
- `npm run check` works without a `DX` environment variable on a machine where `dx` is only under
  `$CARGO_HOME/bin`/`~/.cargo/bin`; the same command still respects an explicit `DX`.
- The shell and browser suites are unchanged; `shellcheck`/`shfmt` and `npm run lint` stay clean.
EOF
## Outcome

Implemented 2026-11-25. `e2e/lib.mjs` resolves `DX` from the environment, then
`$CARGO_HOME/bin/dx`, then `~/.cargo/bin/dx`, then PATH; both the client build and the standalone
server use it. `check-toolchain.sh` reports `dioxus-cli` and gives the pinned install command when
missing. `README.md` lists the CLI, uses `dx build --web` for the local run and documents `DX`.

Verified: `./scripts/check-toolchain.sh` prints `ok dioxus-cli` and exits 0; `npm run lint:shell`
clean; `npm run check` without a `DX` environment variable exits 0 (12/12 app + 35/35 shell).
