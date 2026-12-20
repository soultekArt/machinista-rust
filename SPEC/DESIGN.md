# DESIGN.md

Rules for look and feel, and the contract between prototype and implementation.
Section 2 is the project default; a new project reconciles its own brief here during `init-app`.
Later changes go through a review loop, never silently. This project is **Machinista Rust**, a
native Linux rewrite. The Dioxus review harness is development tooling, not the product (ADR 0010).

## 1. Project identity

- Product name: **Machinista**; binary name `machinista`; repository/tree name `machinista-rust`.
- One-line purpose: a controller-first Linux rewrite of Machinista that keeps the Maschine MK2/MK3
  workflow, the existing project files and the music-making surface, with no Python or C++ runtime.
- Audience: Maschine MK2/MK3 owners on mainstream Linux desktops (x86_64/aarch64, glibc 2.35+), and
  developers validating the hardware protocol.
- Surfaces: the **controller displays** (MK2 256x64 mono, MK3 480x272 colour) and the **CLI probe**
  are the MVP product. The **review web app** (`/`, `/manage`, `/library`, `/probe`, Dioxus) is
  the development/review surface; its shared `app-nav` reaches Dashboard, Manage, Library and
  Probe. The raw `SPEC/html/probe.html` is the probe-console prototype. The **read-only browser
  library** (`SPEC/html/library.html`, served by `machinista serve`) is the Milestone 2 browser
  surface, wrapped at `/library` in the review app by the same-origin native proxy; the editable
  browser page is a later milestone.
- Licence: GPL-3.0-or-later (ADR 0011). The template's MIT notice stays in third-party notices.
- No desktop GUI. The controller is the instrument; the browser page is the detailed editor later.

## 2. Visual tokens and theme

Two systems, deliberately separate: the controller pixels are hardware, the review/browser surfaces
are desktop web.

### Controller displays

**MK2 — 1-bit mono, two 256x64 screens.**

- One bit per pixel, row-major, MSB-first. No grey, no anti-aliasing, no colour, no gradients.
- A 1px frame, 1px rules, a 5x7/7x7 bitmap face and uppercase labels. Selection is inverted
  (filled bar, dark glyphs), never a colour change.
- Content: a title row, tempo/position, tab strip, parameter labels and values, list rows, tiles,
  waveform and meters. Meters are filled bars with held peak lines.
- Test card: `MACHINISTA RUST` / `MK2 OK`, a checkerboard, and LEFT/RIGHT labels. Brightness and
  contrast are hardware registers (`0xf8`/`0xf9`), not design values.

**MK3 — RGB565, two 480x272 screens, `current` palette.**

| Role | Hex | Use |
| --- | --- | --- |
| Canvas | `#11161e` | screen background |
| Panel | `#202b3a` | raised blocks, rows, wells |
| Line | `#344151` | rules, separators, frame |
| Text | `#f1f4f7` | titles, values |
| Muted | `#a7b2c0` | labels, units, secondary text |
| Accent | `#ff8000` | selection, focus, the active control, warnings |
| Position | `#00dcff` | playhead, position, rate/scroll parameters |
| Envelope | `#bc63ff` | attack/decay/sustain/release, pitch, modulation |
| Filter | `#ffda00` | cutoff, resonance, filter/keytrack |
| Level | `#25ee77` | gain, meters, CPU/RAM, healthy levels |
| Error | `#ff304f` | destructive states, clipping, failures |

- Roles are semantic and always accompanied by a text label; colour is never the only cue.
- Rounded 3-4px only inside the colour UI (selection bars, tiles); the screen edge stays square.
- Meters grow upward; peaks are separate lines. No shadows, no glass, no bitmaps scaled by the GPU.
- The original app defaults to its `original` scheme; this project's approved default is `current`
  (the "Classic" scheme), as chosen at init on 2026-12-06.

### Review dashboard and the later browser page

The dashboard keeps the original web UI's dark studio feel; the browser page milestone extends it.

| Token | Hex | Use |
| --- | --- | --- |
| Canvas | `#171513` | page background |
| Surface | `#24201d` | cards, panels, controls |
| Line | `#48403a` | borders and dividers |
| Text | `#f4f0ec` | body and headings |
| Muted | `#b7aaa0` | metadata, labels, captions |
| Accent | `#ff9b45` | links, focus ring, primary action, active tab |
| Ink | `#26190e` | text on the accent fill |
| Danger | `#ffb6a5` | errors and destructive actions |
| Success | `#25ee77` (borrowed from MK3) | completed checks, "ready" status |

Rules: the accent is the interaction signal and appears at most once per visual group; danger is
reserved for failures; no off-palette colours. Buttons and inputs are at least 42px high, 1px
`Line` border, 8px radius; cards and wells 10-12px. The future browser page uses a 1400px content
column plus a 270px sidebar, collapsing to one column below 950px.

### Typography

- Controller: the original bitmap faces, ported as `fontdue`/`ab_glyph` glyph data. Uppercase
  labels; tabular numbers for tempo, position, levels and event values.
- Review dashboard: `system-ui, -apple-system, "Segoe UI", sans-serif` for body and headings;
  `ui-monospace, "JetBrains Mono", monospace` for the probe event log, ids, byte offsets and
  command output. No webfont dependency.
- Scale: dashboard `h1` 32px, section `h2` 20-24px, body 15px, metadata 12-13px, event log 12px.
  Controller sizes come from the original renderers and are fixed per screen.

### Spacing, shape and motion

- Spacing scale 4/8/12/16/24/32. One content column; sections use `24-32px` gaps.
- Square pixels on the controller; rounded web controls; no soft shadows on controller screens.
- Motion on the dashboard is 150-250ms ease-out for hover/focus and state changes. The controller
  uses only the animations the UI needs (marquee, meter decay, boot splash); no decorative motion.
- Reduced motion in the dashboard draws static states and removes transitions. Hardware animation
  is controlled by the original frame timings and the controller's refresh policy.

### Voice

- Direct, technical, unhurried. "MK2 OK", "NO CONTROLLER", "PERMISSION DENIED: install the udev
  rule", "PAD 01: 96". No marketing filler, no exclamation marks.
- The probe log is terse and precise: one event per row, fields in a fixed order.

### Anti-patterns

- No grey or anti-aliased text on MK2; no colour on MK2.
- No gradients, glassmorphism or drop shadows on either controller screen.
- No fake product UI in the review dashboard; it is a status/checklist surface.
- No marketing hero, stock imagery or three-feature grid in the probe console.
- No colour-only status; every role colour is paired with a label or icon.
- No autoplay audio or video.

## 3. Components

Each component has a prototype id, a `data-proto` value where a Dioxus twin exists, and a Rust
location. The **probe console, the read-only library page and the MK2 controller core gallery are
prototype-only**: their ids map to native modules instead of RSX. That is the recorded adaptation
of WORKFLOW rule 4; comments still join on the id.

### Review dashboard (`SPEC/html/home.html` -> Dioxus)

| Prototype id | `data-proto` | Rust location |
| --- | --- | --- |
| `app-header` | `layout.header` | `crates/web/src/layout.rs` |
| `app-nav` | `layout.nav` | `crates/web/src/layout.rs` |
| `main-content` | `layout.main` | `crates/web/src/layout.rs` |
| `home-overview` | `home.overview` | `crates/web/src/pages/home.rs` |
| `home-title` | (inside `home.overview`, the one `h1`) | `crates/web/src/pages/home.rs` |
| `home-mk2-left`, `home-mk2-right` | (inside `home.overview`, the hero displays) | `crates/web/src/pages/home.rs` |
| `home-roadmap` | `home.roadmap` | `crates/web/src/pages/home.rs` |
| `home-checklist` | `home.checklist` | `crates/web/src/pages/home.rs` |
| `home-prototypes` | `home.prototypes` | `crates/web/src/pages/home.rs` |
| `home-review-loop` | `home.review-loop` | `crates/web/src/pages/home.rs` |
| `home-footer` | `layout.footer` | `crates/web/src/layout.rs` |
| `manage-page` | `manage.page` | `crates/web/src/pages/manage.rs` (template-owned) |
| `manage-login`, `manage-setup`, `manage-editor` | `manage.login`, `manage.setup`, `manage.editor` | `crates/web/src/pages/manage.rs` (template-owned) |
| `manage-pages` | `manage.pages` | `crates/web/src/pages/manage.rs` (template-owned) |

### Probe console (`SPEC/html/probe.html` -> native)

| Prototype id | `data-proto` | Rust location |
| --- | --- | --- |
| `probe` | `probe.root` | `crates/machinista-app/src/probe/mod.rs` |
| `probe-overview` | (inside `probe`, the hero) | `crates/machinista-app/src/probe/mod.rs` |
| `probe-title` | (inside `probe.overview`, the one `h1`) | `crates/machinista-app/src/probe/mod.rs` |
| `probe-status` | `probe.status` | `crates/machinista-controller/src/session.rs` |
| `probe-help` | `probe.help` | `crates/machinista-app/src/probe/mod.rs` |
| `probe-commands` | (inside `probe`, holds `probe-help`) | `crates/machinista-app/src/probe/mod.rs` |
| `probe-footer` | `probe.footer` | `crates/machinista-app/src/probe/mod.rs` |
| `probe-mk2` | `probe.mk2` | `crates/machinista-app/src/probe/mk2.rs` |
| `probe-mk2-left` | `probe.mk2.left` | `crates/machinista-controller/src/mk2/display.rs` |
| `probe-mk2-right` | `probe.mk2.right` | `crates/machinista-controller/src/mk2/display.rs` |
| `probe-mk2-events` | `probe.mk2.events` | `crates/machinista-controller/src/mk2/input.rs` |
| `probe-mk2-leds` | `probe.mk2.leds` | `crates/machinista-controller/src/mk2/leds.rs` |
| `probe-mk2-error` | `probe.mk2.error` | `crates/machinista-controller/src/mk2/open.rs` |
| `probe-mk2-settings` | `probe.mk2.settings` | `crates/machinista-controller/src/mk2/settings.rs` |
| `probe-mk3` | `probe.mk3` | `crates/machinista-app/src/probe/mk3.rs` |
| `probe-mk3-left` | `probe.mk3.left` | `crates/machinista-controller/src/mk3/display.rs` |
| `probe-mk3-right` | `probe.mk3.right` | `crates/machinista-controller/src/mk3/display.rs` |
| `probe-mk3-events` | `probe.mk3.events` | `crates/machinista-controller/src/mk3/input.rs` |
| `probe-mk3-leds` | `probe.mk3.leds` | `crates/machinista-controller/src/mk3/leds.rs` |
| `probe-mk3-palette` | `probe.mk3.palette` | `crates/machinista-controller/src/mk3/theme.rs` |

### Read-only library page (`SPEC/html/library.html` -> native)

The read-only library page is prototype-only like the probe console: each id maps to the native
web module in `crates/machinista-web` rather than a Dioxus RSX component. Comments still join on
the id.

| Prototype id | `data-proto` | Rust location |
| --- | --- | --- |
| `library` | `library.root` | `crates/machinista-web/src/page.rs` |
| `library-header` | `library.header` | `crates/machinista-web/src/page.rs` |
| `library-title` | (inside `library-header`, the one `h1`) | `crates/machinista-web/src/page.rs` |
| `main-content` | `library.main` | `crates/machinista-web/src/page.rs` |
| `library-status` | `library.status` | `crates/machinista-web/src/page.rs` |
| `library-tabs` | `library.tabs` | `crates/machinista-web/src/page.rs` |
| `library-samples` | `library.samples` | `crates/machinista-web/src/page.rs` |
| `library-projects` | `library.projects` | `crates/machinista-web/src/page.rs` |
| `library-presets` | `library.presets` | `crates/machinista-web/src/page.rs` |
| `library-footer` | `library.footer` | `crates/machinista-web/src/page.rs` |

### MK2 controller core (`SPEC/html/controller.html` -> native)

The controller-core gallery is prototype-only like the probe console. Every screen card is a pair
of 256x64 frames from the original Fokus V2 MK2 renderer copied into
`SPEC/assets/controller/`; the page's tables are the flow, input and LED contract. The ids map to
the implemented controller session/screen modules (`crates/machinista-app/src/controller/` and
`crates/machinista-controller/src/mk2/screens.rs`); comments still join on the id.

| Prototype id | `data-proto` | Rust location |
| --- | --- | --- |
| `controller`, `controller-overview`, `controller-title`, `controller-status`, `controller-footer` | `controller.root`, `controller.overview`, (inside `controller-overview`, the one `h1`), `controller.status`, `controller.footer` | `crates/machinista-app/src/controller/session.rs` |
| `controller-scope` | `controller.scope` | `crates/machinista-app/src/controller/state.rs`, `persist.rs` |
| `controller-screens`, `controller-screens-play`, `controller-screens-library`, `controller-screens-pattern`, `controller-screens-save` | `controller.screens`, `controller.screens.play`, `controller.screens.library`, `controller.screens.pattern`, `controller.screens.save` | `crates/machinista-controller/src/mk2/screens.rs` |
| `controller-screen-status`, `controller-screen-groups`, `controller-screen-pads`, `controller-screen-scenes`, `controller-screen-patterns`, `controller-screen-song`, `controller-screen-clip` | `controller.screen.status`, `controller.screen.groups`, `controller.screen.pads`, `controller.screen.scenes`, `controller.screen.patterns`, `controller.screen.song`, `controller.screen.clip` | `crates/machinista-controller/src/mk2/screens.rs` |
| `controller-screen-browse-samples`, `controller-screen-browse-empty`, `controller-screen-browse-error`, `controller-screen-browse-presets`, `controller-screen-browse-presets-empty`, `controller-screen-pad-settings` | `controller.screen.browse-samples`, `controller.screen.browse-empty`, `controller.screen.browse-error`, `controller.screen.browse-presets`, `controller.screen.browse-presets-empty`, `controller.screen.pad-settings` | `crates/machinista-controller/src/mk2/screens.rs` |
| `controller-screen-step`, `controller-screen-recording`, `controller-screen-pattern-grid`, `controller-screen-event` | `controller.screen.step`, `controller.screen.recording`, `controller.screen.pattern-grid`, `controller.screen.event` | `crates/machinista-controller/src/mk2/screens.rs` |
| `controller-screen-save-saved`, `controller-screen-save-error`, `controller-screen-save-confirm` | `controller.screen.save-saved`, `controller.screen.save-error`, `controller.screen.save-confirm` | `crates/machinista-controller/src/mk2/screens.rs` |
| `controller-flow`, `controller-rules` | `controller.flow`, `controller.rules` | `crates/machinista-app/src/controller/state.rs` |
| `controller-controls` | `controller.controls` | `crates/machinista-controller/src/mk2/input.rs` |
| `controller-leds` | `controller.leds` | `crates/machinista-controller/src/mk2/leds.rs`, `crates/machinista-app/src/controller/leds.rs` |

Component rules:

- The library page is **read-only**: Samples (source/folder browse, preview, download), Projects
  (list + JSON download) and Presets (list + JSON download). It has no upload, folder create,
  move, delete, LV2, synth, stems or chords controls.
- Its dark studio tokens, typography and controls follow the review/browser tokens above.
- Populated, empty, loading and error states each have a text status; sample rows are labelled in
  the prototype. Controls are at least 42px high; tabs are keyboard reachable; every role colour
  has a text label.
- The review app's shared top menu is `#app-nav` (`data-proto="layout.nav"`): Dashboard `/`,
  Manage `/manage`, Library `/library` and Probe `/probe`. It appears on all four preview pages;
  the current page carries `aria-current="page"` and active text/line styling. Manage keeps the
  sign-out form for a signed-in editor; the home action points at `/probe`. The raw probe and
  native library prototypes keep their own markup as the visual source: `/probe` replaces the
  probe's own fixed header with the shared bar, and `/library` injects the same bar above the
  native library content through the preview-only same-origin proxy. Production keeps only the
  existing dashboard/manage routes and omits the preview-only menu entries.
- The review dashboard is a status surface: an identity block, a roadmap list, the MK2 acceptance
  checklist and links to the raw prototypes. It is not the product's home page.
- Probe sections are labelled `MK2` and `MK3`; each shows both screens, the event log, the LED
  legend/palette and the permission/error state. The screens are shown at 2x with
  `image-rendering: pixelated` for review; the real buffers are 256x64 and 480x272.
- The event log has fixed columns: time, kind, control, value. The LED legend names every light;
  it does not expose raw report bytes.
- Buttons on the dashboard follow the web tokens above; the probe console is read-only documentation
  and uses no interactive controls beyond page scrolling.
- `/manage` is template-owned and keeps its current lifecycle; this run registers six dashboard text
  fields for it: eyebrow, title, lead, roadmap heading, checklist heading and surfaces heading.

## 4. Prototype rules

- One file per view: `SPEC/html/home.html` (review dashboard), `SPEC/html/probe.html` (controller
  probe), `SPEC/html/library.html` (read-only browser library) and `SPEC/html/controller.html`
  (MK2 controller core screen and flow spec). The old Soultek views are history, not part of this
  app.
- Standalone: the stylesheet at `/static/tailwind.css` (the Tailwind v4 build) and `/static/*`
  assets served from `SPEC/assets/`. No htmx, no browser CDN, no network fonts.
- The probe page is static: it does not connect to hardware. It shows the exact test card, event
  shapes and error copy the native probe produces.
- The library prototype uses labelled sample data and no backend; the native page renders the same
  class strings and `SPEC/assets` files through `crates/machinista-web` with no second HTML copy.
- Shared files are served at `/static/*`; Dioxus owns `/assets` (its wasm bundle). The native
  library server embeds the files it needs from `SPEC/assets` and serves them at `/static/*`.
- The review app serves `/probe` from `SPEC/html/probe.html` and `/library` by proxying the
  native read-only server; both inject the same shared `app-header`/`app-nav` chrome, never a
  second copy of the page body. `/__preview/prototype/<view>` stays raw for the Prototype view.
- Every commentable element has a stable `id` from section 3. kebab-case, never reused, renamed only
  with this table.
- The dashboard prototype and the Dioxus page use the same class strings and tokens. The probe
  prototype is the visual spec for native drawing and `library.html` for the native server; there
  is no second HTML copy.
- Reference images live in `SPEC/mockups/` (never served) or `SPEC/assets/` (served). No hotlinks.

## 5. Accessibility and responsiveness

- Review dashboard: landmarks (`header`, `main`, `footer`), one `h1`, keyboard-reachable links,
  visible focus rings, AA contrast. Verify at 375, 768 and 1280; no horizontal scroll.
- Probe prototype: each screen is an image-like block with a caption and an `aria-label`; the event
  log is a real list/table with text, never colour-only. The page scrolls at 320px and up.
- Library page: landmarks, one `h1`, keyboard reachable tabs/links/audio preview, visible focus
  rings, AA contrast, status messages with `role="status"`/`alert`. Verify at 375, 768 and 1280;
  no horizontal scroll.
- Controller core page: landmarks, one `h1`, every 256x64 screen pair has descriptive `alt` text,
  flow/input/LED tables wrap or scroll inside their cards and never widen the page at 375, 768 and
  1280. The frames are exact renderer captures (3x nearest-neighbor assets for the 256x64 logical
  buffers, not HTML-drawn screens); the page marks later DSP milestone screens as outside this
  prototype.
- Controller: MK2 is maximal 1-bit contrast; MK3 text is `Text` on `Canvas`/`Panel` and every role
  colour is paired with a label. No icon-only status.
- Hardware affordances: the controller's buttons, encoders, pads and strip are the primary input;
  the probe logs every event once and never depends on timing to be understandable.

## 6. Interaction rules

- The product is the `machinista` binary. Commands: `run [--project FILE]`,
  `devices`, `doctor`, `import-project`, `save-project`, `import-sample`, `presets`,
  `play FILE [--seconds N] [--offline OUT.wav]`, `serve [--bind 127.0.0.1] [--port 8080]`,
  `probe mk2 --info|--displays|--controls|--leds|--soak`, `probe mk3 --info|--frames`,
  `probe midi`, `probe audio`. Exit codes: 0 success, 1 user/config, 2 device, 3 audio, 4 internal.
- No desktop GUI and no root daemon. Config is TOML under XDG directories; logs
  under `$XDG_STATE_HOME/machinista/logs/`; the library root is `$XDG_DATA_HOME/machinista`
  (`--root` or `[library] root` overrides it).
- Hotplug retries; a missing controller is a normal state with an actionable message. Ctrl-C stops
  display/output threads and closes the device.
- Review harness: `/`, `/manage`, `/library` and `/probe` are the four preview app pages reached
  from the shared top menu; Library proxies GET/HEAD to native `machinista serve`, Probe serves
  the static probe spec with the shared bar. The Prototype toggle and Inspect sidebar stay
  template-owned; comments are stored in PocketBase; `/manage` keeps its setup/login/editor
  lifecycle.
- `run` opens no network listener. `machinista serve` is the sole opt-in HTTP listener for the
  read-only library (ADR 0012): loopback bind only in Milestone 2, no upload/edit/delete routes;
  LAN access and `X-Machinista-Token` authentication arrive with the Milestone 4 editable page.
- Loading, empty, permission, missing-sample and disconnected states are part of the probe and
  library page designs.

## 7. Initialisation decisions

| Question | Decision |
| --- | --- |
| Scope of this run | Phase 0 + Milestone 0: workspace, MK2 probe, MK3 protocol, MIDI notes, hotplug, fixtures, udev/docs. No audio, song model, LV2 or browser page. |
| Product shape | One native binary, focused threads, no Python/C++/Node runtime (ADR 0010). |
| Review harness | Dioxus/PocketBase stays as development tooling; the product does not depend on it. |
| Controller palette | MK3 `current` scheme (`#11161e`...`#ff304f`); MK2 is 1-bit mono. |
| Web palette | Original Machinista web UI: `#171513` canvas, `#ff9b45` accent, system-ui. |
| Typography | Original bitmap faces on the controller; system-ui plus ui-monospace on the dashboard. |
| References | Original checkout (web UI, MK3 theme/display, MK2 hardware map/tests, floorplan) plus external Maschine hardware/NI UI references for feel. External references are gathered at prototype time; no asset is committed unless its licence allows it. No new mockups required. |
| Hardware targets | MK2 `17cc:1140` validated; MK3 `17cc:1600`/`17cc:1820` code-complete and golden-tested, hardware deferred. |
| Licence | GPL-3.0-or-later; template MIT notice kept (ADR 0011). |
| UI stack | Dioxus for the review harness; GPUI rejected on 2026-12-06. No desktop GUI. |
| Packaging | Not this run; later AppImage/deb/rpm first, Flatpak later, x86_64/aarch64 glibc 2.35+. |

## 8. Accepted deviations from design-taste-frontend

The skill's checker describes its own marketing-page template. This project is a hardware probe and
a developer dashboard, so these rules are knowingly not met; each reason is recorded rather than
silenced.

| Check | Why it is not met |
| --- | --- |
| `container-edges`, `one-section`, `section-height`, `section-air` | The probe console is a technical spec sheet with two hardware sections and a log, not a landing page with full-screen sections. The dashboard is a status list. |
| `moment-none`, `cta`, `copy-headline`, `copy-fact`, `no-visual` | There is no marketing moment, call to action, claim or hero image. The visual is the controller test card; the copy is protocol/status text. |
| `text-only` (if reported) | The probe page is intentionally text, pixel buffers and tables; adding decorative imagery would misrepresent the hardware. |
| `off-grid`, `flush`, `empty-area` (if reported) | The dashboard uses a compact status grid; any residual air around a short checklist is deliberate. Fix only if it causes horizontal scroll or hides content. |
| `tap-size` on the probe | The probe page is read-only documentation; the native controls are hardware buttons, not DOM targets. The dashboard's links keep 44px targets. |
| `placeholder` | The probe shows sample event rows and the sample test card by design; they are labelled as sample data. |
| `text-contrast` on MK2 | MK2 is 1-bit by hardware; there is no grey to tune. MK3 contrast is checked against the palette table. |
| `effects-fit`, `gl-fallback` | There are no shaders or GL effects in this project's prototypes. |
| `forms` | The probe has no forms; `/manage` is template-owned and its forms keep the template rules. |
| `no-visual`, `card-visual` on the dashboard and the probe tables | These surfaces are status and protocol tables, not marketing feature sections. The visuals are the controller test cards in the hero, the MK3 displays and the terminal/protocol images; adding decorative pictures to every roadmap or checklist card would misrepresent the hardware. |
| `photo-upscale` on the MK2 test cards | The 256x64 buffers are shown at roughly 2x with `image-rendering: pixelated`; that is the only legible review scale for a 1-bit display. The real buffer stays 256x64. |
| `empty-area` on the dashboard hero, footer and review section | The split hero and the one-screen close deliberately leave air around a short status block; the sections still sit on the 900px grid. The dashboard is not a marketing page with full-bleed pictures. |
| `product-shown` on the probe hero | The probe's product is the controller display output and its protocol; there is no physical product photograph. The MK2 test cards are the product surface, and the page shows them at full size. |
| `container-edges`, `row-lines` residuals inside cards | Text inside the review cards (the card header, the palette row, the event log) is measured as if it were a page line; the cards themselves start and end on the container lines. |
| `off-grid` on the status chips | A chip's text is inset by its own padding; the chip box ends on the row's right line. |
| `moment-none` on both pages | A developer dashboard carries no dealt marketing moment. The hero entrance, the hover layer and the pixel-display visuals are the page's motion. |
| `nav-current`, `nav-family`, `hover` WARNs | Since plan 0162 the dashboard carries the shared four-page app menu (`#app-nav`) with an `aria-current="page"` marker; the residual `nav-family` WARN is the brand wordmark's larger type beside the menu links, and the logo's hover is a quiet opacity change. |
| `copy-headings`, `copy-length` WARNs | Phase and card headings are deliberately terse names ("Prove the MK2", "Read the controls"); the dashboard carries more words a screen than a marketing page because it is a status list. |
| `visual-empty`, `visual-caption` WARNs | The MK2 test cards are mostly one colour by design; the command line under the displays is a command, not a caption. |
| `section-height`, `one-section` at 390 on the dashboard | The 1440/768 grid is exact; on a phone the dense roadmap, checklist and review list scroll as one column rather than being cut to fit a marketing screen. |
| `hero-screen`, `section-height`, `one-section`, `one-heading`, `container-edges`, `split-pair` on the library page | The library is a tool interface: a header, three tabbed data panels and a 270px detail sidebar (DESIGN.md section 2), not a landing page of screen-height marketing sections. Its table and sidebar content is sized by its rows, and the sidebar follows the 270px column rule; the panel headings sit inside their cards. |
| `no-visual`, `card-visual` on the library page | The product surface is the read-only file/project/preset list and its audio preview; the tables and controls are the visual. Adding a photo, render or decorative mock would misrepresent a utility page, as recorded for the dashboard and probe tables. |
| `copy-actions`, `copy-buttons`, `copy-length` on the library page | A file browser repeats its per-row controls (open, play, download), and its h1/title and toolbar labels are terse tool names ("Read-only library", "Open parent folder", "Reload list"). The copy is status and control text, not marketing copy; the h1 stays two words and the section is mostly controls. |
| `sample-label` on the library page | "Samples" is the product domain word required by ticket 0149 for the Samples tab and panel, not a stand-in disclaimer; each sample row carries `data-sample="true"` with one quiet "Sample data" note under the preview. |
| `links` on the library page | The prototype is static and has no files or backend, so its download links point back to their own panel anchor as placeholders; ticket 0159 replaces them with the read-only server's real file/JSON URLs. |
| `nav-labels` on the library page | The first tab stop is the skip link to `#main-content`; it names the content landmark rather than a section heading, which is the intended keyboard shortcut. |
| `font-load`, `moment-none`, `hover`, `fold-cut`, `fold-action` on the library page | Typography intentionally uses no webfont dependency (DESIGN.md section 2: system-ui + ui-monospace; the template's font tokens are aliases and 1:1), and a read-only utility page carries no marketing moment; the brand mark uses a quiet opacity hover, and table/sidebar rows extend below short viewports as content-driven app UI rather than a folded hero CTA. |
| `hero-screen`, `section-height`, `one-section`, `section-air`, `section-gaps`, `empty-area`, `container-edges`, `split-pair`, `one-heading`, `row-lines` on the controller page | The controller core page is a native-screen and flow specification. The hero carries the live status screen, and the 20-state gallery and three mapping tables are content-driven: they are longer or shorter than marketing screen tiles by design. Tables scroll/wrap inside their cards; no decorative imagery is added. |
| `no-visual`, `text-only`, `card-layout`, `cta`, `copy-headings`, `product-shown` on the controller page | The product surface is the pair of 256x64 1-bit screens plus the flow, input and LED tables. The gallery repeats one card layout on purpose so each state is compared like for like; the 20 frames are 3x nearest-neighbor captures of the original renderer shown at review size. The page has no marketing CTA or moment. |
| `caption`, `visual-caption`, `body-size`, `copy-length`, `nav-family`, `nav-labels`, `fade-cut`, `nav-current`, `font-load`, `visual-empty`, `moment-none`, `photo-credit`, `copy-actions` WARNs on the controller page | The sentence under each card is the operation contract, not an image caption; the one-bit MK2 frames are mostly one colour by design and their text is the product. Typography keeps the project's system-ui + ui-monospace with no webfont, and the tables need their technical sentences. The page is a review spec without a marketing action. |

## 9. Milestone 2 contract changes (2026-12-19)

Recorded with their reasons, per WORKFLOW rule 7 (plan 0148).

| Change | Reason |
| --- | --- |
| `machinista serve` is an opt-in loopback-only read-only library server in the native binary (ADR 0012) | Milestone 2 starts the browser library; it stays in the product binary and never in the review harness, while `run` keeps no listener and LAN/auth waits for Milestone 4. |
| Library root is `$XDG_DATA_HOME/machinista` with `--root`/`[library] root` override | XDG directories are the product rule; `--root` lets the original checkout be inspected without copying. |
| Sampler core voice now, per-pad filter/drive/SR/LFO/mod DSP later | Milestone 2 plays existing projects with zones/velocity/loops/envelopes; the per-pad effect DSP follows in Milestone 3 with golden renders. |
| Automation lanes are model/round-trip/read-only in Milestone 2 | Their mixer/synth/plug-in targets arrive in Milestone 3. |
| deb/rpm/AppImage recipes checked in; CI builds x86_64, missing host tools are reported | The host has no packaging builders; CI owns the artifact build while local `--check` stays honest. |

## 10. Shared app navigation contract changes (2026-12-20)

Recorded with their reasons, per WORKFLOW rule 7 (plan 0162).

| Change | Reason |
| --- | --- |
| `#app-nav` (`data-proto="layout.nav"`) carries Dashboard `/`, Manage `/manage`, Library `/library`, Probe `/probe` in preview; the home section anchors move to page/footer links | The added pages were unreachable from the top bar; one registry (`shared::site::APP_NAV`) keeps the Dioxus header and the injected server chrome identical. |
| `/probe` and `/library` are preview-only review-app routes; prod keeps `/` and `/manage` | The probe spec and native library are development/review surfaces; the prod contract and its smoke split stay unchanged. |
| `/library` proxies the native `machinista serve` page and GET/HEAD `/api/*` same-origin (`MACHINISTA_SERVE_URL`), injecting the shared bar; `/probe` serves `SPEC/html/probe.html` with the shared bar replacing its own header | One visual source per page body (no second HTML copy); the app chrome is the only addition. HTTP-only proxy keeps ADR 0010's crate boundary. |
| The preview container uses host networking; `dev-stack.sh` runs the host-loopback native library server on `LIBRARY_PORT` (default 8081) with `fixtures/library` | The native server is loopback-only (ADR 0012); host networking is the simplest way for the container to reach it and PocketBase without a second listener or a crate dependency. |
| Library proxy CSP uses `frame-ancestors 'self'` | The page renders inside the review shell's same-origin frame; the native standalone server keeps `frame-ancestors 'none'`. |

## 11. Roadmap contract changes (2026-12-20)

Recorded with their reasons, per WORKFLOW rule 7 (plan 0169, ADRs 0013-0016).

| Change | Reason |
| --- | --- |
| Phase 2.5 ports the core MK2 controller screens/flows from the original renderer; `SPEC/html/controller.html` is the prototype gallery added by ticket 0170 and its ids join comments like `probe.html` | The controller is the instrument (ADR 0013). The live MK2 session, Fokus renderer, LED rules, core screens, recording, scene/song/clip editing and save/autosave are implemented software (`crates/machinista-app/src/controller/`); golden frames are generated from the original renderer and the MK2 hardware pass remains in `docs/hardware-test-log.md`. The HTML page is the review/flow spec, not a second production UI. |
| The Milestone 4 full browser editor uses the original `web/` HTML/JS/CSS assets instead of extending the current read-only library page | Restores the FEATURE.md section 9 direction chosen by the owner on 2026-12-20 (ADR 0015); the existing `library.html`/`machinista-web` page remains the interim read-only library. |
| The review harness/preview pages are app-repo-owned development tooling; the native crates still never import `crates/web`/`crates/shared` | Matches how the application preview surfaces actually evolve (ADR 0014, amends ADR 0010 and plan 0138); the prod route contract stays `/` + `/manage`. |
