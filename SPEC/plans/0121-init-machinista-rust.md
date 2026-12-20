# Plan 0121 - Init the Machinista Rust rewrite (Milestone 0)

Status: done (2026-12-08); 0122-0137 done and archived; MK2 acceptance passed and signed on
2026-12-08 (`docs/hardware-test-log.md`)
Date: 2026-12-06
Branch: `machinista-rust` (the developer's name, not the `run/NNNN-<slug>` convention; `close-run`
uses it as the run branch).
Source: `FEATURE.md` at the repository root, copied unedited from
`/home/riban/Apps/machinista/FEATURE.md` (original checkout `beta`, commit `13f6259`, GPLv3-or-later).
The developer's answers at the `init-app` interview on 2026-12-06.
ADRs: 0003 (one prototype home), 0009 (template machinery vs application code), and the new
`SPEC/adr/0010-native-product-and-review-harness.md`,
`SPEC/adr/0011-gplv3-or-later.md`.

## Goal

Turn this repository into the **Machinista Rust workspace**: one native binary that owns the
Maschine MK2/MK3 controller, the audio engine, MIDI and the project model, with no Python or C++
runtime. This run tickets **Phase 0 + Milestone 0** only - the hardware spike that proves HID,
displays, LEDs and MIDI before any audio or song model work. The full roadmap is recorded here so
later runs start from the same contract.

The template's Dioxus/PocketBase review harness stays in the repository as **development tooling**.
It serves the HTML prototypes, the Inspect sidebar and the PocketBase comment workflow. It is not
the product and is not shipped in the native binary. The later browser-page milestone replaces the
harness's project-home placeholder with the real page; until then the harness home is a review
dashboard.

## Decisions

1. **Native product, web review harness.** The product is `crates/machinista-*` and the
   `machinista` binary. `crates/web` and `crates/shared` remain the template-owned review harness.
   They are dev tooling: prototypes, comments, `/manage`, browser checks. The native binary does not
   depend on them. ADR 0010.
2. **GPLv3-or-later.** The rewrite is a derivative of the GPLv3 original. The combined work,
   including the review harness distribution, is GPLv3-or-later; the template's MIT notice stays
   in `THIRD_PARTY_NOTICES.md`. ADR 0011.
3. **Start with the MK2 probe.** No audio engine, song model, LV2, browser page or packaging in this
   run. The first demoable command is `machinista probe mk2 --info`, then `--displays`, then
   `--controls` and `--leds`. FEATURE.md section 14.1.
4. **One binary, focused threads.** Control thread owns state; input, display render, output and
   audio are separate. Display output is latest-wins and never blocks input. The audio callback
   (Milestone 1) never allocates, locks, logs or does USB I/O. ADR 0003 of FEATURE.md (one process).
5. **Protocol constants are facts.** Every report layout, byte order, threshold and USB identity is
   cited from the original file and pinned by a golden fixture. Never guess bytes. FEATURE.md
   sections 6.1/6.2 and 14.2.
6. **MK2 hardware gate, MK3 code-complete.** MK2 is validated on the real device; MK3 is
   implemented and golden-tested but not claimed on hardware until a unit exists. FEATURE.md 11.3.
7. **XDG and udev, no fixed identities.** Config in `$XDG_CONFIG_HOME/machinista/config.toml`,
   state in `$XDG_STATE_HOME/machinista/`, cache in `$XDG_CACHE_HOME/machinista/`. No
   `/home/machinista`, no root daemons, no NetworkManager/Samba/systemd requirement. udev rule with
   `TAG+="uaccess"` for `17cc:1140`, `17cc:1600`, `17cc:1820`.
8. **No desktop GUI.** The controller is the primary interface. The review harness and the later
   browser page are the only screens. GPUI was considered and rejected on 2026-12-06; Dioxus stays
   for the review harness.
9. **Two visual systems, one prototype home.** `SPEC/html/home.html` is the review dashboard;
   `SPEC/html/probe.html` is the controller display spec (MK2 256x64 mono, MK3 480x272 colour).
   The probe ids map to native modules, not to RSX; DESIGN.md section 3 records the adaptation of
   WORKFLOW rule 4.
10. **The original checkout is read-only.** It is the oracle. Fixes and generated fixtures never
    write into `/home/riban/Apps/machinista`.

## Roadmap (recorded, not ticketed here)

| Phase | Outcome | Runs |
| --- | --- | --- |
| 0 - Plan and oracle | PLAN, built original app/tests, fixture plan, workspace/CI | 0121 (this plan) |
| 0/1 - Milestone 0 | MK2 probe + MK3 protocol + MIDI notes; hardware spike | 0122-0137 |
| 1 - MVP | cpal output, test tone, one WAV pad, project round-trip, devices/doctor, packaging, MK2 acceptance | next run |
| 2 - Song model | full project model, 16-pad sampler, 96-PPQ sequencer, scenes/song/clips, MIDI clock, read-only browser library, deb/rpm/AppImage | later |
| 3 - Mixer/synth/FX | mixer/routing, synth, effects, Ducktor, offline WAV/AIFF, golden audio | later |
| 4 - Recording/browser | recording, MP3, full browser editor, autosampler, slicing, audio loops, optional stems | later |
| 5 - LV2/controllers | pure-Rust LV2 host, MK3 hardware validation, MK1/Mikro/Plus/JAM, Flatpak, aarch64/Pi | later |

## Milestone 0 deliverables

- Rust workspace and the `machinista` binary. Native members: `machinista-core`,
  `machinista-controller`, `machinista-testkit`, `machinista-app`. `machinista-audio` starts in
  Milestone 1; no empty crates.
- MK2 enumeration and open/close with actionable permission errors; hotplug retry every 1-2 s.
- Input decode for `0x01` (buttons/master encoder/knobs) and `0x20` (pads, pressure, release,
  retrigger, cross-talk).
- Display test cards on both screens (`0xe0`/`0xe1`) and brightness/contrast (`0xf8`/`0xf9`).
- LED test patterns (`0x82`/`0x81`/`0x80`).
- `machinista probe mk2` commands and a replay transport fed by a captured session.
- MK3 protocol module and golden tests: 42-byte input, 64-byte pads, LED reports, 480x272 frame
  packets and the frame encoder; no hardware claim.
- MIDI note in/out via `midir`; `machinista probe midi`.
- Unit/golden tests for every encoder/decoder; fixtures from the original oracle.
- udev rule, build/run/troubleshooting docs and the MK2 hardware test log template.

## Tickets

| Id | Phase | What | Blocked by |
| --- | --- | --- | --- |
| 0122 | prototype | Probe console prototype (`SPEC/html/probe.html`): MK2/MK3 test cards, event log, LED legend, permission error | none |
| 0123 | prototype | Review home prototype (`SPEC/html/home.html`): identity, roadmap, checklist, prototype links | none |
| 0124 | implement | Workspace, harness reset, CI and licence: native members, toolchain, `cargo deny`, GPLv3 notices, Dioxus review home (0123), musl `dx` fix | 0123 |
| 0125 | implement | Oracle build and protocol fixture capture: original app/tests, MK2/MK3 bytes, fixture plan, hardware log template | 0124 |
| 0126 | implement | Core config, errors, logging, exit codes and `machinista` CLI skeleton (`devices`/`doctor` stubs) | 0124 |
| 0127 | implement | MK2 input decoder `0x01` (buttons, master encoder, knobs) + golden tests | 0125 |
| 0128 | implement | MK2 pad decoder `0x20` (pressure, release delay, retrigger guard, cross-talk) + golden tests | 0125 |
| 0129 | implement | MK2 display encoder `0xe0`/`0xe1` + test card + golden frames | 0125, 0122 |
| 0130 | implement | MK2 LED encoders `0x82`/`0x81`/`0x80` + named lights + golden bytes | 0125 |
| 0131 | implement | MK3 protocol: input `0x01`, pads `0x02`, LEDs, display packets `0x84`, frame encoder + golden frames | 0125, 0122 |
| 0132 | implement | MK2 enumerate/open and diagnostics: hidraw discovery, permission errors, real `devices`/`doctor` | 0126 |
| 0133 | implement | MK2 probe CLI: `--info`, `--displays`, `--controls`, `--leds`, replay transport, session capture | 0127, 0128, 0129, 0130, 0132, 0122 |
| 0134 | implement | MK3 probe CLI: `--info`, `--frames`, hidraw + libusb transport, clear "no MK3 found" | 0131, 0132, 0122 |
| 0135 | implement | MIDI note in/out via `midir` + `probe midi` | 0126 |
| 0136 | implement | Hotplug/reconnect, `probe mk2 --soak`, unplug/replug behaviour, hardware test log | 0133, 0134, 0135 |
| 0137 | implement | udev rule, build/run/troubleshooting docs, MK2 acceptance checklist | 0133, 0136 |

## Prototype phase (2026-12-07)

- `SPEC/html/home.html` (0123) and `SPEC/html/probe.html` (0122) are written; both tickets are
  `review`. The probe console uses the generated 256x64 / 480x272 test-card images and two
  terminal-output images under `SPEC/assets/probe/`.
- The design-taste-frontend checker at 1440 leaves 11 FAIL on the dashboard and 5 on the probe
  (plus WARNs). They are the structural marketing checks recorded as accepted deviations in
  `SPEC/DESIGN.md` section 8: no marketing visuals in the status cards, pixel-art upscaling, a
  protocol "product" with no photograph, and text inside review cards measured as page lines. The
  1440/768 grid and all section heights pass.
- `npm run check` and `npm run prototype` are 35/35 against the rebuilt stack; the app home is the
  dashboard and the prototype leg covers `home.html` plus `probe.html`. The browser checks never
  exercise the probe console (it is a native surface), so the probe prototype is reviewed raw at
  `/__preview/prototype/probe`.
- The probe console is the visual spec for `machinista probe mk2` and `probe mk3`; the native
  output is golden-tested against `fixtures/`, not pixel-compared to the prototype.

## Drift from the template defaults

Recorded with its reason, per WORKFLOW rule 7.

1. **WORKFLOW rule 4 (`id` = `data-proto` in Dioxus RSX) is adapted for controller pixels.** The
   native probe has no RSX. Probe prototype ids stay stable and are the comment join key; DESIGN.md
   section 3 maps each one to its native module instead of a Dioxus component. The review home and
   `/manage` keep the original rule.
2. **WORKFLOW rule 5 (`npm run check` app-vs-prototype) applies to the review home only.** The
   product is native, so there is no app frame that can match `probe.html`. `npm run prototype`
   covers the probe prototype; `npm run check` measures `SPEC/html/home.html` against the Dioxus
   review home. A second check for `probe` is added when the prototype lands.
3. **The template's browser page is not the product.** `crates/web` renders the review dashboard and
   later the real browser page; the native binary never serves HTTP and opens no listener. The
   no-network-listener guardrail stands.
4. **The licence changes from MIT to GPLv3-or-later for the combined work.** The template's MIT
   notice is preserved in `THIRD_PARTY_NOTICES.md`; the original project's GPLv3 text and source
   offer are kept.
5. **`SPEC/html/index.html` and the Soultek assets are not the new app.** The prototype skill
   replaces them with `home.html` and `probe.html`; the old views move to git history, not into the
   native app.
6. **hidraw and libusb are used without `hidapi`/`rusb`.** The MK2/MK3 input and LED paths open
   `/dev/hidrawN` through `std::fs` with `O_NONBLOCK` (`libc`), and the MK3 display path calls
   libusb directly on endpoint 4 of interface 5/6. Same reports, endpoints and permissions as the
   oracle; fewer C dependencies and no extra crate. Both sit behind traits (`FeatureReports`,
   `BulkSink`) and are fake-tested.
7. **The template's `/manage` editor carries six dashboard text fields.** They are the eyebrow,
   title, lead, roadmap heading, checklist heading and surfaces heading; the editor stays
   template-owned and the page remains a status dashboard, not a CMS. The browser-page milestone
   registers the real product fields.

## Risks

| Risk | Mitigation |
| --- | --- |
| Protocol constants wrong without a device | Golden fixtures from the original oracle; replay tests; hardware log rows marked "deferred" until the MK2 run. |
| hidraw/libusb permissions | udev `uaccess` rule in 0137; `doctor` prints the exact rule and reload command; clear exit code 2. |
| `dx build` needs a musl toolchain locally | 0124 makes it reproducible; a user-level `musl` extraction at `~/.local/musl` with `~/.local/bin/x86_64-linux-musl-gcc` on `PATH` was verified on 2026-12-06 (`dx build --web` now completes). |
| Template code and native crates drift | ADR 0010 boundary; native crates never import `web`/`shared`; review harness never imports `machinista-*`. |
| MK3 has no unit | Code-complete + golden tests only; release notes never claim MK3 hardware support. |
| Scope creep into audio/song model | This run's tickets stop at the M0 probe; M1 starts only after MK2 acceptance. |
| GPL compliance | Licence file, notices, source offer; `cargo deny` in CI. |

## Acceptance commands

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test -p web --no-default-features --features server
cargo test -p web --all-features
cargo deny check
npm run css:check
npm run check          # review home vs SPEC/html/home.html
npm run prototype      # review shell + probe prototype
./scripts/check-toolchain.sh
./scripts/check-skills.sh
```

Hardware (Milestone 0 exit): `machinista devices`, `probe mk2 --info`, `--displays`, `--controls`,
`--leds`, `probe midi`, `probe mk3 --info` (clear no-device error), unplug/replug. The MK2
acceptance checklist is FEATURE.md section 11.2; the filled log lives in
`docs/hardware-test-log.md` (created by 0136).

## Open questions

- None blocking this run. `O1`-`O10` in FEATURE.md section 15 are accepted as written; O3 (MK3 unit)
  and O6 (stem separation) stay open and are not claimed.

## Definition of done (this run)

- Tickets 0122-0137 are done or explicitly deferred with a reason.
- The gates above pass; the MK2 hardware log is filled or marked deferred.
- `README.md` has build, run, probe and troubleshooting instructions for the native binary.
- The review shell still serves prototypes and comments; the browser checks pass.
- The owner has run the MK2 probe and signed off Milestone 0.

## Outcome

2026-12-08: Milestone 0 shipped. The workspace, the oracle capture and the golden `fixtures/`; the
MK2 input/pad/display/LED protocol with the probe CLI and replay/capture; the MK3 protocol and frame
encoder (golden-tested, no hardware claim); MIDI notes; hidraw discovery, permission errors, hotplug
and soak; the udev rules, `docs/architecture.md` and the signed MK2 hardware log. The owner passed
the on-device procedure (enumerate, displays, controls, LEDs, MIDI, soak/hotplug). Audio and the
project model remain deferred to Milestones 1/2. Tickets 0122-0137 are in `SPEC/archive/`; the run
commit records the gate evidence.


## Addendum (2026-12-20) - revised roadmap after owner review

The owner reviewed the Milestone 0-2 implementation and the 0162 preview pages on 2026-12-20.
Status at that review: Milestone 0 and Milestone 1 complete and signed (2026-12-08 / 2026-12-17);
Milestone 2 code delivered with its interactive MK2 rows deferred, unsigned, and the plan marked
done prematurely; the 0162 preview pages repaired for packaging/realtime CI (commit 7137123) and
merged in PR #4 (`c14a985`). The key gaps against the original repository were the absence of live controller
displays/LEDs and editing workflows, group-0-only live pad/MIDI routing, the new read-only library
page replacing the original WebUI direction, the missing C++ golden audio validation and the
missing LV2 risk spike.

The roadmap above keeps its parity scope (all music-making features minus the FEATURE.md
non-goals) but its order is superseded by plan `0169-mk2-controller-core.md` and ADRs 0013-0016:

1. **Phase 2.5 - MK2 controller core** (plan 0169): live MK2 displays/LEDs and core music-making
   workflows - status/transport, group/pad/scene selection, sample/preset browse and assignment,
   step/event editing, real-time pattern recording, scene/song/clip basics and save - ported from
   the original controller modules with golden display frames.
2. **Milestone 3** follows with mixer/routing, built-in synth, native/live effects and Ducktor,
   automation playback, the LV2 risk spike, golden C++ audio validation (ADR 0016) and WAV/AIFF
   export.
3. **Milestone 4** covers recording, sample tools/loops/autosampler, MP3 export, optional stems
   and the full editable WebUI from the original `web/` assets (ADR 0015).
4. **Milestone 5** completes the pure-Rust LV2 host, MK3/remaining controllers and release
   platforms; only MK2 hardware is a gate for now.

The application repository now owns its review harness/preview surfaces (ADR 0014 amends the
repository-split paragraph of plan 0138). This addendum does not rewrite the Milestone 0 record;
see plan 0169 for the current roadmap and decisions.
