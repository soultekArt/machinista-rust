# 0151 - XDG library root, relative assets and preset model/store

Status: done
Phase: implement
Blocked by: 0150
Blocks: 0152, 0156, 0159
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Give the native app the original library layout under XDG data directories and model presets.

- Add `Xdg` data support: `$XDG_DATA_HOME/machinista` (fallback `$HOME/.local/share/machinista`),
  with `projects/`, `samples/` and `presets/Sounds|Groups` in the original layout. Add
  `[library] root` to config (empty = default XDG data root) and a global `--root <DIR>` CLI
  override; precedence is `--root` > `library.root` > XDG data root. Validate the config value and
  create directories lazily.
- Add a small library module: root paths, sources (SD CARD mapping to `samples/`), folder/file
  listing rules (folders first, `.wav`/`.mp3` files, skip dotfiles and symlinks, sorted,
  `writable: false` for the read-only view) and safe relative-path resolution.
- Add asset resolution: project sample and plug-in state paths stay as stored JSON and resolve
  relative to the project file's directory (`app/assets.py::resolve_assets` rules); preset assets
  resolve relative to the preset directory. Resolving never rewrites the JSON or sample files, and
  a missing sample returns a typed error naming the path instead of panicking.
- Add `PresetDocument`: `Preset.json` wrapper
  `{format:"Machinista-preset", version:1, kind:"SOUND"|"GROUP", name, project}` and `.sound`
  JSON links (preserve other formats/fields), validated through the typed project model, with
  atomic save, round-trip and asset resolution relative to the preset folder.
- CLI `machinista presets [--root DIR]` lists Sound and Group presets found in the library
  (kind, name, valid/invalid, size); an invalid preset is reported, not a panic.
- `README.md`: document `[library] root`, the XDG layout, `--root`, relative sample resolution and
  the no-rewrite rule.

## Acceptance tests

- XDG data root, `[library] root` and `--root` precedence work; a missing root is handled lazily.
- A project in a temp root with `../samples/foo.wav` resolves read-only to the right path; saving
  keeps the original relative string; a missing sample names the path and does not panic.
- `Preset.json` for SOUND and GROUP validates, saves atomically and round-trips with unknown fields;
  a `.sound` link is preserved; a malformed preset is reported by `machinista presets`.
- `machinista presets --root <dir>` lists valid and invalid entries with exit 0; malformed config
  root exits 1 naming the dotted key.
- Boundary test still proves `machinista-core` has no `web`/`shared` dependency;
  `cargo test -p machinista-core -p machinista-app`, clippy and fmt clean.

## Outcome

Added `$XDG_DATA_HOME/machinista` root, `[library] root` + global `--root` precedence, safe
relative listing/asset resolution, `PresetDocument` (`Preset.json`) and `.sound` link handling,
preset listing (`machinista presets`), and tests for traversal, symlink skipping, relative
without rewriting, preset round-trip and preset assets. Evidence:
`cargo test -p machinista-core` passed; `machinista presets --root ...` CLI test passed.
