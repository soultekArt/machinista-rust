# AppImage recipe

`scripts/package.sh` stages this AppDir layout under `target/appimage/Machinista.AppDir`:
`AppRun`, `machinista.desktop`, `machinista.png` (from `SPEC/assets/icons/icon-512.png`),
`usr/bin/machinista`, the udev rules, and the README/GPLv3/third-party notices. It then runs
`appimagetool` to produce `target/packages/machinista-<version>-x86_64.AppImage`.

AppImages need a FUSE-capable system or `--appimage-extract-and-run`; the udev rules are shipped
inside the image and can be installed from `usr/lib/udev/rules.d/` after extraction or by
`install.sh`. Flatpak stays a later milestone.
