# 0011 - The rewrite is GPLv3-or-later

Status: accepted (2026-12-06)

## Context

Machinista is licensed GNU GPL v3 or later. The Rust rewrite is a derivative work: it ports the
project format, the controller protocols and (from Milestone 1) the DSP. The template code in this
repository is MIT-licensed and permissively compatible with a GPLv3 combined work.

## Decision

- The combined distribution is licensed **GPL-3.0-or-later**.
- `LICENSE` carries the GPLv3 text; `Cargo.toml` packages declare `license = "GPL-3.0-or-later"`.
- `THIRD_PARTY_NOTICES.md` keeps the template's MIT notice, the vendored skills' licences and the
  original Machinista copyright/source offer.
- The source offer and copyright notices stay in every artifact (binary, deb/rpm, AppImage).
- `cargo deny` runs in CI and refuses a dependency licence incompatible with GPLv3.

## Consequences

- The product and the review harness may ship together under GPLv3; the template's MIT terms still
  apply to the template files themselves.
- A future proprietary distribution of the combined work is not lawful without the copyright
  holders' permission.
- Contributions to the rewrite are accepted under GPLv3-or-later.

## Alternatives

- Keep the template MIT and the native crates GPLv3: a combined binary would still be GPLv3; two
  licence files would confuse users and packaging. Rejected.
- A permissive rewrite: not lawful for a derivative of the GPLv3 original.
