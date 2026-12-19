# 0145 - Release binary, install.sh and packaging

Status: done
Phase: implement
Blocked by: 0142, 0144
Blocks: 0146, 0147
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Make the MVP installable on a normal desktop without a Python/C++ runtime or root daemon.

- `install.sh` at the repo root, POSIX/bash with `--prefix` (default `/usr/local`), `--no-udev`,
  `--user-unit` and `--uninstall`. It installs the release binary from `target/release/machinista`
  (or builds it with `--build`), the two rules from `packaging/udev/`, a desktop entry,
  `LICENSE`/`THIRD_PARTY_NOTICES.md` and the README under `share/doc/machinista/`.
- Never run sudo for the user: if the prefix is not writable, print the exact `sudo` command or
  suggest `--prefix ~/.local`; the udev copy prints the sudo/`udevadm` commands when it cannot write.
- `--user-unit` installs `packaging/systemd/machinista.service` (path templated to the chosen
  prefix) into `~/.config/systemd/user/` and prints the `daemon-reload`/`enable --now` commands; it
  never enables or starts the unit. `--uninstall` removes only the files the script installed.
- `packaging/machinista.desktop` launches `machinista run` in a terminal and is GPL/notice clean.
- `scripts/check-install.sh`: an unprivileged test that installs into a temporary prefix, asserts
  the files and modes, checks the unit/desktop content, runs the installed `--version`, then
  uninstalls and asserts the prefix is clean. Add it to the local checks and CI if cheap.
- `README.md`: install, permissions, user unit and uninstall sections; remove the "no package"
  note.

## Acceptance tests

- `./scripts/check-install.sh` exits 0 in a temporary prefix; a second install is idempotent.
- `install.sh --prefix <tmp>` writes the binary, udev rules, desktop entry, notices and docs with
  the expected modes; `--user-unit` adds the unit but does not enable it; `--uninstall` removes
  them and nothing else.
- A non-writable default prefix prints the sudo command and exits non-zero without writing.
- The installed binary runs `--version`, `devices` and `doctor`.
- `shellcheck`/`shfmt` clean for `install.sh` and `scripts/check-install.sh`.
- `cargo build --release` and the existing gates stay green.

## Outcome

Added `install.sh` (`--prefix`, `--no-udev`, `--user-unit`,
`--uninstall`, `--build`; never sudo), `packaging/machinista.desktop`, the systemd user unit and
`scripts/check-install.sh`. The check installs into a temp prefix, verifies the binary, desktop
entry, docs and unit, confirms the unit is not enabled, reinstalls, uninstalls and rejects a
non-writable prefix. `shellcheck` and `shfmt -i 2` pass; the install check prints `install check:
ok`. The `Containerfile` builder now installs `alsa-lib-dev` and `libusb-dev`, because the preview
image builds the whole workspace including `machinista-audio`.
