# Machinista web app redesign — minimal monochrome web UI, Tracks and live feedback

**Status:** requirement brief for the next `add-feature` run in a new session.
**Scope:** product web app only; MK2/MK3 controller screens stay unchanged.
**Visual seed:** developer-supplied monochrome UI example image(s)/seed files, provided at session start.
**Supersedes for the web app:** ADR 0015 (original `web/` assets as the browser editor's visual target); the original remains the functional/workflow oracle. Controller pixel/golden contract (ADR 0013 and plan 0169) is unchanged.

INTENT: Give Machinista Linux users — producers and live performers working with Maschine MK2/MK3 — a new companion web app for managing the library, sounds, kits, projects, chords, synth and plugins, plus a new first-class Tracks layer (one Track per Group lane A–H) and read-only live visual feedback when the web app URL is opened while Machinista is running. The web app opens on a **Live** session home (transport/position, active Group/Scene/Pattern/Clip, Track lanes with instrument/effects/loop, pad activity, meters, recording state, audio health), offers a fullscreen low-chrome performance view and compact/scale mode, and covers every management view listed in this file through responsive, accessible, minimal monochrome screens extracted from the developer's visual seed. Music-making, sequencing, arrangement, mixer operation, recording, slicing and audio export remain on the MK2/MK3 controller screens and CLI; the web app manages Tracks (create/rename/delete, bind to Groups, load instrument/Sound, manage effects slots, choose loop/sample source, level/mute/solo) and displays live state read-only.

AESTHETICS: Minimal strictly monochrome interface extracted from the developer-supplied monochrome visual seed/image(s): polarity, grey ramp, typography feel/scale, spacing/density, border/radius/elevation treatment, iconography and motion grammar. The seed is authoritative only for visual language; this brief is authoritative for information architecture, features, constraints and accessibility. No hue anywhere; hierarchy and state come from contrast, type scale/weight, spacing, rules, fills, shape, icons, labels, patterns and subtle motion. Responsive and scalable: adapts from large desktop/LAN screens down to small browser windows, tablet and phone (no horizontal scroll at 375/768/1280/1920 px), with an explicit compact-density/UI-scale mode for live setups and small displays, plus a low-chrome fullscreen performance mode. Feels calm, dense enough, instrument-grade, glanceable and ergonomic for live performance and full-track production. No marketing hero, stock imagery, gradients, glassmorphism or filler copy.

REFERENCES: Developer-provided monochrome visual seed image(s)/UI example, attached at session start or stored under `SPEC/mockups/` (reference only, never served) — extract the visual tokens from it and record the token sheet in `SPEC/DESIGN.md`; do not copy its content, brand, navigation or screen structure. Optional current MK2/MK3 controller reference images, if provided — reference only, controllers are not redesigned. Functional/workflow/request-set reference: the read-only original checkout at `/home/riban/Apps/machinista` (`web/`, `app/web_*.py`, `docs/WEB_UI.md`, `docs/SAMPLE_SETS.md`, `docs/SOUNDS_AND_AUTOSAMPLER.md`, `docs/SOUNDFONT_IMPORT.md`, `docs/SYNTH_PATCH_EFFECTS.md`, `docs/STEM_SEPARATION.md`, `docs/CLIP_ARRANGER.md`, `docs/manuals/`) and the repo's `SPEC/DESIGN.md`, `CONTEXT.md`, `SPEC/plans/0169-mk2-controller-core.md`, `SPEC/adr/0010`–`0016`. The new web design supersedes ADR 0015 as the visual/front-end target for the web app; original `web/` assets remain the functional oracle, not the visual target.

GUARDRAILS: Web app only; never redesign or alter MK2/MK3 controller screens, LEDs, palettes, pixel typography, renderer or the golden-frame/pixel-port contract (plan 0169, ADR 0013); any controller gallery is reference-only and unchanged. Do not alter the Dioxus review harness pages/routes/chrome (Dashboard `/`, Manage `/manage`, Probe `/probe`, preview proxy) or the crate dependency boundary (native crates never import `crates/web`/`crates/shared`; the harness never imports `machinista-*`); scope the new product web app styles/tokens so the harness is not unintentionally restyled unless the developer approves an ADR-recorded change. Do not add web panels for step/pattern editing, event/pitch editing, clip/scene/song arrangement, mixer/routing operation, audio recording/monitoring, slicing/chop/bounce-to-pad or audio export (WAV/AIFF/MP3/MIDI) — those stay controller/CLI; Projects keeps project JSON/ZIP upload/download only. Exclude system/admin controls from the web app entirely: no Power restart/shutdown, SSH toggle, Wi-Fi scan/connect/hotspot, SMB or OS/APT updater; Health telemetry is read-only plus static "manage via your OS" guidance. Stems is optional and capability-gated only as a contextual Samples action/drawer (no nav destination). VirtualJV is optional/deferred, never a main surface, at most a capability-gated contextual sub-panel when a VirtualJV profile is detected. Do not copy the visual seed's content/brand/navigation/assets; no third-party trademarks or personal assets; zero network/CDN/webfont dependencies in prototypes and the app (system fonts or a locally embedded licensed font only); no colour/hue in the new web app; no marketing hero, stock photos, fake claims or exclamation marks. Brand name is fixed as "Machinista"; a minimal monochrome wordmark/mark may be proposed. Preserve native product contracts: `machinista run` opens no network listener by default; `machinista serve`/the web app is the sole opt-in HTTP surface; loopback access opens directly, LAN access is opt-in behind a token/pairing/password gate (`X-Machinista-Token` direction); the browser server must never import or mutate the audio thread directly — edits go through the control thread; the original checkout is read-only. Existing `schema_version: 1` projects must still load and migrate; first-class Tracks are an additive top-level `tracks` collection, one Track per Group lane (A–H), and the schema may evolve beyond v1 when Tracks are present, with original Python read-back guaranteed only for projects without Tracks; record this in a new ADR. Keep controller playback behavior intact by mapping Tracks onto existing Groups/Pads; preserve unknown project fields. No code or HTML before the `add-feature` plan is approved. Licence is GPL-3.0-or-later.

## 1. How the new session must run this

Start the new session with `.agents/skills/add-feature/SKILL.md` and follow it:

1. Gate: toolchain/skills checks and a clean tree with no open tickets; fetch and branch from the default branch. (This file describes a new run; plan 0169's controller-core run is separate.)
2. Load this file as the requirement, then run the `grill-with-docs` interview against `CONTEXT.md`, `SPEC/DESIGN.md` and `SPEC/adr/`. The decisions in section 2 are **locked** from the 2026-12-20 design interview — do not reopen them. Use the interview to settle implementation-level and repository choices (listed below), one question at a time.
3. Inspect the visual seed first. If the developer has not attached it or placed it under `SPEC/mockups/`, ask for it before writing prototype tickets. Keep seed files under `SPEC/mockups/` (reference only, never served); never serve seed images as product assets.
4. Write the plan in `SPEC/plans/NNNN-<slug>.md` and tracer-bullet tickets in `SPEC/tickets/` (prototype phase first, then implement phase) with `blocked-by`, scope and acceptance tests; show the list and wait for approval.
5. Update `SPEC/DESIGN.md` (new web token sheet/tokens, typography, component rules, section 3 ids and Rust locations), `CONTEXT.md` (vocabulary + changelog), and `SPEC/adr/`:
   - new ADR superseding/amending ADR 0015 for the web app design and asset strategy;
   - new ADR for first-class Tracks and the schema evolution beyond `schema_version: 1`;
   - new/updated ADR(s) for the live-feedback/serve/LAN-auth architecture and any change to ADR 0012.
6. No HTML or code during `add-feature`; hand over to `prototype` for phase-1 tickets, then `implement` for phase-2.

### Open points to settle with the developer during the add-feature interview

- Exact prototype view list, file names in `SPEC/html/`, stable kebab-case ids, section 3 rows, preview routing and warm/hot asset flow (one prototype file per view vs grouped views; keep repo prototype rules).
- How the web app obtains live session state and accepts management writes while `machinista run` owns the controller/audio and opens no listener: e.g. `machinista serve` as the sole opt-in server wired to the running session via authenticated local IPC, or another single-owner design; transport for live updates (SSE/WebSocket/polling) and security boundaries.
- Exact Track schema fields, validation, version/schema migration path and engine/control-thread mapping to Groups/Pads; interaction with presets, autosave/undo, project load/save and unknown-field preservation.
- How Track effects chain, instrument/Sound loading and loop/sample selection map onto existing plugin/sampler/audio-loop structures; how capability detection works for Synth, LV2, Patch banks, Stems, VirtualJV and read-only storage.
- Auth/pairing/token flow details, LAN bind behaviour and session-expiry UX.
- How the new monochrome web design tokens/styles compile and are scoped to the product web app and prototypes without restyling the Dioxus review harness (Tailwind/local CSS asset approach).
- Ticket breakdown: prototype tickets per view/group of views; implement tickets for Tracks model/migration, web app shell and management views, live feedback server/stream, auth/LAN, capability gating, tests/docs.

## 2. Locked decisions (2026-12-20 design interview)

1. **Surface & conflicts** — New design covers the **product web app only** (final browser UI + live feedback). MK2/MK3 controller screens/LEDs keep the current design and renderer/golden contract; any controller gallery is reference-only and unchanged. The web app design supersedes ADR 0015; the original `web/` assets remain the feature/workflow/request-set oracle. The Dioxus review harness is out of scope.
2. **Role & features** — Full original-parity management (Samples, Sample Kits, Sounds with zones/SoundFont/Autosampler, Projects, Chords, Synth, Synth Waves, Patch banks, LV2 Plugins) + first-class Tracks + read-only live feedback. Full feature map is parity minus the original brief's non-goals, with every feature tagged browser / controller-only / optional / deferred / excluded. No web panels for pattern/arrangement/mixer operation/recording/slicing/audio export — those stay on MK2/MK3/CLI; Projects keeps JSON/ZIP files only.
3. **Tracks** — New typed `Track` entity layered on existing Groups/Pads: one Track per Group lane (A–H). Proposed fields: id, name, bound Group (A–H), instrument/Sound reference, insert effects chain slots, loop/sample source, level/mute/solo/routing, pattern/arrangement reference. Web can manage Tracks (create/rename/delete bound to Groups, assign/load a Sound/instrument, manage effects slots, choose loop/sample source, set level/mute/solo); live state is read-only. Model adds an additive top-level `tracks` collection; existing v1 projects still load and derive default Tracks; when Tracks are present the schema may evolve beyond v1, and original Python read-back compatibility is only guaranteed for projects without Tracks.
4. **Live** — Default landing view is **Live session home**. It shows full live feedback: transport state, tempo, bar-beat position/count-in, active Group/Scene/Pattern/Clip, pad hits/velocity, per-Track/Group and master meters with peak hold, loaded instrument/effects/loop per Track, mute/solo, recording state, audio-device/CPU/xrun health and connection state; streamed live from the native app with reconnecting/offline states and read-only from the web. Includes a **fullscreen low-chrome performance mode** with keyboard shortcuts/help overlay, and a **compact-density/UI-scale mode**.
5. **System & optional items** — Read-only **Health** telemetry lives in the status strip/popover: audio health, CPU/RAM/storage/temperature/uptime, connection/server info, plus static "manage via OS" guidance. No Power/SSH/Wi-Fi/SMB/Updates controls. **Stems** is an optional capability-gated contextual action in the Samples inspector/drawer (engine setup, progress/cancel, results). **VirtualJV** is optional/deferred, contextual sub-panel only when detected, not a main surface. Both hidden or disabled with a clear reason when unavailable.
6. **Access** — Loopback URL opens directly; LAN access is opt-in and shows a minimal monochrome token/pairing or password gate with wrong-token, expired-session, locked, offline and reconnecting states; server address/port/status appear in Health/status strip.
7. **Visual & IA** — Fresh **minimal monochrome** identity extracted from the attached monochrome UI example image(s); example authoritative for visual language, brief authoritative for IA/features/constraints. Free web information architecture with groups **Live** (default), **Tracks**, **Library** (Samples, Sample Kits, Chords, Projects), **Sounds** (Sounds, Synth, Synth Waves, Patch banks, LV2 Plugins), plus **Health** in status strip; collapsible rail + slim status strip. Canonical domain terms stay (Group, Pad, Sound, Pattern, Scene, Clip, Song, Track, Preset); map every new view/action back to the original tab and MK2/MK3 controls/workflows. Brand name "Machinista" fixed; minimal new monochrome mark/wordmark allowed.
8. **Offline & assets** — Offline-first: zero network/CDN requests in prototypes and app; system fonts or locally embedded licensed font; inline SVG icons; no third-party trademarks or personal assets; the visual seed is design reference only.
9. **Quality** — AA contrast, keyboard reachable, visible focus rings, ≥42 px targets in normal mode, reduced-motion support, visible status/progress/success/error/empty/disabled/confirm states, terse technical voice, no marketing filler.
10. **Scope separation** — No additional web panels beyond management + Tracks + live feedback + Health + LAN gate; no controller redesign; no review harness work.

## 3. Product context and vocabulary

Machinista is a native Linux music workstation driving Native Instruments Maschine MK2/MK3 controllers. The hardware controller is the primary instrument for live performance and production: pads, buttons, encoders, dual displays and LEDs drive Groups, Pads/Sounds, Patterns, Scenes, Song, Clips, transport, sampler, synth, effects, mixer, loops, recording and export. The web app is the companion surface accessed at a URL while Machinista is running: it manages content and Tracks and mirrors live session state read-only.

| Term | Meaning |
| --- | --- |
| **Controller** | Maschine MK2/MK3 hardware: pads, buttons, encoders, dual displays, LEDs. |
| **Group** | A 16-pad bank (A–H) with its patterns, routing and state. |
| **Pad** | One of 16 velocity/pressure pads in a Group. |
| **Sound** | A playable instrument: sampler zones, synth patch, LV2 instrument or audio loop. |
| **Preset** | A saved Sound or Group stored separately from the project. |
| **Pattern** | A repeating sequence of steps/events for one Group. |
| **Scene** | One pattern index (or empty) per Group. |
| **Song** | An ordered list of scenes. |
| **Clip** | An independent pattern instance placed on a timeline. |
| **Project** | The complete song, sounds, samples, patterns, scenes, arrangement, routing and settings. |
| **Track** | New first-class production lane layered on the Group model: one Track per Group lane (A–H); owns/exposes a name, instrument/Sound assignment, insert effects chain, audio-loop/sample source, level/mute/solo/routing, and pattern/arrangement reference; Groups remain the 16-pad banks/buses. |
| **Transport** | Play/stop/record state, tempo, position, count-in and clock state. |
| **Engine** | Real-time audio renderer and DSP graph. |
| **MK2 / MK3** | MK2: two 256×64 1-bit monochrome displays. MK3: two 480×272 colour displays. Designs are unchanged. |

## 4. Scope and hard boundaries

**In scope — redesign and implement for the product web app:**

- The product web app only: management views, Tracks workspace, Health, live session feedback and the fullscreen live performance view; the native server/API/auth/live stream behind it; the Tracks model and migration in the native product.

**Out of scope — keep unchanged and do not redesign:**

- MK2/MK3 controller screens, LED language, renderer, pixel/colour palettes, controller pixel typography and hardware flows. Reference gallery only.
- Dioxus review harness/dev pages (Dashboard, Manage, Probe, interim library proxy) and PocketBase review tooling.
- `machinista run` behaviour of opening no network listener: the opt-in `machinista serve`/web app remains the sole HTTP surface; any session bridge must respect the control-thread boundary.

**Explicitly keep out of the web app:**

- No web panels for step/pattern editing, event/pitch editing, clip/scene/song arrangement, mixer/routing operation, recording/monitoring, sample slicing/chop/bounce-to-pad, or audio export (WAV/AIFF/MP3/MIDI). Projects keeps project JSON/ZIP upload/download only.
- No Pi-system/admin controls: Power restart/shutdown, SSH toggle, Wi-Fi scan/connect/hotspot, SMB and OS/APT updater are excluded. Only read-only Health telemetry and static "manage via your OS" guidance may appear.
- Capability-gated hidden/disabled states are required wherever a feature depends on the running build/hardware profile (Synth, LV2, Patch banks, Stems, VirtualJV, read-only storage). Never show dead controls without a reason.

## 5. Visual design direction

- **Extract the visual language from the attached monochrome visual seed first**: polarity (dark or light), grey ramp, typography feel/scale, spacing/density, borders/radii/elevation, iconography and motion grammar. Produce an explicit **token sheet** in `SPEC/DESIGN.md` (CSS custom properties + token table). If a detail is missing from the seed, choose the most minimal monochrome option consistent with this brief and record the assumption.
- **Strictly monochrome**: no hue at all. Build hierarchy through contrast, type scale/weight, spacing, rules/borders, fills, shape, icons, labels, patterns and subtle motion. Never use colour as the only state cue — pair every state with text/icon/shape/pattern.
- **Feel**: calm, dense enough, instrument-grade, glanceable, low-distraction, ergonomic for live performance and production workflows. Not a marketing site: no hero, stock photos, decorative illustration, gradients, glassmorphism or filler copy.
- **Scalable / "can be scaled down"**:
  - Responsive from large desktop/LAN screens down to small browser windows, tablet and phone; no horizontal scroll at 375, 768, 1280 and 1920 px.
  - Explicit **compact density / UI scale control** (e.g. compact toggle and/or 80–150% scale) for live setups and small displays; controls remain usable and accessible.
- **Brand**: product name is fixed as **Machinista**. A minimal monochrome wordmark/simple mark consistent with the seed may be proposed; do not depend on the original `logo.png`.
- **Offline-first assets**: zero network/CDN requests at runtime. System fonts or a locally embedded font with a clear licence (licence/provenance recorded); inline SVG icons; locally drawn CSS/SVG graphics or simple bundled placeholders only. No third-party trademarks, no personal assets. Seed images are reference only — do not use them as UI content.
- **Voice**: terse, direct, technical, unhurried. Actionable errors and disabled-state reasons; no marketing filler or exclamation marks. Label mock/sample data clearly.
- **Accessibility**: AA contrast in the monochrome ramp, semantic landmarks, one `h1` per view, keyboard-reachable controls with visible focus rings, ≥42 px targets in normal mode, labelled audio preview controls, dialog semantics/focus management, status/alert live regions, `prefers-reduced-motion` support.
- **Motion**: subtle 150–250 ms ease-out; live simulation feels alive without flicker/thrash; reduced motion shows static states.

## 6. Information architecture

Persistent shell: collapsible navigation rail + slim status strip (always visible), optional secondary sub-navigation for grouped sections.

Primary navigation groups:

1. **Live** — default landing view (live visual feedback + live Track lanes).
2. **Tracks** — Track management (one Track per Group A–H).
3. **Library** — sub-sections: **Samples**, **Sample Kits**, **Chords**, **Projects**.
4. **Sounds** — sub-sections: **Sounds**, **Synth**, **Synth Waves**, **Patch banks**, **LV2 Plugins**.
5. **Health** — not a primary nav item; opened from the status strip as a compact read-only popover/panel.

Refine labels/structure slightly only if coverage is preserved; keep the five areas recognisable and map every new view back to the original WebUI tab and the relevant MK2/MK3 controls/workflows. Keep canonical domain terms unchanged.

Status strip shows: connection/session state, current project name and saved/dirty indicator, compact transport summary (state, tempo, position) when live, audio-health indicator, compact/scale control, fullscreen performance toggle and shortcut/help control.

## 7. Required views and features

Every view must show **populated, empty, loading, error, disabled (with reason) and confirm/destructive** states where relevant. Long-running actions need progress + status + cancel/close where applicable.

### 7.1 Live (default landing)

Live session home for a running Machinista session:

- Transport header: play/stop/paused/recording state, tempo, bar-beat position/tick position, count-in indicator, metronome state, clock/sync state.
- Current context: project name, active Group, active Scene, active Pattern/Clip/Song position, selected pad/Track.
- **Track lanes** (one per active Track/Group A–H): name + bound Group letter, loaded instrument/Sound name, effects chain summary (slot names + bypass states), loop/sample source, level/mute/solo state, live activity (pad hits with velocity/pressure, active steps/pattern playhead if useful), level meter with peak hold.
- Pad activity surface: 4×4 pad grid for the selected Group or active pads showing hits/velocity/recording state (read-only).
- Master meter with peak hold; recording armed/recording indicator; audio health summary (device, rate, buffer, CPU, xruns).
- Connection states: connecting, live/connected, reconnecting (with retry), offline/disconnected, no session/project, controller disconnected warning, server unreachable.
- **Fullscreen low-chrome performance mode**: large transport/position, scene/pattern, active Track meters and pad activity, loaded instrument/effects/loop per Track; management navigation hidden until exit; keyboard shortcut overlay; reduced-motion safe. Exposed from the status strip.
- Live updates are **read-only** from the web app (no transport/mix/edit controls in Live).

### 7.2 Tracks

First-class Tracks management, one Track per Group lane A–H:

- List/overview: name, bound Group (A–H), instrument/Sound, effects count, loop/sample source, level/mute/solo, live meter/activity summary.
- Create, rename, delete (confirm; state what happens to the bound Group/patterns; prevent or clearly handle duplicate Group binding).
- Edit Track:
  - binding to Group A–H (one Track per Group; handle occupied/conflict states);
  - instrument/Sound assignment: pick from Sounds/library or create/load a Sound; show current assignment and a "load on track" action with confirmation/status;
  - insert effects chain: ordered slot list with add (available native effects/LV2 when capability allows), remove, reorder, bypass; empty/error/disabled states and slot limits/constraints;
  - loop/sample source selector: assign/clear/replace an audio loop or sample from the library;
  - level, mute, solo, routing basics (keep music-making mixer operation on the controller);
  - pattern/arrangement reference display (read-only: current patterns/scene/song link).
- Show live state read-only alongside editing; simulated/native save/apply mutations with success/error feedback. No pattern/step/clip/arrangement editing.
- Empty, loading, error and unavailable-capability states.

### 7.3 Library > Samples

- Storage source selector (internal library, SD/USB-style volumes, writable/read-only states), current path + breadcrumbs.
- File/folder list or table: folder navigation, parent folder, reload, file size, folder counts; sample rows with preview and actions.
- Audio preview player: selected sample name, transport controls, "Sample data" note where appropriate.
- Upload WAV/MP3: drag-and-drop zone + file picker, multiple files, per-file progress, success/conversion/gain notices, per-file failure reasons, 1 GiB limit, existing files never overwritten.
- New folder dialog; Move dialog (destination storage/breadcrumbs/folders/confirm, existing items never replaced); Delete confirmation (permanent, contents warning, project references are not rewritten).
- Empty folder, loading, error (folder unreadable/read-only), disabled states while upload/busy.
- **Stems** optional capability-gated action in the sample inspector/detail: action/entry only when available (otherwise hidden or disabled with reason); drawer/dialog explaining split into Vocals/Drums/Bass/Other, local-only processing, limits (60 s / 64 MiB, memory), engine setup/install step if missing, progress, cancel, result folder/status, errors.

### 7.4 Library > Sample Kits

- Kit catalog/list with search, folder grouping, refresh, storage selector; saved Groups also appear.
- Kit editor: kit name, destination folder/storage, Save kit, Save copy, Download ZIP, Delete (confirm); unsaved-change indicator.
- Banks: add/rename/remove; bank tab strip.
- **4×4 pad grid**: 16 pads per bank, pad 1 at bottom-left matching the controller (document orientation), loaded/empty/selected/playing states, click to preview, drag pads to swap, drag audio files onto pads (fill successive pads; confirm replace occupied), pad detail: sample name, Choose sample, Clear pad, Attach preview, kit preview player, stop preview.
- Sample picker dialog: storage/folder navigation, select to place on selected pad, errors, empty/loading.
- Import flows: kit archive/ZIP/XPN, folder, Maschine `.mxgrp`/expansion folder, audio folder; drag/drop import zone, progress, per-file/per-kit errors, import details/limitations notes (WAV/AIFF/FLAC/MP3/OGG converted to PCM WAV; unsupported content skipped; missing samples reported), controller-loading hint (BROWSE → SAMPLE KITS; loading a bank replaces the selected Group, not patterns).
- Empty/read-only/error/disabled states.

### 7.5 Library > Chords

- Preset list with search/filter as useful, refresh, New preset, import.
- Import `.progression`/`.rpc`/`.json` (multiple), limits notes, status/errors, controller hint (Keyboard → Chord Mode CUSTOM → Preset; pad bank for next 16 chords; MIDI notes 0–127, 60 = middle C).
- Chord editor: preset name, transpose anchor (MIDI note), chord rows table (input key, chord name, MIDI note list, remove row), Add chord, Save, Cancel, validation/error states, delete confirm, limits (128 chords, 32 notes/chord, 1 MiB/file).
- Empty/loading/error/confirm states.

### 7.6 Library > Projects

- Saved projects list: name, current/loaded marker, saved timestamp, file id/version, download actions and delete.
- Download project ZIP (with samples/plugin state) and JSON only; note plugins are not included.
- Upload/import project: drag-and-drop/picker, ZIP up to 1 GiB or JSON up to 8 MiB, upload progress, creates a separate saved project and never replaces the currently open project; JSON imports require samples already on the machine; status/errors.
- Delete project confirm dialog: deleting the loaded project opens an empty project; stop playback/recording first note; recovery copy kept; samples not deleted.
- Empty/loading/error/disabled states.

### 7.7 Sounds > Sounds

- Controller context banner: selected Group/pad/Sound, availability/busy/playing/recording flags.
- List: filter by type (All, Multisample/Sampler, LV2 patches, Machinista Synth), search name/tag, folder filter + folder creation, grouped/folder list, cards with name, folder, kind, zone count, tags; read-only entries; actions Edit / Load on selected pad (confirm Group/pad replacement) / Delete (confirm); refresh.
- Create/edit sampler Sound:
  - name, folder, tags;
  - **zone editor**: SVG key/velocity map (MIDI key horizontal, velocity vertical, selectable zones, drag key-range edges), zone table (sample, root, key low/high, vel low/high, remove), Add samples picker dialog, Map between root notes, Extend to full keyboard, filename octave notation select (C3 = MIDI 60 controllers / C4 = MIDI 60 scientific), Roots from filenames, status;
  - selected zone detail: tuning, gain, pan, start/end frames, loop bounds/crossfade and other original zone parameters;
  - Sound-level: envelope (ADSR/AHD/ONESHOT), polyphony (1–64/LEGATO), release ms, plugin/effect strip list;
  - validation/error, save progress/status, Close/Cancel.
- Save current Sound / LV2 patch dialog: name, folder, tags, save patch + full plug-in strip/state, confirm/error states, note that pure LV2 Sound is not sampled.
- **Autosampler** panel/form: name, folder, tags; source LV2 current instrument / External MIDI instrument; MIDI output, MIDI channel, audio input; lowest/highest MIDI note, semitone interval, velocity layers, note length, tail, gap; Trim leading silence (−60 dB, keep 2 ms); estimate; Start/Cancel recording/Close; progress/status (current note/velocity/completed/total); limits (128 zones, 8 velocity layers, etc.); errors and clipped/silent notices; stop playback/recording warning.
- **Import SoundFont** dialog: upload `.sf2` (uncompressed, 512 MiB, 64 fonts), delete upload, font select, instrument select, Inspect instrument, compatibility review (summary, notes list, blockers, accept checkbox), name/folder/tags, Import native Sound, status/progress/errors, Close; limits (128 zones, 256 MiB decoded, 512 MiB storage).
- Empty/loading/error/disabled states; background job progress/success/error.

### 7.8 Sounds > Synth (Machinista Synth)

- Follows the selected Sound on the controller: context banner; empty state when no Machinista Synth Sound is selected (explain selecting/loading it on the controller or via Sounds).
- Preset bar: instrument slot selector, bank selector, patch selector, Load patch, Save Sound…; note edits are heard immediately and automation recording is done on the controller.
- Tabs/subtabs dynamic synth sections matching the 4-oscillator architecture (oscillators/waves, mixer/filter/envelopes/LFO/modulation/effects etc.); parameter controls: labelled knobs/sliders/selects/numeric exact inputs with units and disabled/inactive states; visual display panel (waveform/filter/amplitude canvas); chain/effects strip context (Chorus/Delay/Reverb inserts, own bypass/params); responsive grid down to 2 columns/mobile.
- Import waveforms shortcut/link; loading/error/unavailable states; Save Sound dialog (name/folder/tags); new/patch selection statuses.

### 7.9 Sounds > Synth Waves

- Explanation (32 original sources + user wavetables), cycle size select (whole file / 512–16384 samples), folder, tags, convert stereo WAV to mono checkbox, import upload/drag-drop, refresh.
- Waveform list with name/folder/tags/cycle info and edit/delete (confirm) actions; limits note (mono PCM 16/24/32-bit or 32-bit float WAV, 1–256 cycles, up to 32 MiB, long recordings must be trimmed first), upload status, empty/loading/error states.

### 7.10 Sounds > Patch banks

- Instrument/effect profile selector, bank/patch file import (`.syx`, `.fxb`, `.fxp`, `.dat`, `.json`), explanatory notes, list of imported banks/patches grouped by profile, delete bank confirm, status/error states, empty/loading, capability-gated profiles.
- Controller hint for selecting BANK/PATCH on the instrument's first parameter page.

### 7.11 Sounds > LV2 Plugins

- Target architecture/device info; upload & check bundle archive (ZIP/TAR.GZ/TGZ/TAR, up to 128 MiB) with progress and job states; refresh; search installed plug-ins by name/URI.
- Bundle cards: name, architecture, managed/existing, plugin count, status badge (OK / error reason), expandable plugin list (name, Instrument/Effect kind, URI), remove bundle with confirmation and guards/status text (in use by current project, not supported, waiting for application status, stop playback/recording to remove, plug-in browser refresh pending).
- Trust note; empty/loading/error; capability-gated hidden/disabled state.
- **VirtualJV (optional, deferred/capability-gated)** — only as a contextual sub-area if a VirtualJV profile is detected; otherwise documented as optional/deferred. If shown: current Sound plugin slot, bank/expansion, mode (Patch/Rhythm), patch, Apply to current Sound, status; ROM management upload/prepare/delete (user-supplied ROMs, noncommercial note, excluded from clean images), confirm/disabled states.

### 7.12 Health

Opened from the status strip (popover/panel; can expand to a full panel):

- Connection/server: address/port, session status, server reachability, last update time.
- Audio health: device, sample rate, buffer frames, callback count, xrun count, CPU/audio load meters.
- System telemetry: CPU cores, RAM, storage volumes (used/total/percent), temperature, uptime (best-effort; show "unavailable" gracefully), refresh cadence indicator.
- Static note only: "Manage power, SSH, Wi-Fi and system updates with your OS tools." No controls for Power/SSH/Wi-Fi/SMB/Updates.
- Empty/loading/error/unavailable states.

### 7.13 Global shell, access and shared states

- Navigation rail (collapsible, icon + label, active state, keyboard reachable) and status strip as described.
- **LAN opt-in auth gate**: loopback/local URL opens directly; LAN access presents a minimal monochrome token/pairing or password gate; states: idle, checking, wrong token, expired session, rate-limited/locked, offline/unreachable; after auth return to previous view. Explain in one line that local access needs no login and LAN access is opt-in.
- Capability-gated UI: hidden or disabled with clear reason for Synth/Waves/Patch banks/LV2/Stems/VirtualJV/read-only storage.
- Shared components: dialogs (confirm/destructive, form, picker), drawers, toasts/status messages, job progress bars, empty/error/loading blocks, buttons (primary/secondary/ghost/destructive), inputs/selects/checkboxes/switches, tabs/subtabs, tables, cards, chips/badges, meters, audio player, search fields, breadcrumbs.
- Keyboard shortcut overlay (Live performance mode and app-level shortcuts); focus restoration after dialogs.
- Footer/about: Machinista, GPL-3.0-or-later, version/prototype label.

### 7.14 Full final-version feature map (for the coverage matrix)

The plan/design must account for all final-version product features, including those not in the web app, tagged by status (`browser`, `browser-optional`, `controller-only`, `cli/native`, `deferred`, `excluded`), original WebUI tab where applicable, web view/state/dialog, and MK2/MK3 control or workflow mapping:

- **Browser management:** Samples, Sample Kits & Expansions (imports/previews/banks), Sounds (sampler zones, Save current Sound/LV2 patch, SoundFont import, Autosampler), Projects, Chords, Machinista Synth editor, Synth Waves, Patch banks, LV2 Plugins management; capability-gated Stems; optional/deferred VirtualJV; Health telemetry; LAN opt-in auth; Tracks management; Live feedback + performance mode.
- **Controller-only (unchanged design):** live MK2/MK3 displays/LEDs; Group/Pad/Scene selection, MUTE/SOLO; transport/tempo/count-in/metronome/position; BROWSE samples/presets/Sounds/Sample Kits/LV2 patches/kits; pad settings & sample assignment; STEP/pattern grid; EVENT/pitch editing, erase/undo/redo; real-time pattern recording; SCENE/SONG/CLIP arrangement; project save/autosave/recovery; sampler per-pad DSP (filter/drive/sample-rate/bit-depth/LFO/mod envelope/wheel); mixer/routing/sends/master; built-in 4-oscillator 32-voice synth and factory patches; native/live effects and Ducktor; automation playback; audio recording/monitoring; slicing/sample edit/chop/stretch/audio loops/bounce-to-pad; export WAV/AIFF/MP3/MIDI; LV2 host/plugin browser data; external MIDI keyboard and MIDI clock in/out; MK3 colour UI parity and MK1/Mikro/Plus/JAM controller support.
- **CLI/native:** `machinista` binary commands (run, play, devices, doctor, import/save project, import-sample, presets, serve, probe mk2/mk3/midi/audio), packaging/install/udev/user unit, XDG library/config.
- **Optional/feature-gated:** stem separation, VirtualJV add-on, LAN access, aarch64/Flatpak/Pi builds.
- **Deferred/excluded:** Pi image tooling/first-boot provisioning/SD partitioning, Samba, manual/PDF generation, release signing, APT-based updater, OS power/SSH/Wi-Fi/SMB/updater controls in the web app, desktop GUI, mobile app, Dioxus review harness.

## 8. Tracks model and schema evolution

- Add an additive top-level `tracks` collection to the project document/model: one Track per Group lane (A–H). A Track references/exposes: id, name, bound Group (A–H / group index), instrument/Sound assignment, ordered insert effects chain slots (with bypass state), audio-loop/sample source, level/mute/solo/routing basics, and pattern/arrangement reference (read-only in the web app).
- Existing `schema_version: 1` projects must still load; derive default Tracks in memory (e.g. one per Group) when absent.
- When Tracks are present, the schema may evolve beyond v1; bump/version the document as the plan decides. Original Python `validate_project` read-back compatibility is required only for projects that contain no Tracks (keep v1 output/read-back green for those). Record the decision and migration rules in a new ADR and test both paths.
- Typed lossless handling: preserve unknown fields at every depth; atomic save; validation mirrors existing project rules; controller/engine playback stays mapped through Groups/Pads so MK2/MK3 behavior and golden fixtures remain unchanged.
- Web app Track management actions (create/rename/delete, bind to Group A–H, assign/load Sound/instrument, effects slots, loop/sample source, level/mute/solo) go through the native control thread, never direct audio mutation; Live state is read-only.

## 9. Live feedback data contract requirements

The plan must define a live-feedback data contract between the running Machinista session and the web app (the prototype simulates it; native implementation supplies it):

- Session/project: connection status, project name, saved/dirty state, transport `{state stopped/playing/paused/recording, tempo, position ticks/bar-beat, count-in, metronome, clock/sync}`, active `{group, scene, pattern, clip, song/position}`, selected pad/Track.
- Tracks/pads: per Track/Group lane `{id, name, group, instrument/Sound, effects [{name, type, bypass}], loop/sample source, level, mute, solo, meter {peak, rms, hold}, activity}`, pad hit events `{group, pad, velocity, pressure, state}`, master meter, recording armed/recording state.
- Health/jobs: audio `{device, sample rate, buffer frames, callbacks, xruns, cpu load}`, system telemetry `{cpu cores, ram, storage volumes, temperature, uptime}` (best-effort), background jobs `{id, type, progress, state, message}`.
- Suggested update rates: transport/position/meters ~20–30 Hz (or smooth equivalent), pad events immediate, health 1–2 s, jobs on change.
- Suggested transport: SSE or WebSocket (or documented polling fallback) with reconnect/backoff, last-update timestamps, offline/stale states; token/auth handling; explicitly read-only for the Live view.
- Document the proposed contract in the plan/architecture docs; implement it in phase 2 with tests.

## 10. Deliverables in this repository (not an external single-file prototype)

### Prototype phase (add-feature phase 1, then `prototype` skill)

- Standalone offline HTML prototype(s) in `SPEC/html/` per repo prototype rules, covering every view/state/dialog in section 7, with realistic mock data consistent across views, stable kebab-case `id`s and rows in `SPEC/DESIGN.md` section 3. Use locally built Tailwind/CSS/assets (`SPEC/assets/`) — no CDN, external fonts, network or backend/fetch; `SPEC/mockups/` holds the visual seed (never served).
- Interactive prototype behaviour: hash-routed or tabbed views, working tabs/dialogs/state toggles, clearly marked prototype-only controls for populated/empty/loading/error/disabled/confirm states, capability flags (Synth, LV2, Patch banks, Stems, VirtualJV, storage read-only), session states (connecting/live/reconnecting/offline/no controller), recording state, LAN auth gate demo, compact/scale toggle, fullscreen Live mode, reduced-motion preview. Actions must give simulated feedback or show a disabled reason — no dead buttons.
- Simulated live loop in local JS: transport position/tick, count-in/metronome pulse, pad hits/velocity, pad-grid flashes, meters with falloff/peak hold, Track activity, recording indicator, occasional health numbers; paused when not on Live or under reduced motion; no real audio required (labelled simulated previews acceptable).
- Visual review with `npm run prototype` / `npm run shots` and the design check as the `prototype` skill requires; record accepted deviations in `SPEC/DESIGN.md` section 8. Reference-only controller gallery (current MK2 256×64 1-bit dual displays, MK3 480×272 colour dual displays, core screens/workspaces/controls) using attached controller reference images or faithful text/control inventory — clearly labelled unchanged, no redesign.
- Extract and document the visual token sheet in `SPEC/DESIGN.md` (grey ramp, polarity/contrast notes, typography stack/scale, spacing, radii/borders/elevation, iconography, motion), replacing the old dark-studio web palette rules for the product web app with recorded reasons; keep the harness/controller sections intact and scoped as agreed.

### Implement phase (phase 2, `implement` skill)

- Native Rust implementation: `crates/machinista-core` typed Tracks model/schema validation/migration/round-trip tests and unknown-field preservation; `crates/machinista-app`/control-thread wiring to the web app and live-session bridge; `crates/machinista-web` (and supporting crates) serving the new monochrome web app, management write APIs for all in-scope features, Track management, live feedback stream, Health telemetry, capability gating, LAN opt-in auth/token gate, loopback default, security/path validation, and preserving the control-thread/audio boundary; keep `run` listener-free.
- Update/replace the interim read-only library page (`SPEC/html/library.html`, `crates/machinista-web` page) with the new web app design as ticketed. Update fixtures, dev-stack wiring, browser checks/e2e and route/integration/unit tests as needed; implementation copies prototype classes/ids per workflow.
- Documentation artifacts: `SPEC/DESIGN.md` token sheet + components; `CONTEXT.md` vocabulary (including Track) + changelog; new ADRs (superseding ADR 0015 for web app design, Tracks schema evolution, live/auth architecture); plan with the full feature → view coverage matrix (section 7.14); proposed/implemented live data contract; Tracks model summary; reference-only controller gallery and assumptions.
- Tests/acceptance: unit/integration/route tests, browser checks, project v1/migration/read-back tests, lane/controller-regression tests, no-network prototype verification, accessibility/responsive checks, and the repo's normal gates.

### Acceptance checklist / definition of done

- [ ] Plan, tickets, DESIGN.md, CONTEXT.md and ADRs record the new web design, Tracks model, live contract, auth/LAN, and supersession of ADR 0015; locked decisions from section 2 are honoured.
- [ ] Strictly monochrome visual language extracted from the developer's visual seed into documented tokens; no hue in any state; hierarchy/state never relies on colour alone; seed content/brand/nav/assets not copied.
- [ ] All in-scope views/features/states present: Live default + fullscreen performance mode + compact/scale; Tracks management (one per Group A–H, instrument/effects/loop/level/mute/solo, read-only live); Library (Samples + contextual Stems, Sample Kits, Chords, Projects); Sounds (Sounds/zones/SoundFont/Autosampler, Synth, Synth Waves, Patch banks, LV2 Plugins + optional/deferred VirtualJV contextual); Health read-only telemetry; LAN opt-in auth gate; capability-gated states.
- [ ] No out-of-scope UI: no Power/SSH/Wi-Fi/SMB/Updates controls; no controller redesign; no review harness changes; no pattern/arrangement/mixer/recording/slicing/audio-export panels.
- [ ] Prototype opens offline with zero network/CDN/webfont requests; all views/content/controls reachable; simulated live loop present and reduced-motion safe; prototype-only controls visually distinct.
- [ ] Responsive without horizontal scroll at 375, 768, 1280, 1920; compact/scale mode works; keyboard accessible; visible focus rings; AA contrast; ≥42 px targets normal mode; reduced motion; labelled audio previews; focus management.
- [ ] First-class Tracks: additive top-level `tracks`, one per Group A–H, schema evolution beyond v1 when Tracks present, existing v1 projects load/migrate, original Python read-back green only for projects without Tracks, unknown fields preserved, controller playback unchanged.
- [ ] Live feedback contract implemented/documented with read-only Live state, reconnect/offline states, auth/token handling, loopback default, LAN opt-in; `run` opens no listener; writes go through control thread; browser server never mutates audio thread directly.
- [ ] Brand "Machinista" with minimal monochrome wordmark/mark; terse technical copy; mock/sample data labelled; GPL-3.0-or-later/provenance respected.

### What not to do

- Do not redesign or claim to improve MK2/MK3 controller screens, LEDs, palettes or pixel fonts; do not alter controller golden fixtures/pixel-port contract.
- Do not copy the visual seed's brand, text, layout or assets; do not add colour, gradients, glass effects, marketing hero sections, stock imagery or fake product claims.
- Do not add excluded system controls or out-of-scope web editing panels.
- Do not use external network resources, CDNs, webfonts or personal/third-party trademarks in prototypes or app.
- Do not modify the read-only original checkout at `/home/riban/Apps/machinista`.
- Do not implement code or HTML during `add-feature`; do not skip the prototype phase or the grill interview for the open implementation choices.

## 11. Suggested mock data (keep consistent across all views)

- Project **"Night Drive"**, 120 BPM, 4/4, saved; Groups A–H with Tracks such as A "Drums" (808 Kit, loop "Drum Loop 120", effects: Compressor, EQ), B "Bass" (Sub Bass + Filter/Amp), C "Keys" (Warm Pad + Chorus/Delay/Reverb), D "Lead" (Machinista Synth, patch "Spectral Glass"), E–H empty or spare tracks.
- Sounds: Warm Pad, Deep Keys, Sub Bass, 808 Kit, Spectral Glass; presets/folders/tags; samples Kick-808-A.wav, Snare-909-B.wav, Loop-Groove-120.mp3; Sample Kit "Warehouse Kit"; Chord preset "Neo Soul 7ths"; LV2 bundles (plausible names/URIs); Synth waves; patch banks.
- Clearly mark mock/sample entries as sample data where the original UI did.
