# Context

**Purpose.** This project is **Machinista Rust**, the native Linux rewrite of
[Machinista](https://github.com/photogeen/machinista): one Rust binary for the Maschine MK2/MK3
controller, the audio engine, MIDI and the existing project format. It is a derivative of the
GPLv3-or-later original and stays GPLv3-or-later (ADR 0011). The repository keeps the template's
Dioxus/PocketBase review harness as development tooling; the product is the `machinista` binary
(ADR 0010). The full contract is `FEATURE.md` at the repository root.

**One visual source.** `SPEC/html/<view>.html` is the prototype. `home.html` is the review
dashboard, translated into the Dioxus harness; `probe.html` is the controller probe, a pixel-exact
spec whose ids map to native modules rather than RSX. There is no second HTML copy: the preview
serves `SPEC/html` raw and the app serves `/static` from `SPEC/assets`.

**Mockups** live in `SPEC/mockups/` (reference only, never served).

**Template vs application.** The template's review machinery is `SPEC/` (`DESIGN.md`,
`WORKFLOW.md`, `NUMBERING.md`, `issues.md`, `html/`, `assets/`, `plans/ tickets/ archive/`,
`templates/`), `crates/web` and `crates/shared`. The native application owns the new
`crates/machinista-*` crates, `FEATURE.md`, the probe prototypes and the hardware documentation.
`README.md` is the human entry point. The previous Soultek run's history stays in git and
`SPEC/archive/`; `SPEC/setup/FEATURE-template-review.md` keeps the template-review brief that
`FEATURE.md` replaced on 2026-12-06.

**Repositories.** The application is **https://github.com/soultekArt/machinista-rust** (`origin`),
public and independent (not a GitHub fork of the template). The template is
**https://github.com/BobProf-Coften/web-app-rust** (remote `template`). Application changes -
`crates/machinista-*`, `FEATURE.md`, prototypes and assets, `SPEC/plans|tickets|archive`, design,
packaging and app docs - go to this repository's `run/NNNN-<slug>` branch and PR. The application
repository also owns its review harness and preview surfaces (`crates/web`, `crates/shared`, the
app-specific scripts and their browser checks; ADR 0014 amends ADR 0010 / plan 0138). Generic
template improvements - reusable skills, `AGENTS.md`/workflow machinery and harness fixes with no
application behavior - still go to a branch and PR in the template repository. The crate dependency
boundary stays: native crates never import `web`/`shared` and the harness never imports
`machinista-*`. Milestone 0 was merged as app PR #1 (`c1ae0fa`).

**Stack.** Native product: Rust 2024, `clap`, `serde`/`serde_json`/`toml`, hidraw through `std::fs` + `libc`,
libusb through a small FFI binding for the MK3 display, `midir`, `cpal`/`alsa`, `hound`, `rubato`
and `rtrb` from Milestone 1,
`tiny-skia`/`fontdue` for MK3/MK2 drawing, `crossbeam-channel` and `rtrb` for the real-time
boundary, `thiserror`/`anyhow`, `tracing`. Review harness: Dioxus 0.7
fullstack, Tailwind v4, PocketBase, Podman/Docker Compose. The two layers never import each other.

**Content editing.** A *content field* is one editable value on a page: a stable key, a kind (text,
multiline, url, email, image), the element it edits and a *static fallback* in code. The review
harness keeps this machinery for its dashboard and later browser page; this run registers no
Machinista content fields. An *editor* is the PocketBase account that signs in at `/manage`.

**Where things live.**
- `crates/machinista-core` - config (XDG/TOML), errors, exit codes, logging, the typed lossless
  `schema_version: 1` song model, XDG library root/assets and preset/preset-link documents.
- `crates/machinista-controller` - `Controller` trait, MK2 and MK3 drivers, transports (HID,
  replay/sim), display encoders, LED state, protocol constants with cited golden tests, and the
  ported MK2 Fokus V2 renderer (`src/mk2/screens.rs`, `fonts.rs`).
- `crates/machinista-testkit` - fixtures, replay helpers, golden-frame and report comparison.
- `crates/machinista-app` - the `machinista` binary: CLI (`run`, `play`, `devices`, `doctor`,
  `import-project`, `save-project`, `import-sample`, `presets`, `serve`, `probe`), wiring,
  hotplug supervision, lifecycle, and the live controller core
  (`src/controller/{state,session,leds,persist}.rs`: state/screens, latest-wins display/LED
  service, plan and sampler swap rings, recording/edit history, scene/song/clip edits, atomic save
  and bounded autosave/recovery).
- `fixtures/controller/` + `fixtures/generate_controller.py` - 35 MK2 screen-state golden frames
  from the read-only original renderer; controller autosave checkpoints live in
  `<project dir>/.autosave/<CURRENT|PROJECT-NNNN>.json` (`projects/.autosave/CURRENT.json` by
  default). Run the fixture generator with the oracle checkout's `.venv` Python; the Rust golden
  test and replay/controller suite run in `cargo test --workspace` and the commit gate.
- `crates/machinista-audio` - cpal output host, offline renderer, WAV/symphonia import, 16-pad
  sampler preload/zones and the real-time 96-PPQ sequencer clock with plan/MIDI rings.
- `crates/machinista-seq` - 96-PPQ timing/groove, scene/song/clip sequence-plan compiler and
  24↔96 MIDI clock conversion; depends on `machinista-core` only.
- `crates/machinista-web` - embedded read-only library page/assets and loopback HTTP server used
  by `machinista serve`; depends on `machinista-core` only.
- `crates/web` - the Dioxus review harness: review dashboard, `/manage`, the preview shell,
  Inspect, comments, `/static` and the browser checks. Template-owned modules stay template-owned.
- `crates/shared` - the review vocabulary and the application-owned registry/identity for the
  dashboard (pages, fields, static defaults, PWA copy).
- `SPEC/html/` + `SPEC/assets/` - prototypes and served assets; `SPEC/plans`, `tickets`, `archive`
  - the versioned history; `SPEC/adr/` - decision records.
- `pocketbase/` - review comments, editor and page-content migrations.
- `scripts/dev-stack.sh` - starts/refreshes the review stack; `scripts/check-toolchain.sh` gates
  the tools; `e2e/` - Playwright checks.
- `docs/hardware-test-log.md` - the MK2 acceptance log (created in this run).

**The loop (never skipped).**
1. Analyse the request in `SPEC/` (plan in `SPEC/plans`, tickets in `SPEC/tickets`).
2. Prototype the HTML in `SPEC/html/` (phase 1 tickets).
3. Human review in preview mode (comment on elements).
4. Implement: the Dioxus dashboard keeps `data-proto` ids; the probe ports its ids to native
   modules (DESIGN.md section 3).
5. Compare in preview mode where a Dioxus twin exists; the probe is reviewed against `probe.html`
   and pinned by golden protocol tests.

**Conventions.**
- Every Dioxus-rendered component carries `data-proto="<view>.<component>"`; the same id exists on
  the prototype element.
- Prototype element ids (`id="..."`) are the join key between comments, prototype HTML and the
  native/Dioxus source.
- Preview mode is a cargo feature (`preview`); prod builds do not ship review code.
- Protocol constants cite the original file and line; golden fixtures are the contract.
- `run` and the other native commands open no network listener and have no desktop GUI; the opt-in
  `machinista serve` command is the loopback-only read-only library server (ADR 0012).

Visual identity (`SPEC/DESIGN.md` sections 2 and 7): the controller is the visual system. MK2 is
1-bit mono (256x64, no anti-aliasing); MK3 uses the `current` RGB565 palette (`#11161e` canvas,
`#ff8000` accent, role colours for position/envelope/filter/level/error). The review dashboard and
the later browser page use the original web UI's dark studio theme (`#171513` canvas, `#ff9b45`
accent, system-ui). No off-palette colours on the controller.

Numbering: next plan/ticket id = highest 4-digit id + 1 across `SPEC/*` and `SPEC/demo/*`
(`SPEC/NUMBERING.md`).

See `SPEC/DESIGN.md` for design rules and `SPEC/WORKFLOW.md` for the enforceable workflow.

**Decisions.** Hard-to-reverse choices are recorded as short records in `SPEC/adr/` (index in
`SPEC/adr/README.md`); plans in `SPEC/plans/` hold the reasoning for one change only.

## Changelog

- **2026-12-21** - Automated run workflow through the validation runbook: after plan approval
  `init-app` (which now also creates `run/NNNN-<slug>`) and `add-feature` chain automatically through
  all `Phase: prototype` tickets, all `Phase: implement` tickets, the full automated review
  (mechanical gates, `design-taste-frontend` checker, agent visual inspection of screenshots and
  app-vs-prototype, `mattpocock/code-review` Standards + Spec) and the runbook at
  `SPEC/runbooks/NNNN-<slug>.md`; no mid-run developer handover or prototype approval stop.
  Tickets stay `review` until the developer validates the runbook; sign-off is recorded and triggers
  `close-run` in the same session. `resume-run` reports state then resumes the pending loop to the
  handoff or a blocker. `apply-comments` turns feedback comments into tickets and continues the
  affected loop until the runbook is updated. `close-run` requires a signed runbook, marks tickets
  `done`, archives the closing `FEATURE.md` to `SPEC/archive/features/FEATURE-NNNN-<slug>.md`, and
  writes a new root `FEATURE.md` with the next run's brief and a concrete next-session prompt.
  `SPEC/WORKFLOW.md`, `AGENTS.md`, the lifecycle skills, `docs/agents/issue-tracker.md`, `README.md`
  and `SPEC/templates/app-reset.md` updated; `SPEC/runbooks/` and `SPEC/archive/features/` added.
  Mirrored to the template branch `run/0113-harness-granular-review`.

- **2026-12-20** - Run 0182 closed (plan `0182-review-harness-hardening`, tickets 0183-0187
  archived): host-native incremental preview + cached Podman builds remain the default (ADR 0017);
  `/__health` now reports the `WEB_BUILD_ID` fingerprint and pid, the browser checks reject or
  restart stale/prod/foreign preview servers, `e2e/checks.json` is committed and required,
  `npm run contract` validates prototype ids/data-proto against DESIGN.md, Dioxus RSX and
  `SPEC/ids.json`, Inspect marks orphaned comments, and the gate/CI run prod-feature clippy and the
  UI contract. `./scripts/commit-gate.sh --full` exit 0 (fmt, clippy both feature sets, workspace
  tests, web 43/43 prod + 65/65 preview, toolchain/skills, UI contract, shellcheck/shfmt, lint,
  install check, `npm run check` 12/12 + 35/35, navigation 17/17); `npm run css:check` exit 0.

- **2026-12-20** - Review-check hardening: `/__health` reports the `WEB_BUILD_ID` fingerprint from
  the new `crates/web/build.rs` (plus pid), `scripts/build-preview.sh` writes
  `target/preview-build.id`, and the e2e server helper stops/replaces a stale owned host preview or
  rejects prod/unknown servers instead of reusing them; `navigation.mjs` now builds the preview too.
  `scripts/check-ui-contract.mjs` (`npm run contract`) checks `SPEC/html` ids/data-proto markers
  against `SPEC/DESIGN.md` section 3, the Dioxus RSX and the committed `SPEC/ids.json` baseline;
  `e2e/checks.json` is un-ignored and required with no weak fallback; Inspect marks comments whose
  element id no longer exists as orphaned; home has an SSR marker-sequence test; the commit gate and
  CI run prod-feature clippy and the UI contract. Container cache-mount and host preview
  optimizations (ADR 0017) are unchanged.

- **2026-12-20** - Build-chain preview fast path (ADR 0017): `scripts/build-preview.sh` builds the
  host preview in debug/dev (stylesheet, `dx build --web`, `cargo build -p web --features preview`),
  shared with `e2e/lib.mjs`'s `buildPreview`. `dev-stack.sh` now runs the preview app host-natively
  by default with PID/log under `target/` and incremental rebuilds; `--container` runs the existing
  preview image and `--build` builds and runs it, switching runtimes stops the previous preview;
  `--prod` is unchanged. `Containerfile` uses persistent Podman cache mounts for npm and Cargo
  registry/git/target, copying artifacts out to `/app/dist` so the release images stay unchanged;
  `ARG PREVIEW` is declared after the shared dependency layers so preview and prod builds reuse them.
  `COMPOSE_PROJECT_NAME=machinista-rust` in `.env`/`.env.example` derives the pod
  `pod_machinista-rust`, containers, images and `<name>_pb_data` volume; scripts derive all names,
  `PB_PORT` is wired through compose, and the legacy `web-app-rust` containers were retired and its
  volume copied once to `machinista-rust_pb_data` (old volume kept as backup). Dangling Podman
  images were pruned. Verified: host `dev-stack.sh` restart ~13s, `npm run check` 12/12 + 35/35,
  `npm run navigation` 17/17, `npm run contract` (5 prototypes, 120 ids, 72 data-proto markers),
  `npm run lint`, `npm run css:check`, commit gate (fmt, both clippy feature sets, workspace tests,
  web 42/42 + preview 65/65, UI contract), prod smoke exit 0 (5m incremental build with warm
  container caches), container preview rebuild 4m49s with matching `/__health` build id, and
  switching container -> host preview stops the container cleanly.

- **2026-12-20** - Run 0169 (Phase 2.5 MK2 controller core) closed. All tickets 0170-0181 are
  archived done and plan 0169 is done: controller-core session/state/LED/persistence modules,
  the ported Fokus V2 renderer with 35 deterministic golden states, real-time recording,
  scene/song/clip editing, atomic save/autosave recovery, docs and gate updates (commit gate
  `--full` exit 0 including workspace tests, web 42/42 + preview 64/64, browser `npm run check`
  12/12 + 35/35 and navigation 17/17; prod smoke exit 0; cargo audit skipped because not
  installed). Owner MK2 hardware pass on 2026-12-20 was **partial by owner direction**: live
  displays/LEDs, 16 pads, groups A-H, PLAY toggle start/stop, RESTART, tempo,
  metronome/record settings and SHIFT+MUTE panic passed; live autosave recovery restored tempo
  130.98. Remaining interactive checks (scene switch/count-in, BROWSE/sample assign, presets,
  STEP/EVENT/grid, real-time recording, scene/song/clip, explicit save/read-only error, and M2
  external MIDI keyboard, MIDI clock in/out, hotplug) were **not run** and are explicitly logged
  in `docs/hardware-test-log.md`; they are frozen for the planned post-run pivot and no unrun test
  is claimed passed. MK3 hardware remains unclaimed. The live HDA analog stream dropped twice while
  idle (`errors=1, lost=true`, exit 3) and was restarted between batches.

- **2026-12-20** - Phase 2.5 MK2 controller core implemented (plan 0169, tickets 0170-0181; ticket
  0181 in review pending the owner's interactive MK2 pass). `fixtures/generate_controller.py`
  produces 35 golden screen states from the read-only original Fokus V2 renderer; the Rust
  `mk2::screens` renderer and `mk2::fonts` port match them byte-for-byte. `crates/machinista-app/src/controller/`
  adds the live session/state/LED/persistence modules: status and transport, group/pad/scene
  selection, tempo/count-in/metronome, BROWSE sample assignment, Sound/Group preset apply,
  STEP/EVENT/PATTERN GRID editing with bounded undo/redo, real-time pattern recording with
  count-in/overdub/replace, SCENE/SONG/CLIP ARRANGER editing, atomic PROJECT save and bounded
  `.autosave` checkpoint recovery. Startup `load_session`/`load_run_session` recovers matching
  checkpoints, reports missing samples and creates a clear new project when none is saved. Evidence
  (software/local, no MK2 attached): `cargo fmt --check`, `cargo clippy --workspace --all-targets
  --all-features -- -D warnings`, `cargo test --workspace` (incl. `screens_golden` 3/3,
  `controller_session` 37/37, `realtime` 6/6), web prod 42/42 + preview 64/64, `npm run css:check`,
  `npm run lint`, `./scripts/package.sh --check` (builders absent locally),
  `./scripts/check-project-oracle.sh` (full + rich valid), preview-stack rebuild and
  `npm run check` (12/12 shots + 35/35 prototype), `./scripts/commit-gate.sh --full` (incl.
  install check and `npm run navigation` 17/17; `cargo audit` skipped: not installed) and
  `./scripts/prod-smoke.sh` all pass (exit 0). The first prod-smoke build hit a full host disk
  while committing its container layer; pruning unused podman images freed space and the clean
  rerun passed all route/chrome/binary assertions. The controller prototype page rendered in
  preview with 20 screen cards / 40 images, no broken assets, console errors or overflow; fixture
  regeneration is deterministic (identical hashes). The six deferred M2 MK2 rows and the nine
  Phase 2.5 interactive MK2 rows remain deferred in `docs/hardware-test-log.md` until the owner
  signs; MK3 hardware remains unclaimed.

- **2026-12-20** - Implementation review and revised roadmap (plan 0169, ADRs 0013-0016): owner
  review of Milestones 0-2 and 0162 confirmed M0/M1 signed, M2 code delivered with the six
  interactive MK2 rows deferred (plan 0148 status corrected by the 0121 addendum), and PR #4
  repaired (flaky realtime allocation test serialized, deb/rpm packaging assets and
  `cargo generate-rpm -p` fixed) with CI green and merged; the local `prod-smoke.sh` run also
  caught its stale `/static/soultek/soultek-logo.webp` check, now replaced with the PWA icon
  `/static/icons/icon-192.png` and verified against the prod image. Decisions: port the original MK2 core
  controller workflows/screens as Phase 2.5 before Milestone 3 (ADR 0013); the app repo owns its
  review harness/preview surfaces (ADR 0014, amends ADR 0010); the Milestone 4 browser editor ports
  the original `web/` assets (ADR 0015); audio DSP is golden-validated against the original C++
  engine first (ADR 0016); full original parity minus non-goals stays committed, MK2-only hardware
  gate for now. New plan 0169 with tickets 0170-0181.

- **2026-12-20** - Shared app navigation and functional Library/Probe pages (plan 0162, tickets
  0163-0168 archived): one shared top menu (`#app-nav`, `layout.nav`) reaches Dashboard `/`, Manage
  `/manage`, Library `/library` and Probe `/probe` in preview; the active page carries
  `aria-current="page"` and home section anchors stay in page/footer. The preview app serves
  `/library` by proxying the native read-only `machinista serve` page and GET/HEAD `/api/*`
  same-origin (`MACHINISTA_SERVE_URL`, query/Range/206/416 headers, writes refused, 503 page inside
  the shared bar when upstream is down) and `/probe` from `SPEC/html/probe.html` with the shared bar
  replacing its header; prod keeps `/` + `/manage` only. `fixtures/library/` (sample WAV/MP3,
  `projects/current.json`, Warm Pad and 808 Kit presets) gives the preview a populated library;
  `dev-stack.sh` builds/runs the host-loopback native server on `LIBRARY_PORT` (default 8081) with a
  PID/log under `target/`, and the preview container uses host networking to reach it and PocketBase
  via `127.0.0.1`. Evidence: `commit-gate.sh --full` exit 0 (fmt, clippy `-D warnings`, prod web
  42/42, preview web 64/64, toolchain/skills, shellcheck/shfmt, lint, install check, `npm run check`
  12/12 + 35/35, `npm run navigation` 17/17); `cargo test --workspace` exit 0; `check-library.sh`
  14/14; `css:check` exit 0; `check-project-oracle.sh` full+rich valid; `package.sh --check` exit 0
  (builders absent locally); `prod-smoke.sh` not run. Preview and prod images rebuilt from source
  and both verified on the LAN address (`:3001` and `:3000`); remote access also needs UFW 3001/3000
  allowed on the host.

- **2026-12-20** - Milestone 2 delivered and the run closed (plan 0148, tickets 0149-0161 archived):
  the typed lossless song model and presets, XDG library root, `import-sample` (WAV copy and
  `symphonia` decoding), 16-pad sampler core, `machinista-seq` 96-PPQ timing/groove/plan compiler,
  real-time sequencer clock/transport, headless `play`, controller/MIDI playback and clock sync,
  loopback read-only `machinista serve` library and translated page, deb/rpm/AppImage recipes and
  CI packaging job, docs, hardware log, oracle read-back and fixture generators. The preview image
  rebuild targets `--package web` and the MK2 `ioctl` request is musl-portable; the rebuilt image is
  deployed on :3001 with CSS verified in a fresh browser. Evidence: `commit-gate.sh --full` exit 0
  (fmt, clippy `-D warnings`, prod web 42/42, preview web 59/59, toolchain/skills, shellcheck/shfmt,
  lint, install check, `npm run check` 12/12 + 35/35); `cargo test --workspace` exit 0;
  `check-library.sh` exit 0 (14/14); `css:check` exit 0; `check-project-oracle.sh` exit 0 (full +
  rich valid); `package.sh --check` exit 0 (builders absent locally). Localhost read-only library
  passed in software; interactive MK2 rows (16-pad sampler, transport, panic, external MIDI
  keyboard, MIDI clock in/out, hotplug during playback) and MK3 hardware remain deferred pending
  owner sign-off.

- **2026-12-19** - Milestone 1 CI follow-up: the missing-config `doctor` test tolerates ALSA library stderr noise on headless runners (it checks the app's `error:` prefix), and `probe midi --list` reports unavailable MIDI input/output ports and exits 0 when MIDI support cannot initialize (the interactive probe still exits 2). `cargo fmt --check`, clippy `-D warnings` and `cargo test --workspace` pass. `deny.toml` now allows the permissive `CDLA-Permissive-2.0` data licence of `webpki-roots` and the workspace path dependencies carry explicit `0.1.0` versions, and `crates/web`/`crates/shared` declare their MIT licence; this unblocks the `native` CI job on PR #2.

- **2026-12-18** - Milestone 1 MVP shipped and the run closed (plan 0138, tickets 0139-0147, archived). `crates/machinista-audio` adds the cpal/ALSA output host (48 kHz/256 frames/stereo, 44.1 kHz offline-tested), the 440 Hz test tone, the preloaded synthetic pad-1 WAV, Shift+MUTE/Ctrl-C panic, peak/xrun telemetry, `probe audio --soak` with a fatal stream latch and a test-only allocation guard. `machinista-core::project` reads and atomically saves the lossless `schema_version: 1` format (unknown fields preserved) through `import-project`/`save-project`; `install.sh` + udev/desktop entry/optional user unit; CI adds the Ubuntu 22.04/Fedora/Arch matrix and release artifact. Evidence: `cargo test --workspace`, both web test sets (42/42, 59/59), clippy `-D warnings`, fmt, `./scripts/commit-gate.sh --full` exit 0 (browser 35/35), `./scripts/check-install.sh` and `./scripts/check-project-oracle.sh` pass; MK2 acceptance signed 2026-12-17 (PAD 1, Shift+MUTE, 10-minute real-time PipeWire soak 600.1 s / 112,511 callbacks / 0 xruns; display-update sub-check deferred to Milestone 2). `cargo audit`/`cargo deny` not installed locally; CI runs them.

- **2026-12-08** - Milestone 0 shipped and the run closed (plan 0121, tickets 0122-0137, archived).
  All tickets are done; the MK2 acceptance procedure passed on the device on 2026-12-08. The oracle build and the golden `fixtures/` capture (MK2 input/pads/LEDs/
  display test card, MK3 input/pads/LEDs/full frame, replay transcript; `docs/oracle.md`,
  `fixtures/README.md`). `machinista-core` gains config/exit codes/logging, and the binary gains
  `devices`/`doctor`, `probe mk2 --info|--displays|--controls|--leds|--soak|--replay|--capture`,
  `probe mk3 --info|--frames` (libusb full frames, no unit) and `probe midi --list`. The MK2 protocol
  decoders/encoders, MK3 protocol and frame encoder are golden-tested against the oracle bytes;
  hidraw discovery, permission errors and hotplug supervision are fake-tested. `packaging/udev/`
  ships `uaccess` rules, `docs/architecture.md` records the thread model, and
  `docs/hardware-test-log.md` holds the acceptance rows and the owner's sign-off block. Evidence:
  `cargo test --workspace` exit 0 across every crate and suite, web 42/42 and 59/59, fmt and clippy
  `-D warnings` clean, `npm run check` and `npm run prototype` 35/35, `css:check`, `check-skills`
  and `udevadm verify` clean; `cargo deny` is still not installed locally (CI runs it). The owner
  ran the MK2 procedure on 2026-12-08: enumerate, displays, controls, LEDs, MIDI and soak/hotplug
  passed; audio/project remain deferred to M1/M2.

- **2026-12-07** - Ticket 0124: the native workspace and the harness reset. Added
  `machinista-core`, `machinista-controller`, `machinista-testkit` and `machinista-app` (the
  `machinista` binary), the boundary test, `rust-toolchain.toml`, GPL-3.0-or-later `LICENSE`,
  `THIRD_PARTY_NOTICES.md`, `deny.toml`, CI and the musl-gcc check. Replaced the Soultek home with
  the Machinista review dashboard in Dioxus, moved the six dashboard fields into the registry,
  reset the layout/PWA/manifest/service worker, removed the Soultek assets, subscribe module and
  `index` prototype, fixed the wasm frame after hydration, and rewrote the browser checks for the
  dashboard. `npm run check` passes 12/12 shots and 35/35 shell checks; the Rust gates pass.
  `cargo deny` is wired in CI but not installed locally.
- **2026-12-06** - Init the Machinista Rust rewrite (plan 0121, run `machinista-rust`): the
  repository becomes the native `machinista` workspace plus the template's Dioxus review harness
  (ADR 0010) under GPL-3.0-or-later (ADR 0011). `FEATURE.md` is the original Machinista brief; the
  template-review brief it replaced is kept at `SPEC/setup/FEATURE-template-review.md`. This run is
  Phase 0 + Milestone 0 only: workspace/CI, MK2 probe (info/displays/controls/LEDs), MK3 protocol
  and golden tests (no hardware claim), MIDI notes, hotplug/soak, udev/docs. Tickets 0122-0137;
  prototypes 0122 (`probe.html`) and 0123 (`home.html`). The controller display pipeline is ported
  as latest-wins display/output threads with byte-exact encoders, not the Python render process.
  GPUI was considered and rejected; Dioxus stays for the harness. Recorded drift: WORKFLOW rule 4
  maps probe ids to native modules, and `npm run check` compares the dashboard only.

- **2026-11-29** - Hero shader, element backgrounds and the card's fade-out opening (plan 0112 and
  0030, tickets 0110-0120, run closed): the hero's ground is the self-hosted *Desert Sand* WebGL2
  shader (`SPEC/assets/shaders/`, one manifest row, one renderer shared by prototype and app). A
  `Background` content field now stores none, a palette colour, an uploaded image or a shader;
  `hero.background` defaults to `shader:sand`, and both `/manage` and Inspect offer the registry's
  options. The card alone rounds to 12px, and its opening turns to the black back, fades the card
  and its contour out, then expands the video frame (Rust sequence 0/300/500ms, expansion 280ms,
  focus after it). The renderer draws one still frame on a software GPU and for reduced motion, and
  the full-screen blur is dropped while the card moves so the turn keeps its pacing. The validated
  comments were archived and `REVIEW_RUNS` rotated to `r004`. Evidence: `commit-gate.sh --full`
  exit 0; 80 preview + 63 prod tests, 24 shared tests run directly; clippy `-D warnings` and fmt
  clean; `npm run check` 12/12 + 35/35; `npm run card-video` ok; `css:check` and `check-skills`
  clean.

- **2026-11-26** - Template workflow (plan 0097 follow-up): a run is now a branch and a PR.
  `add-feature` gates on a clean tree and an empty `SPEC/tickets/`, then creates
  `run/NNNN-<slug>` from the default branch before writing its plan. `close-run` gates on that
  branch and `gh auth status`, commits once, pushes the branch and opens the PR with summary,
  features, checks and review sections. `AGENTS.md`, `SPEC/WORKFLOW.md` (rule 9) and `README.md`
  document the branch/PR rule and the `gh` requirement.

- **2026-11-26** - Template boundary and stable baseline (plan 0097, tickets 0098-0109, run closed):
  ADR 0009
  separates the application-owned registry/identity (`shared::site`) from the template vocabulary
  (`shared::content`) and the preview/manage machinery. A route now resolves to its page and
  prototype through the registry (no `/about`/`index` guess), Inspect and `/manage` carry the page
  with every read/write, the field rule lives in the registry, and `/manage` renders the signed-in
  editor server-side (with a one-shot hydration seed). The prod smoke gate matches the real routes,
  the manifest carries Soultek's identity, the worker precaches only files that exist, and the
  history folders, ADR index and live docs are reconciled. `SPEC/templates/app-reset.md` lists what
  a new application replaces. The tickets are archived. Evidence: fmt, clippy `-D warnings`,
  shared 21, prod 60, preview 76 tests; `npm run check` 12/12 + 35/35; `npm run content-editing`
  green; `PROD_PORT=3100 ./scripts/prod-smoke.sh` green; `check-toolchain`/`check-skills` green.
  The preview and prod stacks were left running at :3001 and :3100 for the developer review.

- **2026-11-24** - Comment status and ticket link from the review UI (plan 0019 closed, ticket 0023):
  each Inspect comment row now carries a flow-status select and a four-digit ticket field, both
  writing `PATCH /__preview/comments/:id` - the same route `apply-comments` uses. The route validates
  against `shared::COMMENT_STATUSES` (never `archived`; the archive route owns it), takes an empty or
  four-digit ticket, refuses an empty patch, keeps the admin token server-side and returns the
  updated record. Eight route tests pin status, ticket, unknown status, archived, empty patch,
  malformed ticket, missing token and unsafe id; `router_with` is the mock-PocketBase seam. The
  `apply-comments` and `WORKFLOW` status sections name the route and the ticket `in-progress` ↔
  comment `in_progress` mapping. Also fixed the sidebar run line (`/__preview/run` now returns
  `{run, label}`, pinned by a test) and made e2e 0081 read whichever `/manage` form is live (setup
  vs sign-in). Gate: `commit gate: ok`, fmt and clippy clean, 54 prod + 69 all-features tests,
  `npm run check` 35/35, `npm run css:check` clean. Tickets 0026-0028 (done since 2026-11-02) were
  archived with 0023; `SPEC/tickets/` is empty.
- **2026-11-20** - Prod stack can be claimed: after plan 0055 closed, the rebuilt :3100 container
  showed `/manage`'s sign-in card with an empty `editors` collection, because the prod `app` service
  never received `POCKETBASE_ADMIN_TOKEN` and ADR 0008's setup route needs it (503 without, per the
  ADR). `compose.yaml` now passes `${POCKETBASE_ADMIN_TOKEN:-}` to `app` with the ADR note; unset is
  a no-op, so a host that never sets it keeps the sign-in page. `README.md`'s "Editing content" and
  "Deploying" sections were still telling the pre-0070 story (create the account in the admin UI;
  the token is review-only) and now describe the setup card and the token's one non-review use.
  Verified live on :3100 (`#manage-setup` renders, review routes still 404, preview untouched);
  ticket 0096.
- **2026-11-20** - Content editing shipped (plan 0055, tickets 0056-0095, 40 tickets in 19 review
  rounds): the `editors` auth collection and the `page_content` key/value store behind the typed
  registry in `crates/shared`, an editor session in an opaque HttpOnly cookie scoped to `/manage`,
  and a first-run setup card while `editors` is empty (`SPEC/adr/0008`); a validated content write
  API with reset and image upload served at `/content/media/<page>/<key>?v=<updated>`; the home page
  reading content during SSR via `content_blocking` and hydrating from the embedded `#content-data`
  JSON (30s cache, invalidated on write) with every static fallback intact, so no rows and a
  PocketBase outage both render the old page; `/manage` as a CMS-style editor - body breadcrumb,
  collapsible 112px page rail, four collapsible registry groups and a closing save panel whose
  button carries clean/dirty/saved with a red fading error line and no status sentence or save
  toast; Inspect editing in the preview build; and the review shell work that came with it
  (prototype state chips in the yellow bar, section-header picking, the crosshair following Inspect,
  form controls usable while picking). Gate green after a stack rebuild (fmt, clippy `-D warnings`,
  both test sets, `npm run lint`, `npm run check` 12/12 + 34/34, `npm run content-editing` 23/23);
  the `r002` comments were validated and retired and `REVIEW_RUNS` gains `r003`.
- **2026-11-16** - Soultek home page shipped (plan 0030, tickets 0031-0054): one screen with the
  `ImMoRtAL MemORIES` title, the tarot card and the listening/newsletter footer. Prototype rounds
  1-8 settled the card's transition - one flip, the black back expanding into the 16:9 frame with
  the expander as its only edge, content fading in at final size, no flip on close; the hover is a
  static glow with a 1.02 transform; the video frame carries no title. The Dioxus port (`Direction`,
  `CardVideo`, `EXPAND_MS`) keeps every id and `data-proto`, and the embed is created 400ms after
  `open`, never inside the motion. Comments validated and archived; the review run rotated to
  `r002`. Checks: commit gate `--full` exit 0, `npm run check` 12/12 + 28/28, `card-video` 24/24.

Newest first. One entry per committed change: date, what changed, which `SPEC/` documents it produced.

- **2026-11-16** - Prototype round 6 (ticket 0048): the card-to-video transition is four states -
  rest, flipped, faded, open - with the card hidden while open and the 16:9 frame replacing it in the
  flow at the header's content width; the title never moves and reduced motion is instant. Measured
  at 390/768/1280; prototype suite 27/27.

- **2026-11-16** - Review round 4 fixed the review frame (ticket 0045): the picker script was rendered
  inside the app document, which desynced Dioxus hydration, so no handler fired in the shell. The
  shell now injects `/__preview/picker.js` and keeps `__preview_frame=1` across the router's history
  writes; picking follows the sidebar (on only while Inspect is open) and the picker asks the shell
  for its mode on load. The card opens and the consent checkbox toggles with Inspect closed.

- **2026-11-16** - Soultek home implemented in Dioxus (plan 0030, tickets 0033-0035 and
  0039-0042): the header carries the supplied wordmark and one booking link, the hero reads
  `ImMoRtAL MemORIES` centred above the tarot card, the card uses the site's gradient-gold edge and
  opens the YouTube video in a 16:9 frame loaded only on click (Escape and Close restore focus), the
  listen band carries the four brand marks, and the footer keeps the newsletter. `/about` answers
  404. `e2e/checks.json` measures the new ids; suites 12/12 and 27/27, subscribe 5/5.

- **2026-11-16** - `init-app` for Soultek (plan 0030): DESIGN.md rewritten for the band (palette
  from soultek.art plus the landing design's tan and deep red; Cinzel Decorative + Libre Baskerville
  from the site's computed styles), the filmmaker example retired, `/about` dropped, the newsletter
  form kept. Imagery extracted from `designs/Soultek-Landing-Page.svg` and downloaded from the
  artist's site into `SPEC/assets/soultek/` (downscaled, never hotlinked). Tickets 0031-0032 are the
  prototype phase, 0033-0035 the implementation phase. The CMS (inspect editing, `/manage`) is the
  next run.

- **2026-11-16** - Plan 0029 phase B: the app is Dioxus 0.7 fullstack (ADR 0004). `crates/server`
  (Axum + Maud + htmx) is deleted; `crates/web` holds routes, pages, the vendored rust-ui `Button`
  (`src/ui/`, source commit pinned), the subscribe server function, the PWA bits and the review shell.
  Tailwind v4 is compiled once into `SPEC/assets/tailwind.css`, which prototype and app both link;
  the browser CDN and htmx are gone from the prototype too. Server deps are optional behind the
  `server` feature, `preview` implies `server`, and Dioxus must not own `/static` (the server drops
  dx's empty bundle folder and refuses a non-empty one). The frame keeps `__preview_frame=1` across
  client-side navigation. Gates moved to `cargo test -p web` in both modes plus `npm run css:check`;
  browser checks 39/39. DESIGN.md sections 3, 4 and 6 updated with the reasons.

- **2026-11-16** - Plan 0029 phase A (uncommitted, awaiting approval): skills moved to one agent-neutral folder `.agents/skills/` (ADR 0005), with `.claude/skills` and `.gg/skills` as symlinks; the template's own workflow is now `init-app`, `prototype`, `apply-comments`, `add-feature`, `implement`, `resume-run`, `close-run` (`feature`, `spec-feature`, `review-change` retired); vendored `design-taste-frontend` (`Leonxlnx/taste-skill`, MIT) added; the mattpocock bucket keeps only the seven skills the workflow calls; `scripts/check-skills.sh` checks the layout and the links; `AGENTS.md`, `SPEC/WORKFLOW.md`, `README.md`, `HANDOVER.md` and the `/commit` command point at the new names. `SPEC/adr/0004` (Dioxus replaces Maud + htmx) and `0005` recorded. Dioxus migration is phase B, not started.

- **2026-11-16** - Ticket 0024: the reference HTMX -> PocketBase write - the subscribe form's three prototype states, a `newsletter` collection (public create, no public read), `POST /subscribe` in the base router with trimmed validation and real status codes (422 for the visitor, 502 for an outage, raw errors never rendered), pinned by route and view tests; `npm run subscribe-states` proves it live. Fixed on the way: a dead 400->422 arm, fragments that always answered 200, `double..dot@` passing validation, and missing state markers.
- **2026-11-16** - Ticket 0022: the prod image is built and gated - `scripts/prod-smoke.sh` builds it, asserts the review split (200s, review routes 404, no review chrome in responses, `/sw.js` or the binary) and stops it, with `--expect-fail` as its self-test; it caught `__preview` leaking into every build through a comment in `SPEC/assets/sw.js`. `dev-stack.sh --prod` runs the prod service, `--status` lists stopped containers too; the deploy story is `README.md` "Deploying"; `review-change` gained the optional prod gate.
- **2026-11-16** - Vendored skills' invocation names documented: `AGENTS.md` and `docs/agents/domain.md` say a named upstream skill (`Call the Skill tool with "tdd"`, `/grill-with-docs`, `grilling`, `domain-modeling`) means reading `.claude/skills/mattpocock/<name>/SKILL.md`, and that the un-vendored productivity names are done by hand.
- **2026-11-16** - Vendored-skills audit made two-directional: `scripts/check-skills.sh` now fails on a `mattpocock/<name>` row whose folder is gone *and* on a vendored folder with no table row (the old `[a-z0-9-]+` row pattern could not see a prefixed row), requires the upstream `README.md` body unmodified (sha256 pinned between two markers) and the upstream `LICENSE` copyright line, and `AGENTS.md` states the licence is bucket-level, not per-folder.
- **2026-11-16** - Matt Pocock's engineering skills vendored: 20 skills, unmodified, from `mattpocock/skills` (`skills/engineering/`, commit `5863806`) under `.claude/skills/mattpocock/` and its `.gg` mirror, with the upstream MIT licence beside them; `README.md` and the `AGENTS.md` skills table index them as `mattpocock/<name>`, `docs/agents/` holds the issue-tracker and domain-doc bridge (`SPEC/tickets/`, `CONTEXT.md`, `SPEC/adr/`), and `scripts/check-skills.sh` walks the subcategory and requires a frontmatter name per vendored skill.
- **2026-11-06** - Tickets 0021 and 0025: PWA baseline (manifest, maskable icons, `theme-color` and a versioned service worker in `SPEC/assets/`, served and precached from `routes/pwa.rs`; only a build without `preview` registers it, and documents or `/__preview/*` are never cached) and the demo content removed (film catalogue, poster assets, `film_card`/`section_heading`, the mockup and the stub `/dashboard`); the starting example is the hero + subscribe form, with `/about` as the second page. Docs reconciled: DESIGN.md sections 1, 3 and 7, `AGENTS.md`, `HANDOVER.md`, `SPEC/issues.md`.
- **2026-11-02** - Dependency audit wired in: `scripts/commit-gate.sh` runs `cargo audit` (blocks on a vulnerable locked crate, prints unmaintained warnings without failing) and `check-toolchain.sh` reports whether cargo-audit is installed; README lists the command.
- **2026-11-02** - Setup artefacts archived: `INIT.md` and the stack blueprint moved from the root to `SPEC/setup/` (blueprint renamed `rust-htmx-pocketbase-blueprint.md`), unedited, as history; README, `CONTEXT.md`, `HANDOVER.md`, `SPEC/issues.md` and `scripts/check-toolchain.sh` point at the new paths.
- **2026-11-02** - Check tooling and commit gate: `scripts/commit-gate.sh` runs fmt, clippy, both test sets, the toolchain/skills check and `npm run lint` (`--full` adds `npm run check`); `check-toolchain.sh`'s shell leg now runs the real shellcheck+shfmt and adds `shell` to `missing` when it finds something; `/commit` (`.gg/commands/commit.md`, mirrored in `.claude/commands/`) runs the gate then the `review-change` walk before committing; `frame_notice` escapes `<` so a crafted `?path=` cannot close its script (pinned by `the_frame_notice_cannot_close_its_script`).
- **2026-11-02** - Shared-vocabulary follow-up: the dashboard has its own prototype (`SPEC/html/dashboard.html`), so every route names a real one; the shell opens the frame on the page's own route (`app_path`), offers Prototype only when the file exists, and returns to that route after a prototype (`?path=`, reported by a notice the prototype viewer appends); `inspect.js` is served with a content hash so a rebuilt shell is never a cached one; the footer rendered `#subscribe-form` twice (layout wrapper + `subscribe_form::markup`), fixed and pinned by `no_page_renders_a_duplicate_id`.
- **2026-11-02** - Shared-vocabulary pass (checklist item `naming`): `/about` is a real page (route, prototype `SPEC/html/about.html`, `data-proto="about.hero"`, tests pinning one prototype per page), the nav answers from `shared::PagePath` so a handler and its nav entry cannot drift, `FilmSummary.slug` is documented as the poster key instead of a dropped `/films/` route, `released_card` lost its unused slug parameter, `/__health` exists as `server::health` (the comment promised it), and `SPEC/adr/` holds the decision records.
- **2026-11-02** - Handover and commit of the docs work: `HANDOVER.md` gained a "where it stands now" section (docs single-sourcing, checklist state, end-of-run check results, next steps), `.gg-checklist.json` kept out of the container build, and every gate re-run green (fmt, clippy, both test sets, dev-stack build, skills, toolchain, `npm run check` 12/12 + 26/26).
- **2026-11-02** - Docs entry point: `README.md` (purpose, requirements, quick start, config, tests, layout) and `LICENSE` (MIT) added; setup commands live in the README only, `HANDOVER.md`, `SPEC/WORKFLOW.md` and `e2e/README.md` point to it (HANDOVER keeps only what was last run). `SPEC/issues.md` records the reconciliation and keeps `INIT.md` at the root as the unedited original request, flagged in the README and here. Checklist item `docs`.
- **2026-11-02** - Review comments 0026/0027/0028 validated and archived (human: "consider the task done"; demo values accepted): the author name is `shared::AUTHOR_NAME` (hero, header, title, copyright), the footer labels the social list "Newsletter", and released posters show a caption on hover and on keyboard focus. Tickets 0026-0028; both comments `implemented`, awaiting human review before `validated`.
- **2026-11-02** - Ticket 0020: the review bar serves the request again - **Prototype** toggles the raw `SPEC/html` file (`aria-pressed`, darkened while it shows, second press returns; visibility is the `hidden` class so `fixed` cannot win), **Inspect** unchanged; Compare, the `?__preview_frame=1` second render path and the bar-less layout are removed; `e2e/compare.mjs` becomes `e2e/prototype.mjs` (7 checks). Fixed an in-frame link click (Home) nesting the shell inside the frame - repeatedly, since the nested shell has its own Home link: `is_frame` also recognises a same-host frame referer on any path (the old same-path comparison failed cross-path: `/about` linking Home), the shell re-adds the frame flag to same-origin link clicks inside the frame, and it replaces a frame that ever contains a bar. Then the review shell: the bar kept only Prototype and Inspect (both pressed toggles), the Desktop/Tablet/Mobile presets moved into the sidebar with desktop as the default, and Inspect hovers over the frame without resizing it; picking stays active with the panel open (the panel covers only the right edge, and a pick on any visible element is accurate). The shell: Inspect became a shell region (narrows the frame, styled from `SHELL_CSS`, no Tailwind), picking moved into the frames via an injected `postMessage` picker (a `data-proto` pick maps to its visible twin), the bar and Inspect sidebar are a wrapper, the page renders in one frame (app or raw prototype) with Desktop/Tablet/Mobile presets, and the page document carries no review chrome, so nothing shifts on a switch. Plan `SPEC/plans/0019-conclude-the-template.md` (drift table: button drift, PWA, prod build, comment/ticket sync, backend loop, demo content) and tickets 0021-0025 written.
- **2026-11-02** - Handover: the mockup is back under `SPEC/mockups/` (it had been lost with the demo assets), compare frames, and `HANDOVER.md` with the request checklist and remaining adjustments.
- **2026-11-02** - Prototype is the single source: `SPEC/html/index.html` and the demo assets moved back to the template home (assets under `SPEC/assets`, served by the app in prod and preview); preview bar gained **Compare** (prototype above, implemented view below, same URL); prototype loading accepts a `:`-separated `SPEC_HTML_DIR`. `SPEC/demo/` keeps only design and history.
- **2026-11-02** - Fresh-project preview fixed: compose defaults to `/app/SPEC/html` with both dirs mounted, the image creates that dir, `dev-stack.sh` recreates the preview when the served folder is invisible, `e2e` uses the served dir, and the questionnaire is back under `SPEC/templates/design/`. Proven with and without `SPEC/demo/`.
- **2026-11-02** - Demo-shaped defaults removed: prototype dir defaults to `SPEC/html` (demo opted in explicitly by compose, `dev-stack.sh`, `e2e`); demo plans renamed `demo-000N-…`; hard-coded "next number" dropped from AGENTS/NUMBERING; changelog note added for pre-split paths.
- **2026-11-02** - Template/demo split (note: pre-split changelog entries below cite the old layout — `SPEC/plans`, `SPEC/html`, `SPEC/assets`, `SPEC/DESIGN.md` — which now live under `SPEC/demo/`): demo design, prototypes, assets, plans/tickets/archive and browser-check selectors moved under `SPEC/demo/` with `demo-` prefixed ids; template `SPEC/` keeps `DESIGN.md`, `WORKFLOW.md`, new `NUMBERING.md` and `issues.md`; numbering rule added to `AGENTS.md`, `feature`, `spec-feature`, and enforced by `check-skills.sh`; open template items recorded.
- **2026-11-02** - Template readiness: new `feature` skill (grill -> spec -> prototype -> review -> implement -> close) with mirrors and `AGENTS.md` entry, stale ticket 0016 archived, `.DS_Store`/lock/token files ignored, first commit.
- **2026-11-02** - Filter fix: `all` now lists every current-run status except `archived` (in_progress and implemented included); `active`/`open` keep the hidden set; tests cover 7 statuses across 3 scopes and the live scopes were checked with in_progress/implemented records.
- **2026-11-02** - Comment runs and `archived` status (ticket 0018): `run` field, scopes This run / Open / All, archived comments filed with their ticket in `SPEC/archive`; 0.40 schema rebuild migrations and a data-preserving copy. Live-verified.
- **2026-11-02** - Inspect sidebar filters handled comments (ticket 0017): defaults to `open`, Open/All chips, status labels in prose; server filter param `closed=1` for the full history. Verified live.
- **2026-11-02** - `/apply-comments` run: nothing new open; comments 0014 and 0015 marked `validated` (human confirmation) and archived. Status keys made dash-free (`in_progress`, `prototype_ready`) by migration 1750000100 with existing records migrated and labels in `shared::COMMENT_STATUSES`; `dev-stack.sh` now forces a restart when PocketBase is not answering so a failed migration cannot leave a zombie.
- **2026-11-02** - Skills layout made canonical and checked: `skill/SKILL.md` special case removed, one load instruction for all five, `scripts/check-skills.sh` (called by the toolchain gate) fails on mirror drift, a folder without `SKILL.md`, or an `AGENTS.md` entry with no file. Skill and host clippy flags unified to `--all-features`.
- **2026-11-02** - Project skills made discoverable: `AGENTS.md` (index + load instructions), mirrors in `.gg/skills/` and `skill/SKILL.md`, `apply-comments` rewritten to use the live stack and `npm run check`.
- **2026-11-02** - Browser checks hardened: Chromium presence probed by binary (not `--dry-run`), measured ids moved to `e2e/checks.json` with validation and missing-element failures, prototype leg can no longer be skipped silently, scripts always build the preview binary, split tests added (`tests/split.rs` + a real prod route test). `init-app` step 0 now starts the stack before `npm run check`.
- **2026-11-02** - Browser test setup integrated: `e2e/` Playwright scripts (`npm run check`/`shots`/`compare`), `scripts/check-toolchain.sh` gate wired into `init-app`, WORKFLOW rule 8 and the review skills. `npm run check` passes against the live preview.
- **2026-11-02** - Ticket 0015 follow-up: poster tiles no longer link to the dropped `/films/*`, dead-link and route guards added, and a Maud class-attribute bug on the active nav link fixed (all pinned by tests).
- **2026-11-02** - Live comment applied (ticket 0015): nav reduced to Home + About in `shared::NAV` and the prototype, test added, redeployed and verified in the running app; `/films`, `/screenings`, `/contact` dropped from ticket 0013.
- **2026-11-02** - Shell lint installed and clean: `shellcheck -s bash` (0.11.0) and `shfmt -i 2 -ln bash -d` report nothing on `scripts/dev-stack.sh`; stack re-run exits 0 with both containers up and the Inspect sidebar loading 3 PocketBase comments.
- **2026-11-02** - `scripts/dev-stack.sh` rewritten in bash per the shell style pack: `set -euo pipefail`, `[[ ]]`, quoted expansions, `local`, `mktemp` + `trap` cleanup, JSON-escaped credentials. Preview bar stays at the top (user decision); re-verified live after the rewrite.
- **2026-11-02** - Live review loop exercised on podman: `scripts/dev-stack.sh` starts PocketBase + the preview container (port 3001) idempotently, a comment left in the Inspect sidebar was stored in PocketBase, and ticket 0014 applied it - prototype first, then Rust, redeployed, class strings verified identical. PocketBase migration and API fixes for 0.40 (`--migrationsDir`, select keys, filter without `sort`).
- **2026-11-02** - Ticket 0008 done: `Containerfile` `PREVIEW` build arg, compose `app` (prod, review code absent) and `app-preview` (profile, prototypes mounted on port 3001), `.dockerignore` hardened. Shared Tailwind config deferred to its own ticket.
- **2026-11-02** - Preview mode implemented and verified (tickets 0001-0005 archived): `preview` cargo feature, `APP_MODE`, prototype viewer at `/__preview/prototype/<view>`, inspect sidebar posting comments to PocketBase via a server-side admin token, additive PocketBase migration and `.env.example`. 20 tests pass with the feature, 13 without.
- **2026-11-02** - Visual comparison at 375/768/1280px: app and prototype now identical in background, fonts, hero/section sizes and layout boxes. Fixed the mobile header wrap + horizontal scroll (DESIGN.md section 5) and the consent label font in both prototype and app.
- **2026-11-02** - App/prototype comparison: ids, `data-proto` counts and order, class strings and head parity identical; title drift fixed (product name + tagline from `crates/shared`). 10 tests pass. Ticket 0011 archived.
- **2026-11-02** - Home view implemented in Rust (ticket 0011, in review): `server` is now a lib + bin, `views/film_card.rs`, `views/section_heading.rs`, `views/subscribe_form.rs`, dark layout, `/static` served from `SPEC/assets`. 8 tests pass, clippy and fmt clean.
- **2026-11-02** - Home prototype `SPEC/html/index.html` written (ticket 0007, in review): 10 component ids, 18 `data-proto` markers, placeholder posters in `SPEC/assets/posters/`, invented sample content.
- **2026-11-02** - `init-app` run on the demo mockup: DESIGN.md sections 1, 2 and 7 written (dark palette, moderate scale, 10 home components mapped), plan 0002 (demo workflow) and tickets 0010-0013 opened, ticket 0006 archived, mockup stored in `SPEC/assets/`.
- **2026-11-02** - DESIGN.md default replaced by the template's Brutalism design system (tokens, typography, anti-patterns, AA caveat on primary). Tickets 0007/0008 updated to match. Plan 0001 records the choice.
- **2026-11-02** - Bootstrap of the workflow documents: `CONTEXT.md`, `SPEC/DESIGN.md`, `SPEC/WORKFLOW.md`, `SPEC/plans/0001-agent-driven-workflow.md`, tickets 0001-0009, skill drafts. No application code changed. Preview/prod mode, prototype route, inspect bar, PocketBase comments, migrations are scoped but not implemented.
