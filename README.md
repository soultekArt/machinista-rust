# Machinista Rust

The native Linux rewrite of **Machinista**: one Rust binary for the Maschine MK2/MK3 controller,
the audio engine, MIDI and the existing project format. The product is controller-first; the
Dioxus/PocketBase application in this repository is the **review harness** (prototypes, Inspect,
comments and `/manage`), not the shipped product. See ADR 0010.

This file is the entry point for a human: setup, configuration and checks. The project is
documented for agents first: `AGENTS.md` holds the rules, `CONTEXT.md` the project context and
changelog, `SPEC/WORKFLOW.md` the enforceable development workflow, `FEATURE.md` the full contract.

## Native app

```bash
cargo run -p machinista-app -- --version
cargo run -p machinista-app -- devices    # lists the MK2 or says no controller
cargo run -p machinista-app -- doctor     # config, logs, hidraw, audio, udev
cargo test --workspace
```

Milestone 0 is the MK2 hardware spike: probe, displays, controls, LEDs, MIDI notes and a replay
fixture. Audio, the song model, LV2 and the browser page arrive in later milestones. The binary is
GPL-3.0-or-later; the review harness keeps the template's MIT notice in
`THIRD_PARTY_NOTICES.md`.

### Probes

```bash
machinista probe mk2 --info                       # path, USB id, report ids/lengths, open status
machinista probe mk2 --displays                   # test card on both screens; exits, screens keep it
machinista probe mk2 --controls                   # one line per button edge / encoder step / pad change (Ctrl-C stops)
machinista probe mk2 --leds                       # walks every named light once
machinista probe mk2 --soak 30s                   # summary: events, frames, write errors, reconnects
machinista probe mk2 --replay fixtures/mk2/replay-session.json --controls
machinista probe mk2 --controls --capture fixtures/mk2/session-$(date +%Y%m%d).jsonl
machinista probe mk3 --info                       # no unit: "no MK3 found", exit 2
machinista probe mk3 --frames                     # 480x272 full frames over libusb (needs a unit)
machinista probe midi --list                      # ports; without --list it listens and sends a C4
```

`--replay` takes either the recorded session shape (`{"events": [...]}`, as in
`fixtures/mk2/replay-session.json`) or JSONL raw reports (`{"elapsed_ns":N,"hex":"..."}`), so a
capture made with `--capture` replays through the same decoders. The MK3 has no unit in this run:
its protocol is golden-tested and `probe mk3 --frames` is marked deferred in the hardware log.

### udev rule

The controller needs read/write access to its hidraw node. The shipped rules use `uaccess` and
nothing else:

```bash
sudo cp packaging/udev/71-machinista-mk2.rules packaging/udev/71-machinista-mk3.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger
```

`machinista doctor` checks whether a matching rule is installed and `devices` prints the exact
rule and reload commands when the node is present but not readable.

### Troubleshooting

| Symptom | Meaning | Fix |
| --- | --- | --- |
| `permission denied for /dev/hidrawN` (exit 2) | the node exists, the rule does not | install the udev rule above and replug |
| `no controller found` (exit 0 for `devices`/`doctor`) | no `17cc:1140` on hidraw | connect the MK2; a missing device is normal |
| `no MK3 found (17cc:1600 or 17cc:1820)` (exit 2) | no MK3/Maschine+ unit | expected in this run; MK3 hardware is deferred |
| `no MIDI ports found` | no external keyboard | connect one; not an error |
| `audio: warn neither PipeWire nor ALSA found` | no sound stack on the machine | install PipeWire or ALSA; audio is Milestone 1 |
| `stale hidraw` after a replug | the old node is gone | `probe mk2` retries every 1-2 s and reconnects |

The MK2 acceptance procedure and its current state are in `docs/hardware-test-log.md`; the thread
model and crate boundary are in `docs/architecture.md`. This run ships no package: no `install.sh`,
deb, rpm, AppImage or Flatpak (Milestone 1).

## Requirements

- Rust with `clippy` and `rustfmt` (`rustup component add clippy rustfmt`)
- `x86_64-linux-musl-gcc` for the local `dx build --web` server bundle (`pacman -S musl` on Arch,
  `apt install musl-tools` on Debian/Ubuntu); the container image already has it
- Dioxus CLI 0.7.10 (`cargo install dioxus-cli --version 0.7.10 --locked`); the browser checks
  find it under `$CARGO_HOME/bin` even when that directory is not on PATH
- Podman + `podman-compose` (see `SPEC/setup/rust-htmx-pocketbase-blueprint.md` section 2 for
  platform install notes)
- Node.js (the Playwright browser checks)
- GitHub CLI (`gh`), authenticated (`gh auth login`): `close-run` pushes the run branch and opens
  its pull request

On macOS: `brew install podman podman-compose`, `podman machine init && podman machine start`.
`./scripts/check-toolchain.sh` verifies all of them and prints what to install when something is
missing; `./scripts/check-toolchain.sh --setup` additionally installs Playwright + Chromium.

## Quick start

```bash
git clone <this repo> && cd web-app-rust
./scripts/check-toolchain.sh        # tools present? exit 0 means yes (--setup installs Playwright)
npm ci                              # node modules for the browser checks
./scripts/dev-stack.sh              # PocketBase on :8090 + preview app on :3001 (creates .env)
```

Review the app at `http://127.0.0.1:3001` (preview shell: **Prototype**, **Inspect**,
Desktop/Tablet/Mobile) and the PocketBase dashboard at `http://127.0.0.1:8090/_/`. The first
run creates `.env` from `.env.example` for you. Checks are in [Tests](#tests).
Rebuild the preview image after Rust changes, or when it is missing, with `./scripts/dev-stack.sh --build`;
`./scripts/dev-stack.sh --status` shows the state and `podman-compose --profile preview down`
stops the stack. Run it from the repo root: `/static` and the prototypes are cwd-relative.

App without containers (preview feature built locally):

```bash
npm run css                                                      # build the stylesheet
dx build --web                                                    # build the wasm client
APP_MODE=preview POCKETBASE_URL=http://127.0.0.1:8090 POCKETBASE_ADMIN_TOKEN=<token> \
  cargo run -p web --features preview
```

Set `DX=/path/to/dx` when the CLI is not under `$CARGO_HOME/bin`; `npm run check` uses the same
resolution.

Production image (the `prod` profile drops the review tooling):

```bash
podman-compose --profile prod build app    # build only
./scripts/dev-stack.sh --prod              # build + run on :3000 (PROD_PORT overrides)
./scripts/prod-smoke.sh                    # build, run, assert, stop: the release gate
```

What a host must provide (see [Deploying](#deploying)); `prod-smoke.sh` asserts the split:
`/`, `/static/*` and `/sw.js` answer 200, `/about` and every `/__preview/*` path answer 404, no
response and no stored string in the binary carries review chrome.

The six history folders (`SPEC/plans/ SPEC/tickets/ SPEC/archive/ SPEC/demo/plans/
SPEC/demo/tickets/ SPEC/demo/archive/`) are kept in git with `.gitkeep` files, so a fresh clone
has them and `./scripts/check-skills.sh` does not require recreating them by hand.

## Configuration

Settings come from `.env` (gitignored, created from `.env.example`; example values are comments
in that file):

| Variable | What it is |
| --- | --- |
| `APP_MODE` | `preview` (review tooling) or `prod`; a prod build refuses `preview` |
| `POCKETBASE_URL` | PocketBase base URL (`http://pocketbase:8090` in the container) |
| `POCKETBASE_ADMIN_TOKEN` | server-side bearer token for comments and content writes; `dev-stack.sh` refreshes it. Also required for first-run setup: while `editors` is empty, `/manage` needs it to check the collection and create the account, so without it the sign-in card is shown and `POST /manage/setup` answers 503 |
| `PB_ADMIN_EMAIL`, `PB_ADMIN_PASSWORD` | dev superuser; `dev-stack.sh` upserts it on every start, so a fresh volume works (set your own password in `.env`; the stack refuses to start without it) |

`SPEC_HTML_DIR` (default `SPEC/html`, `:`-separated list allowed) and `PORT` are read by the app
and set in `compose.yaml`.

The `newsletter` migration stays in the template for a later browser page; the dashboard has no
subscribe form in this run.

### Native configuration, logs and exit codes

The native binary reads `$XDG_CONFIG_HOME/machinista/config.toml` (`~/.config/machinista/config.toml`
when the variable is unset). A missing file is normal and means the defaults; `--config <PATH>`
reads another file. Every key and its default:

| Key | Default | Meaning |
| --- | --- | --- |
| `log.level` | `"info"` | `error`, `warn`, `info`, `debug` or `trace`; `--log-level` overrides it |
| `controller.retry_ms` | `1500` | Hotplug retry interval, 250-10000 ms |
| `controller.mk2.brightness` | `80` | MK2 display backlight, 0-100 |
| `controller.mk2.contrast` | `60` | MK2 display contrast, 0-100 |
| `midi.input` | unset | Preferred MIDI input port name; the first port when unset |
| `midi.output` | unset | Preferred MIDI output port name; the first port when unset |

```toml
[log]
level = "info"

[controller]
retry_ms = 1500

[controller.mk2]
brightness = 80
contrast = 60

[midi]
input = "Keystation 49"
output = "Keystation 49"
```

Directories follow the XDG base spec: config in `$XDG_CONFIG_HOME/machinista/`, state in
`$XDG_STATE_HOME/machinista/`, cache in `$XDG_CACHE_HOME/machinista/`; unset variables fall back to
`~/.config`, `~/.local/state` and `~/.cache`. Logs go to
`$XDG_STATE_HOME/machinista/logs/machinista.log` on both stderr and the file; a log that reaches
1 MiB is rotated once to `machinista.log.1` at the next start. The log never carries secrets.

Exit codes, the same for every command:

| Code | Meaning |
| --- | --- |
| 0 | success (including "no controller found") |
| 1 | user, configuration or a command argument |
| 2 | the controller or MIDI device could not be opened |
| 3 | the audio engine failed |
| 4 | internal error |

`machinista devices` and `machinista doctor` exit 0 without a device and say what is not checked
yet; `probe mk2|mk3|midi|audio` exits 1 with the ticket that implements it.

## Editing content

The dashboard's eyebrow, title, lead and the three section headings can be changed without a
deploy.

- Create the editor account once: on an empty `editors` collection, `/manage` offers the first-run
  setup card and the first visitor creates the single account (ADR 0008). That route needs the
  server-held `POCKETBASE_ADMIN_TOKEN` to check and claim the collection; once an account exists the
  card disappears and the write route answers 409. Extra accounts and password resets stay a
  PocketBase admin UI task (`http://127.0.0.1:8090/_/`); no credential lives in the repo.
- Sign in at `/manage`. The six text fields save in place; there are no image or video fields in
  this run.
- Every field falls back to the static value in the code when nothing is saved; `Reset` removes the
  saved value. Saves are live (the read cache is invalidated), and preview and prod can share a
  database, so an Inspect save is a real save.
- In the preview build, Inspect can edit the picked element's text fields too.

## Tests

```bash
npm run setup                              # once: installs Playwright's Chromium
npm run check                              # browser checks (needs the app on :3001)
cargo run -p machinista-app -- --version
cargo test -p machinista-app -p machinista-testkit
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p web --no-default-features --features server   # production feature set
cargo test -p web --all-features                            # preview/review shell
npm run css:check                          # built CSS matches the token source
npm run lint                              # JS syntax + shellcheck/shfmt (needs both on PATH)
./scripts/check-skills.sh                 # skills, mirrors, AGENTS.md index, SPEC numbering
./scripts/commit-gate.sh                  # all of the above plus cargo audit, except npm run check
./scripts/prod-smoke.sh                   # build the prod image, assert the review split, stop it
cargo audit                               # RustSec advisories for Cargo.lock (cargo install cargo-audit)
./scripts/commit-gate.sh --full           # also npm run check (needs the stack on :3001)
```

Run `./scripts/commit-gate.sh` before committing; `close-run` adds the prototype drift review
that no script can do, then pushes the run branch and opens its pull request.

`npm run check` reuses whatever answers on :3001; rebuild the container first if Rust or the
inspect script changed. `npm run shots` runs only the screenshots and measured tokens, `npm run
prototype` only the Prototype-button leg (see `e2e/README.md` for their environment variables).
A failing check blocks `validated` on a comment and `done` on a ticket (`SPEC/WORKFLOW.md`).

## Deploying

The prod image is the contract; everything in it is already built, so a host sets the environment
and mounts the assets.

- **Working directory is the deploy root.** The binary resolves `SPEC/assets` (and, in a review
  build, `SPEC/html`) relative to its cwd, so run it from `/app` (the image's workdir) or from a
  directory that holds the same folders. A wrong cwd returns 404 for `/static/*`, not an error.
- **Environment:** `PORT` (default 3000), `POCKETBASE_URL` (the app's PocketBase), `APP_MODE=prod`
  (a review build set to `prod` starts in review mode; a prod build refuses `preview` and exits 2).
  `POCKETBASE_ADMIN_TOKEN` is the one setting that is not review-only: the first-run setup route
  needs it to claim an empty `editors` collection (ADR 0008), so set it until setup is done and
  unset it after; `compose.yaml` passes `${POCKETBASE_ADMIN_TOKEN:-}`, so a host that never sets it
  keeps the sign-in card. `SPEC_HTML_DIR` is ignored by the prod image.
- **Assets:** the image bakes `SPEC/assets` in; mounting a host copy at `/app/SPEC/assets:ro` lets
  you change images without rebuilding. `compose.yaml` does exactly that.
- **PocketBase:** the app needs a reachable `POCKETBASE_URL` for the newsletter write, content reads
  and the editor session; pages render their static fallbacks without it. `dev-stack.sh` upserts the
  dev superuser from `PB_ADMIN_EMAIL` / `PB_ADMIN_PASSWORD` on every start (a fresh volume has none);
  for a host, create it out of band and never bake a superuser password into the image. The admin
  token is still needed for the first-run setup only (ADR 0008).
- **Reverse proxy:** terminate TLS in front of the container; the app speaks plain HTTP on `PORT`
  and sets no `Host` allowlist. The service worker only caches `/static/*`, so proxy caching of
  documents is safe but not required.

`./scripts/prod-smoke.sh` is the check to run before promoting an image; `--keep` leaves the
service up for a manual look and `--expect-fail` is its self-test.

## Where things live

- `SPEC/setup/rust-htmx-pocketbase-blueprint.md` - stack, compose and initial code sketch of the setup phase (historical;
  only section 2, platform install notes, is still consulted)
- `SPEC/setup/INIT.md` - the original request that started the template (historical, unedited);
  together with the blueprint these are the setup phase's artefacts stored in `SPEC/setup/`
- `SPEC/setup/FEATURE-2026-11-16.md` and `SPEC/setup/HANDOVER.md` - the historical feature request
  and validation handover, kept unedited; the current state is this README, `CONTEXT.md` and
  `SPEC/issues.md`
- `crates/machinista-core` - configuration, errors and the native vocabulary; `-controller` - the
  controller trait, models and frames; `-testkit` - fixtures and the boundary test; `-app` - the
  `machinista` binary. `-audio`, `-seq`, `-midi`, `-web` and `-lv2` arrive with their milestones.
- `crates/web` - Dioxus review harness (routes, dashboard, vendored rust-ui components, preview
  shell); `crates/shared` - template vocabulary and the application-owned content/identity registry
- `SPEC/html/` - prototypes (the single visual source); `SPEC/assets/` - images, served at `/static`
- `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`;
  `SPEC/issues.md` lists the open template items
- `SPEC/mockups/` - a new project's reference mockups (never served)
- `pocketbase/` - review-phase migrations; `scripts/` - toolchain, skills and stack scripts
- `.agents/skills/` - the agent-neutral skill folder; load a skill with `cat .agents/skills/<name>/SKILL.md`
  (`.claude/skills` and `.gg/skills` link to it). `mattpocock/` holds Matt Pocock's engineering skills,
  vendored unmodified (MIT, see its `LICENSE`) and indexed in AGENTS.md, with their setup notes in
  `docs/agents/`; `design-taste-frontend/` is vendored from Leonxlnx/taste-skill (MIT).
  Start a session with `resume-run`, a new project with `init-app`

## Licence

GPL-3.0-or-later - see `LICENSE`; the template and vendored skills keep their MIT notices in
`THIRD_PARTY_NOTICES.md`.
