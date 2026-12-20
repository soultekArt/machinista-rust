# 0165 - `fixtures/library`, host native `machinista serve` and preview-stack wiring

Status: done
Phase: implement
Blocked by: none
Blocks: 0166
Plan: `SPEC/plans/0162-app-navigation-and-library-pages.md`
Prototype: none
Comments: none

## Scope

Make the real read-only native library server available to the preview stack for manual testing.

- Add a small committed `fixtures/library/` tree (`samples/` with a WAV and MP3, `projects/current.json`,
  Sound and Group presets with valid `Preset.json`) so the library page starts populated.
- `scripts/dev-stack.sh`: build/start/restart `target/debug/machinista serve --bind 127.0.0.1
  --port ${LIBRARY_PORT:-8081} --root ${LIBRARY_ROOT:-fixtures/library}` as a persistent host
  process; keep PID/log under `target/`; stop the previous process cleanly; report its URL or
  conflict clearly in `--status`. Keep `LIBRARY_PORT`/`LIBRARY_ROOT` overridable.
- `compose.yaml`: run the preview app in host networking with `PORT=${PREVIEW_PORT:-3001}`,
  `POCKETBASE_URL=http://127.0.0.1:8090` and `MACHINISTA_SERVE_URL=${MACHINISTA_SERVE_URL:-http://127.0.0.1:8081}`
  so the container can reach both host loopback servers; keep the prod service unchanged.
- `.env.example` / `README.md` quick-start notes for the library port/root and the preview
  host-networking requirement on Linux; no secrets are added.
- Verify the native page/API answer on the loopback port with the fixture root and that
  `./scripts/check-library.sh` still passes.

## Acceptance tests

- `fixtures/library` contains the expected samples/project/presets and validates through the
  native server (`GET /` 200, `/api/list`, `/api/projects`, `/api/presets` list the fixtures).
- `./scripts/dev-stack.sh` starts/restarts the host library server idempotently with the fixture
  root, logs to `target/`, and `--status` reports it; busy-port/stale-PID behavior is clear and
  non-destructive.
- Preview app container is reachable on `http://127.0.0.1:3001/__health` and can reach the
  host library server and PocketBase; prod compose/build remains bridge-networked.
- `shellcheck`/`shfmt` clean for `dev-stack.sh`; `./scripts/check-library.sh` exits 0.
- README and `.env.example` document `LIBRARY_PORT`, `LIBRARY_ROOT`, `MACHINISTA_SERVE_URL` and the
  localhost paths.

## Outcome

Added the committed `fixtures/library/` tree: `samples/Drums/Kick-808-A.wav` and
`Loop-Groove-120.mp3`, `projects/current.json` (PLAY FIXTURE) and Sound/Group presets
(`Warm Pad`, `808 Kit`) with valid `Preset.json` documents. The native server serves them:
`/api/list`, `/api/projects` and `/api/presets` list the fixtures and Range audio returns 206 with
the requested bytes.

`scripts/dev-stack.sh` now builds `machinista-app`, restarts a host `machinista serve --bind
127.0.0.1 --port ${LIBRARY_PORT:-8081} --root ${LIBRARY_ROOT:-fixtures/library}` with
`target/machinista-serve.pid` and `.log`, reports it in `--status`, and prints the stop command;
a missing-key-safe `env_value` avoids `set -e` exiting on absent optional `.env` keys.
`compose.yaml`'s `app-preview` uses `network_mode: host` with `PORT=${PREVIEW_PORT:-3001}`,
`POCKETBASE_URL=http://127.0.0.1:8090` and `MACHINISTA_SERVE_URL`; the prod service is unchanged.
`.env.example`, README and `e2e/README.md` document the new variables and host-networking note.

Evidence: `./scripts/dev-stack.sh --build` exit 0 (image `e718950768a1`), `--status` shows
PocketBase/Preview up plus `machinista serve (host) Up 127.0.0.1:8081 -> fixtures/library`; four
pages answer 200 on `:3001`, direct `:8081` answers 200; `./scripts/check-library.sh` 14/14;
`shellcheck`/`shfmt` clean.
