# 0015 - The full browser editor ports the original WebUI assets

Status: accepted (2026-12-20)

## Context

FEATURE.md section 9 says to serve the original `web/` HTML/JS/CSS with Axum and port the
original `app/web_*.py` request set (samples, projects, sounds, soundfonts, stems, synth, plug-in
banks/controls, etc.), keeping the browser UI familiar to existing users. Milestone 2 instead
introduced a new read-only library page (`SPEC/html/library.html`, `crates/machinista-web`) that
covers only browse/preview/download for samples, projects and presets. The owner reviewed that
drift on 2026-12-20 and chose the original assets for the eventual full editor.

## Decision

- Milestone 4's full editable browser uses the original `web/` HTML/JS/CSS assets and ports the
  original server request set into Rust (`machinista-web`), with write APIs, the original path
  validation rules, local authentication and LAN opt-in (`X-Machinista-Token` or the documented
  equivalent).
- The current `SPEC/html/library.html` / read-only `machinista serve` page stays as the interim
  Milestone 2 library. It is replaced or wrapped when the full WebUI milestone lands; until then it
  remains read-only and loopback-only.
- The browser server still never touches the audio thread directly; edits go through the control
  thread. Original `web/` assets are copied/ported into the product with their licence/provenance
  preserved (GPLv3-or-later).

## Consequences

- Milestone 4 must budget for porting the original WebUI modules and their HTTP tests, not merely
  extending the current library page; the new library page is not the long-term editor design.
- Controller core (Phase 2.5) and Milestone 3 do not depend on the WebUI decision; the interim
  library stays usable for manual checks.
- The browser UI keeps continuity for users of the original app; `SPEC/DESIGN.md` records the
  interim read-only page and the later original-asset editor as separate surfaces.

## Alternatives

- Keep and expand the new dark-studio page: rejected because it diverges from the original WebUI
  workflows and requires rebuilding the whole editor anyway.
- Hybrid separate pages: rejected for now to avoid two design systems and duplicated navigation;
  the decision can be revisited if the port reveals a concrete blocker.
