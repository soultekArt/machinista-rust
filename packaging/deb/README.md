# Debian package recipe

Built by `cargo deb -p machinista-app --no-build --output target/packages/` from the
`[package.metadata.deb]` table in `crates/machinista-app/Cargo.toml`.

The package installs the release binary, udev rules (`uaccess`), desktop entry, README, GPLv3
licence and third-party notices. It does not enable any service and requires no dedicated user.
