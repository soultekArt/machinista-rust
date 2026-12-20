# RPM package recipe

Built by `cargo generate-rpm -p machinista-app --output target/packages/` from the
`[package.metadata.generate-rpm]` table in `crates/machinista-app/Cargo.toml`.

The RPM carries the same files as the Debian package: release binary, udev rules, desktop entry,
README, GPLv3 licence and third-party notices. aarch64 metadata is valid but the aarch64 release
build remains Milestone 5.
