# Plan 0169 - MK2 controller core and the revised roadmap

Status: done (2026-12-20) - software/controller core implemented; owner MK2 pass partial, unrun tests logged for post-run pivot
Date: 2026-12-20
Branch: `run/0169-mk2-controller-core`
Source: developer review of the Milestone 0-2 implementation and the 0162 preview pages on
2026-12-20; owner answers to the roadmap questions (decisions 1-8 below).
Previous runs: plan 0121 (Milestone 0), plan 0138 (Milestone 1), plan 0148 (Milestone 2), plan
0162 (preview navigation and read-only library/probe pages, PR #4).
ADRs: 0013 (controller core before mixer/synth), 0014 (app-owned review harness boundary),
0015 (port the original WebUI assets for the browser editor), 0016 (golden-first audio validation).

## Goal

Turn the current engine/playback foundation into a controller-first groove box station, and record
the revised path to full parity with the original Machinista repository.

Today `machinista run` only routes pads and a few transport buttons; it writes no live display
frames or LED state, has no editing workflow, and live pad/MIDI input only reaches group 0.
Milestone 2's interactive MK2 acceptance rows and the original UI strategy were also left pending
or divergent from `FEATURE.md`.

This run delivers the **MK2 controller core** on the real device: live displays and LEDs,
group/pad/scene selection, transport/tempo/count-in/metronome, sample and preset browsing +
assignment, pattern step/event editing, real-time pattern recording, scene/song/clip handling,
and project save. The core screens and workflows are ported from the original Python controller
implementation and checked with golden display frames. Mixer/synth/FX screens and DSP stay in
Milestone 3; audio recording and the full editable WebUI stay in Milestone 4; LV2, MK3/other
controllers and release platforms stay in Milestone 5.

## Decisions

1. **Repair the baseline before feature work.** Commit 7137123 on `run/0162` fixes the flaky
   real-time allocation guard and the broken deb/rpm packaging CI; PR #4 was merged to `master`
   as `c14a985` with CI green, and this run branches from that updated `master`. The owner still
   runs the six deferred Milestone 2 MK2 rows and signs `docs/hardware-test-log.md`; the Milestone
   2 status is "code delivered; interactive MK2 sign-off pending" until that pass is signed.
2. **Controller core before Milestone 3.** Insert **Phase 2.5 - MK2 controller core** before the
   mixer/synth/effects milestone. A groove box must be playable, editable and savable from the
   controller first; the browser stays an interim read-only library for this run.
3. **Port the original core controller workflows and screens.** The original `app/` controller,
   display and LED modules are the source of truth. This run ports the live session pipeline and
   the core music-making screens: live status/transport, group/pad/scene selection, BROWSE
   (samples/presets), STEP/EVENT/pattern grid, SONG/SCENE/basic CLIPS and save. Golden display
   frames are regenerated from the read-only original renderer. Mixer, synth, effects, sampling
   and recording screens arrive with their DSP in Milestones 3-4.
4. **The app repo owns its review harness.** ADR 0014 amends ADR 0010 / plan 0138: application
   preview surfaces (the Dioxus review harness, `crates/web`, `crates/shared` and app-specific
   scripts) are co-developed in this repository. Generic template improvements still go to the
   template repository. The crate dependency boundary (native crates never import `web`/`shared`
   and vice versa) stays enforced by the boundary test.
5. **The browser editor will use the original WebUI assets.** ADR 0015: Milestone 4 adopts the
   original `web/` HTML/JS/CSS and ports its request set to Rust, adding write APIs, local auth and
   LAN opt-in. The current `SPEC/html/library.html` / `machinista-web` read-only page stays the
   interim library; it is replaced or wrapped when the full WebUI lands. This reverses the M2
   detour from `FEATURE.md` section 9.
6. **Golden-first audio validation.** ADR 0016: build a reproducible offline golden-capture
   pipeline from the original C++ engine before and alongside Milestone 3 DSP. Golden fixtures
   cover test tone, sampler zones, synth patch, effect chain and live-FX chain; Rust renders are
   compared by peak/RMS/max-sample tolerance, and a sampler golden is retrofitted for the M2
   sampler. The Python project read-back oracle stays.
7. **Full original parity minus non-goals.** All music-making scope in `FEATURE.md` stays
   committed: mixer/routing/sends/master, built-in synth, native/live effects and Ducktor,
   automation playback, recording, full editable WebUI, autosampler/slicing/audio loops, WAV/AIFF
   + MP3 export, optional stem separation, pure-Rust LV2 host, and the remaining controllers
   code-complete. Non-goals stay excluded (Pi images, Samba, APT updater, desktop GUI, mobile app).
8. **MK2 is the only hardware gate.** Only MK2 hardware is available now. MK3 and other controllers
   stay protocol/golden/code-complete without hardware claims until units exist; aarch64,
   Flatpak and Pi builds are validated by cross-build/CI or feature-gated where possible.
9. **Record the revised plan without rewriting history.** Plan 0121 gets a dated addendum pointing
   here; `FEATURE.md` remains the original contract. The decision records live in ADRs 0013-0016.
10. **Retire the missing LV2 risk early.** The `FEATURE.md` paragraph 7.6 spike (parse one
    manifest, load one fixture plug-in, enumerate ports, run silence) is scheduled in Milestone 3
    as a risk-retirement ticket before the full host in Milestone 5.

## Revised roadmap

| Phase | Run / when | Outcome |
| --- | --- | --- |
| Baseline | PR #4 + owner MK2 pass | CI green on master (PR #4 repaired and merged); owner runs the six deferred M2 MK2 rows and signs the hardware log; M2 status corrected. |
| 2.5 - MK2 controller core | This plan (0169) | Live MK2 displays/LEDs and core music-making workflows: status/transport, group/pad/scene selection, sample/preset browse + assignment, step/event/pattern editing, real-time pattern recording, scene/song/clip basics, save; golden frames from the original renderer; MK2 hardware pass signed. Exit: a project can be played, edited and saved entirely from the MK2 with live feedback. |
| 3 - Mixer, synth, effects, automation, export | Later run | Per-pad filter/drive/SR/bits/LFO/mod-env/wheel DSP; mixer/routing/groups/sends/master; built-in 4-oscillator 32-voice synth and factory patches; native effects, live FX and Ducktor; automation playback; LV2 risk spike; golden C++ audio pipeline (ADR 0016); normalised offline WAV/AIFF export; controller screens for mixer/synth/effects as the DSP lands; latency/performance budget. Exit: a song with synth, samples and effects renders offline within tolerance of the C++ engine. |
| 4 - Recording, sample tools, full WebUI | Later run | Audio recording/monitoring, slicing/sample edit, audio loops/bounce-to-pad, autosampler; original `web/` HTML/JS/CSS served by Rust with the full request set (samples/projects/sounds/kits/chords/synth/effects/export/LV2 management), write APIs, auth and LAN opt-in; MP3 export; optional stem separation behind a feature flag; controller screens for sampling/recording. Exit: a user can record, arrange, mix, export and manage files without the original app. |
| 5 - LV2, MK3, remaining controllers, release platforms | Later run | Pure-Rust LV2 host and plug-in browser/editor data; MK3 colour UI parity and hardware validation when a unit exists; MK1/Mikro/Plus/JAM as hardware allows; aarch64 release, Flatpak, feature-gated Pi build; parity audit signed. Exit: parity matrix signed or remaining gaps explicitly accepted. |

## Tickets (this run)

| Id | Title | Phase | Blocked by |
| --- | --- | --- | --- |
| 0170 | Core MK2 controller screen and flow spec (prototype) | prototype | none |
| 0171 | Live MK2 session shell, display/LED pipeline and status screen | implement | 0170 |
| 0172 | Group, pad and scene selection with live performance feedback | implement | 0171 |
| 0173 | Transport, tempo, count-in, metronome and position controls | implement | 0171 |
| 0174 | Sample browser, pad settings and sample assignment with safe sampler swap | implement | 0172 |
| 0175 | Preset browser and Sound/Group apply | implement | 0174 |
| 0176 | Pattern step editor and live plan updates | implement | 0172, 0173 |
| 0177 | Event/pitch editing, erase and undo | implement | 0176 |
| 0178 | Real-time pattern recording | implement | 0176, 0177 |
| 0179 | Scene, song and basic clip handling | implement | 0172, 0176 |
| 0180 | Project save and controller edit persistence | implement | 0174 |
| 0181 | Controller core docs, hardware acceptance and full gate | implement | 0170-0180 |

### Ticket notes

- **0170 (prototype)** writes `SPEC/html/controller.html` as the visual/flow spec for the core MK2
  screens and states (status/transport, group/pad/scene, browse samples/presets, step/event
  editing, recording, scene/song/clip, save/confirm), adds the DESIGN.md section 3 rows, and
  records the button/encoder map and LED legend. The original renderer output is the reference for
  the pixels; the prototype is reviewed in preview like `probe.html`.
- **0171** integrates the controller session into `machinista run`: separate input, render,
  display-output and LED-output paths with latest-wins queues, hotplug reconnect, live status
  screen and LEDs while audio runs, and a golden-frame fixture generator from the original
  renderer. It also adds group-aware live note routing so commands can address `group*16+pad`.
- **0172** adds GROUP A-H selection, scene selection/switching the active sequence plan, pad
  triggering with pressure/group offset, MUTE/SOLO basics and LED feedback, with replay tests and
  golden frames.
- **0173** adds PLAY/STOP/RESTART/GRID, tempo editing, count-in bars, metronome on/level and the
  live position/playhead display.
- **0174** adds BROWSE over the library samples/sources, loading a sample onto the selected pad
  (plus basic pad settings), control-thread decode/resample/preload and a real-time-safe sampler
  swap/retire path so the audio callback never allocates or drops the last buffer.
- **0175** adds library preset browsing and applying Sound/Group presets to the selected
  pad/group, preserving unknown fields and reloading samples through the safe sampler swap.
- **0176** adds the STEP/pattern grid screen: select pattern/pad, bank through 16-step groups,
  toggle steps, edit velocity/length/pattern length, and recompile/swap the live plan safely.
- **0177** adds event/pitch editing (note entry, velocity, length, pitch), erase and an undo/redo
  edit history, with the SHIFT-pad shortcuts the original uses.
- **0178** adds REC arm and real-time pattern recording from pads with count-in/metronome,
  quantised placement, velocity/gate capture, overdub/basic replace, stop and undo.
- **0179** adds scene/song/basic clip editing: per-group pattern slots, scene select/copy/clear,
  song add/remove/reorder and basic clip start/length/offset editing, driving the existing
  Scenes/Song/Clips compile modes.
- **0180** adds explicit/atomic save of the edited project to its path, autosave/recovery state,
  controller-visible errors, and original Python read-back validation.
- **0181** updates README/architecture/design/context, adds the controller-core rows to
  `docs/hardware-test-log.md`, runs the full gate, and records the owner's MK2 sign-off. No MK3
  hardware claim.

## Risks

| Risk | Mitigation |
| --- | --- |
| Controller-core scope is large | Vertical slices 0171-0180, each demoable and golden-tested; core screens only; mixer/synth/FX/recording screens deferred to their DSP milestones. |
| Golden frames drift from the original renderer | Generate fixtures from the read-only original checkout; pin font/glyph/widget fixtures; never modify the oracle; fail on mismatch. |
| Real-time safety breaks with live edits/sample swaps | Preload/decode/resample on the control thread; swap immutable buffers/plans via bounded rings and retire old `Arc`s outside the callback; extend the allocation guard to both rates. |
| Project edits corrupt or lose existing data | Typed model with flattened extras, validation, atomic temp+fsync+rename saves, undo history, and original Python `validate_project` read-back. |
| Hardware transport/display throughput or hotplug regressions | Latest-wins display/LED queues, detached render thread, replay/fake tests, short soak, owner MK2 pass; keep panic path. |
| M2 acceptance remains unsigned | Owner runs and signs the six deferred M2 rows after PR #4 merges; `docs/hardware-test-log.md` is the gate; plan 0148 status is corrected in the addendum. |
| Review-harness ownership ambiguity returns | ADR 0014 records app-owned harness/preview pages; template fixes still go upstream; boundary test guards crate imports. |
| WebUI port is large in M4 | ADR 0015 fixes the target now; controller core and DSP milestones stay independent; port module by module with HTTP/integration tests later. |
| Existing CI packaging test regressions | Keep the repaired CI checks (flaky realtime test serialized, rpm package path, deb/rpm target asset paths) in the gate; run both CI and local packaging checks. |
| Legacy app paths differ from XDG | Resolve library assets through `machinista-core::library`; keep sample paths relative in project JSON; never rewrite source WAVs. |

## Verification (run by `implement` and `close-run`)

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
cargo test -p web --no-default-features --features server
cargo test -p web --all-features
npm run css:check
npm run lint
npm run check
./scripts/package.sh --check
./scripts/check-project-oracle.sh
./scripts/commit-gate.sh --full
./scripts/prod-smoke.sh
```

Controller-core specific checks: golden display-frame fixtures generated from the original
renderer, replay/integration tests per workflow, allocation guard at 48 kHz and 44.1 kHz, original
Python project read-back after controller saves, and the MK2 hardware procedure in
`docs/hardware-test-log.md`.

Manual MK2 pass: `./target/release/machinista run --project <project>`; verify live screens/LEDs,
group/pad/scene selection, transport/tempo/count-in/metronome, sample browse/assign, preset apply,
step/event edit, real-time recording, scene/song/clip edits and save, plus the six deferred M2
rows.

## Definition of done (this run)

- PR #4 repaired and merged; owner signs the six deferred M2 MK2 rows; master CI green.
- Tickets 0170-0181 are done and archived; golden-frame, replay and project-oracle checks prove
  the workflows without hardware.
- The owner runs the MK2 controller-core pass and signs `docs/hardware-test-log.md`; MK3 stays
  unclaimed.
- README, architecture, DESIGN and CONTEXT match the implementation; plan 0121 addendum and
  ADRs 0013-0016 are in the repository.
- The full gate passes and the run branch has one reviewable PR.


## Outcome (software implementation; owner MK2 pass pending)

Tickets 0170-0181 implemented the Phase 2.5 MK2 controller core on `run/0169-mk2-controller-core`:
`SPEC/html/controller.html` plus `SPEC/assets/controller/` prototype states; the ported Fokus V2
renderer/fonts and 35 golden states in `fixtures/controller/`; the live `ControllerState`/
`ControllerSession`/LED/persistence modules covering status, transport/tempo/count-in/metronome,
group/pad/scene selection, sample browse/assign, preset apply, step/event/grid editing and
undo/redo, real-time recording, scene/song/clip editing and atomic save/autosave recovery. The
workspace, web, CSS, lint, packaging-recipe, oracle, preview (`npm run check` 12/12 + 35/35),
commit-gate (`--full`, exit 0 including navigation 17/17; cargo audit skipped because not
installed) and prod-smoke (exit 0 after pruning unused podman images following a full host disk
while committing the first prod build) checks pass locally; details are in ticket 0170-0181
outcomes and `docs/hardware-test-log.md`. Fixture regeneration is deterministic (identical
hashes). The owner ran a live MK2 pass on `/dev/hidraw0` on 2026-12-20 before closing the run: live
displays/LEDs, all 16 pads with pressure/release, groups A-H, PLAY toggle start/stop, RESTART,
tempo, metronome/record settings and SHIFT+MUTE panic (`CHOKE ALL NOTES`) passed, and live autosave
recovery was observed (tempo `130.98` restored at restart). The owner then directed the run to
close with the remaining tests logged as **not run** in `docs/hardware-test-log.md` (scene
switch/count-in partials; BROWSE/sample assign, presets, STEP/EVENT/grid, recording,
scene/song/clip and explicit save/read-only error; M2 external MIDI keyboard, MIDI clock in/out
and hotplug). Those tests are frozen with this run because an important post-run pivot may change
them; no unrun test is claimed passed. MK3 hardware remains unclaimed. Tickets 0170-0181 are
archived as done; this plan is closed.
