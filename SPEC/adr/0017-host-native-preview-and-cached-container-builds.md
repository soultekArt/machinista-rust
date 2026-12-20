# 0017 - Host-native dev preview, per-project Podman names and cached container builds

Status: accepted (2026-12-20)

## Context

The preview loop built the Dioxus review app in the `Containerfile` builder. `COPY . .` came before
`dx build --web --release` and `cargo build --release`, with no Cargo or npm cache mount, so every
Rust edit invalidated the layer and recompiled all dependencies in release mode from scratch. Each
builder stage left a ~7 GB image behind, and `/home` dropped below 8 GB free. The host already
builds the native `machinista serve` binary and the browser checks can build and spawn
`target/debug/web`, so the slow path was only the container packaging of the preview app.

The workspace boundaries are already clean (`machinista-*` never depends on `web`/`shared`), so
host Cargo incremental compilation only rebuilds changed crates. At the same time, `.env` pinned
`COMPOSE_PROJECT_NAME=web-app-rust`, so several checkouts shared one Podman pod, container names,
images and PocketBase volume and collided on ports.

## Decision

- **Host-native dev preview is the default.** `./scripts/dev-stack.sh` builds and restarts the
  preview app as a host process, alongside the native library server and the PocketBase container.
  The build is debug/dev (`npm run css`, `dx build --web`, `cargo build -p web --features preview`)
  and lives in `scripts/build-preview.sh`, shared with `e2e/lib.mjs`'s `buildPreview`.
- **Containers stay for parity and prod.** `./scripts/dev-stack.sh --container` runs an existing
  container preview image; `--build` builds that image and runs it; `--prod` and `prod-smoke.sh`
  still build release images. Switching runtimes stops the other preview listener first.
- **Host preview lifecycle matches the library server.** Its PID and log live under `target/`,
  its port is pre-checked, `/__health` is awaited, `--status` lists it, and restart/teardown stop
  it.
- **Container builds keep persistent caches.** The `Containerfile` mounts Cargo's registry/git and
  `target` plus the npm cache during the release builds and copies the binary and public bundle out
  to `/app/dist`; the final image contents are unchanged. Release builds remain the prod/CI
  contract.
- **Per-project Podman identity.** `COMPOSE_PROJECT_NAME` in `.env` (default `machinista-rust`,
  fallback the normalized checkout directory name) derives the pod (`pod_<project>`), containers,
  images and PocketBase volume. Scripts derive those names instead of hard-coding `web-app-rust`.
  Ports remain explicit per-project settings (`PREVIEW_PORT`, `LIBRARY_PORT`, `PB_PORT`, `PROD_PORT`);
  `compose.yaml` wires `PB_PORT` to the published PocketBase port.
- **Existing dev data is migrated once.** When the new project volume is absent and
  `web-app-rust_pb_data` exists, `dev-stack.sh` copies it into `<project>_pb_data` (keeping the old
  volume as a backup) and retires the legacy `web-app-rust` containers/pod so ports are freed.

## Consequences

- Edits to preview pages or crates rebuild incrementally on the host rather than recompiling the
  whole release dependency graph in a container. The dev preview runs unoptimized debug code;
  release optimisation parity is covered by the prod image and prod smoke.
- The host needs the Cargo/`dx`/musl-gcc/Node toolchain that `check-toolchain.sh` already requires.
  Container previews still work where the host toolchain is inconvenient.
- Local container image builds reuse dependency compilation and downloads; CI can still build cold.
  Dangling builder images should be pruned periodically.
- Projects with distinct `COMPOSE_PROJECT_NAME` and ports no longer share pods, volumes or images.
