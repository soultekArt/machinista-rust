# 0160 - deb/rpm/AppImage packaging recipes and CI artifact job

Status: done
Phase: implement
Blocked by: none
Blocks: 0161
Plan: `SPEC/plans/0148-song-model-sampler-sequencer.md`
Prototype: none
Comments: none

## Scope

Ship the Milestone 2 packaging deliverables for x86_64 while keeping the host gate honest.

- Add recipes under `packaging/`: Debian metadata for `cargo-deb`, RPM metadata for
  `cargo-generate-rpm`, and an AppImage `AppDir` recipe (binary, desktop entry, icon, udev rules,
  optional systemd user unit, `README.md`, `LICENSE`, `THIRD_PARTY_NOTICES.md`, GPL source offer).
  Install paths follow `install.sh` (`/usr/bin/machinista`, udev rules in
  `/usr/lib/udev/rules.d` or documented `/etc/udev/rules.d`, desktop entry, docs). Version and
  architecture come from Cargo; aarch64 metadata is present but the aarch64 build stays M5.
- Add `scripts/package.sh [--only deb|rpm|appimage] [--check]` building into `target/packages/`:
  `--check` validates recipe/manifest files and reports whether each builder is present (exit 0
  when recipes are valid even if host tools are missing); a real build requires the tool and
  exits non-zero printing the exact install command otherwise. Never runs sudo.
- Add a CI job that installs/builds `cargo-deb`, `cargo-generate-rpm` and `appimagetool`, builds
  the release binary, produces `.deb`, `.rpm` and `.AppImage`, verifies their contents (install or
  extract and run `--version`, check udev/desktop/licence/source offer present), and uploads the
  x86_64 artifacts.
- Document packaging commands and local tool requirements in `README.md` (packaging section);
  `./scripts/check-install.sh` remains the host install check.

## Acceptance tests

- `./scripts/package.sh --check` exits 0 on this host (reports missing builder tools clearly).
- `./scripts/package.sh --only deb` (and rpm/appimage) without the tool exits non-zero naming the
  missing tool and its install command; with the tools in CI all three artifacts are produced.
- CI-built `.deb`, `.rpm` and `.AppImage` each contain the binary, udev rules, desktop entry,
  README, GPLv3 LICENSE and THIRD_PARTY_NOTICES/source offer; extracted binary answers
  `machinista --version` and `machinista devices` with exit 0; artifacts are uploaded.
- `shellcheck -s bash scripts/*.sh` and fmt/shfmt pass.

## Outcome

Added deb/rpm cargo metadata in `crates/machinista-app/Cargo.toml`, AppImage recipe files under
`packaging/appimage/`, recipe notes under `packaging/deb|rpm/`, `scripts/package.sh` (`--check`
recipes + builder reporting, `--only deb|rpm|appimage` builds, honest missing-tool errors) and a
CI packaging job that installs builders, builds and verifies/uploads x86_64 artifacts. Evidence:
`./scripts/package.sh --check` exited 0 and reported the three builders missing on this host;
`npm run lint:shell` passed. CI job not run locally.
