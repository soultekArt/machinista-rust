# web-app-rust

An agent-driven template for building web apps: a design (jpeg, Canva, PSD) becomes an HTML
prototype in `SPEC/html/`, a human reviews it live, then it is implemented in Rust with Dioxus 0.7
fullstack (components copied from the rust-ui registry, Tailwind v4) and PocketBase for persistence.
The app ships as a container and installs
as a PWA (manifest, icons and a service worker that caches only static files).

This file is the entry point for a human: setup, configuration and checks. The project is
documented for agents first: `AGENTS.md` holds the rules, `CONTEXT.md` the project context and
changelog, `SPEC/WORKFLOW.md` the enforceable development workflow.

## Requirements

- Rust with `clippy` and `rustfmt` (`rustup component add clippy rustfmt`)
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

The subscribe form writes through `POST /subscribe` to the PocketBase `newsletter` collection
(migration `1750000300_newsletter.js`): anyone may create a record, nobody may list, view, update or
delete one over the API - read the list as a superuser in the dashboard. A duplicate address or a
record PocketBase itself rejects comes back as 422 with the address kept in the form; an outage is
502 with a retry message. The reason is logged, never shown.

## Editing content

The home page's copy, card artwork, video id and links can be changed without a deploy.

- Create the editor account once: on an empty `editors` collection, `/manage` offers the first-run
  setup card and the first visitor creates the single account (ADR 0008). That route needs the
  server-held `POCKETBASE_ADMIN_TOKEN` to check and claim the collection; once an account exists the
  card disappears and the write route answers 409. Extra accounts and password resets stay a
  PocketBase admin UI task (`http://127.0.0.1:8090/_/`); no credential lives in the repo.
- Sign in at `/manage` (no link on the public page). Text changes save in place; the card artwork
  accepts PNG, JPEG or WebP up to 5 MB and is served from `/content/media/...`.
- Every field falls back to the static value in the code when nothing is saved; `Reset` removes the
  saved value. Saves are live (the read cache is invalidated), and preview and prod can share a
  database, so an Inspect save is a real save.
- In the preview build, Inspect can edit the picked element's text fields too.

## Tests

```bash
npm run setup                              # once: installs Playwright's Chromium
npm run check                              # browser checks (needs the app on :3001)
npm run card-video                         # card -> video transition, focus and lazy embed
npm run content-editing                    # /manage sign-in, save, reset, upload (creates a temp editor)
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
- `crates/web` - Dioxus app (routes, pages, vendored rust-ui components, review shell);
  `crates/shared` - template vocabulary and the application-owned content/identity registry
- `SPEC/html/` - prototypes (the single visual source); `SPEC/assets/` - images, served at `/static`
- `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/`, `SPEC/tickets/`, `SPEC/archive/`;
  `SPEC/issues.md` lists the open template items
- `SPEC/mockups/` - a new project's reference mockups (never served); `designs/` holds the current
  app's reference design
- `pocketbase/` - review-phase migrations; `scripts/` - toolchain, skills and stack scripts
- `.agents/skills/` - the agent-neutral skill folder; load a skill with `cat .agents/skills/<name>/SKILL.md`
  (`.claude/skills` and `.gg/skills` link to it). `mattpocock/` holds Matt Pocock's engineering skills,
  vendored unmodified (MIT, see its `LICENSE`) and indexed in AGENTS.md, with their setup notes in
  `docs/agents/`; `design-taste-frontend/` is vendored from Leonxlnx/taste-skill (MIT).
  Start a session with `resume-run`, a new project with `init-app`

## Licence

MIT - see `LICENSE`.
