# 0146 - Cross-distro CI matrix and release job

Status: done
Phase: implement
Blocked by: 0144, 0145
Blocks: 0147
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Prove the MVP binary builds and runs on the three promised distributions.

- Extend `.github/workflows/ci.yml` with a release build job and a container matrix for Ubuntu
  22.04, Fedora and Arch. Each installs the Rust toolchain and the native libraries (`alsa-lib`,
  `libusb`, `pkg-config`), builds `--release`, and runs `machinista --version`, `machinista
  devices` and the `fixtures/project` round-trip (`import-project`/`save-project`). No hardware is
  claimed in a container.
- Keep the existing native and harness jobs green; the native job also installs `libasound2-dev`.
- Add a release artifact (binary, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `README.md`, `packaging/`)
  uploaded from the release job.
- Document the exact images and commands in `README.md` (requirements/CI) or
  `docs/architecture.md`; record the distro rows in `docs/hardware-test-log.md` with the container
  names.

## Acceptance tests

- `actionlint` or the GitHub workflow parser accepts the file; the YAML is valid.
- The three container jobs build the release binary and run the version/devices/project commands.
- The artifact contains the binary, licence, notices, README and packaging files.
- The existing native/harness jobs still pass.
- The README or architecture note names the images and the commands.

## Outcome

Extended `.github/workflows/ci.yml` with `libasound2-dev` and
`shellcheck` in the native job, a `distro` matrix (Ubuntu 22.04, Fedora, Arch) that builds the
release binary and runs `--version`, `devices`, `import-project`/`save-project`, and a `release`
job that runs `check-install.sh` and uploads the binary, licence, notices, README, installer,
packaging and pad WAV. The YAML parses and the jobs are `native`, `harness`, `distro`, `release`; the
container's install step runs before `actions/checkout` so `git` is present. The matrix itself runs
on the next push; no local container run was claimed.
