# 0183 - Host-native dev preview, per-project Podman identity, cached container builds and watch mode

Status: done
Phase: implement
Blocked by: none
Blocks: 0187
Plan: `SPEC/plans/0182-review-harness-hardening.md`
Prototype: none (developer tooling; ADR 0017)
Comments: none

## Scope

Make the default review stack fast to iterate on without giving up container parity/prod builds.

- `scripts/build-preview.sh`: shared host debug build (Tailwind CSS, `dx build --web`, `cargo build
  -p web --features preview`, write `target/preview-build.id`).
- `scripts/dev-stack.sh`: host-native preview default with PID/log under `target/`; PocketBase
  container and host `machinista serve`; `--container`, `--build`, `--prod`, `--status`; per-project
  `COMPOSE_PROJECT_NAME` names; legacy `web-app-rust` retirement and volume copy; `--watch` rebuilds
  the host preview when `crates/web`/`crates/shared` or CSS changes.
- `Containerfile`/`compose.yaml`/`.env.example`: persistent npm/Cargo registry/git/target cache
  mounts copied out to `/app/dist`; `ARG PREVIEW` after dependency layers; per-project compose names
  and `PB_PORT`.
- ADR 0017 and docs/architecture notes.

## Acceptance tests

- `./scripts/dev-stack.sh` starts host preview `:3001`, PocketBase `:8090` and library `:8081`;
  `--status` lists them; host preview restart is incremental; `--container`/`--build`/`--prod`
  paths remain available and separate.
- `Containerfile` keeps cache mounts for npm/Cargo registry/git/target without changing final image
  contents; preview/prod differ only by `ARG PREVIEW`.
- Two projects with distinct `COMPOSE_PROJECT_NAME` and ports do not collide; legacy volume copy
  keeps a backup.
- `shellcheck`/`shfmt`, `npm run check` and `npm run navigation` pass.

## Outcome

Implemented ADR 0017. `scripts/build-preview.sh` is the shared host debug build; `dev-stack.sh`
runs host-native preview by default with `--container`/`--build`/`--prod`/`--status`/`--watch`, PID
and log files under `target/`, per-project Podman pod/container/volume names, `PB_PORT` wiring and
legacy volume migration. `Containerfile` mounts persistent caches for `/root/.npm`,
`/usr/local/cargo/registry`, `/usr/local/cargo/git` and `/app/target`, copying artifacts to
`/app/dist`; `ARG PREVIEW` sits after the shared layers. `.env.example`, `compose.yaml`,
`README.md`, `docs/architecture.md`, `AGENTS.md`, `CONTEXT.md` and ADR 0017 record the behavior.
Verification on branch: `npm run check` 12/12, `npm run prototype` 35/35, `npm run navigation`
17/17, `npm run css:check`, `npm run lint`, shellcheck/shfmt, and host build via
`scripts/build-preview.sh`.
