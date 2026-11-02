# 0016 - Playwright browser checks in the toolchain gate

Status: done

Moved to archive 2026-11-02.
Blocked by: none
Blocks: none

## Scope

- `e2e/` Playwright scripts: screenshots of app and prototype at 375/768/1280, measured-token comparison, preview bar + component-order comparison.
- `scripts/check-toolchain.sh`: verifies cargo/clippy/rustfmt, podman + podman-compose, Node, Playwright + Chromium, shellcheck; `--setup` installs what can be installed; writes `.toolchain-status`.
- Wire the gate into `init-app` (step 0), `SPEC/WORKFLOW.md` (rule 8) and the review/apply skills.
- No silent browser download: Chromium is installed only by `--setup`.

## Acceptance

- `./scripts/check-toolchain.sh` exits 0 on a complete machine and 3 with a "run:" list otherwise.
- `npm run check` exits 0 against the live stack, and fails on an unstyled page, horizontal scroll or component-order drift.
- Scripts start the app themselves when nothing answers (verified on a spare port), and stop it afterwards.

## Outcome (2026-11-02)

- `e2e/lib.mjs`, `e2e/shots.mjs`, `e2e/compare.mjs`, `e2e/README.md`, `package.json` (playwright pinned 1.64.1).
- Verified live: `npm run check` -> 9 ok lines + compare 3 ok lines, screenshots in `e2e/screenshots/`.
- Verified self-start: with nothing on `:3999`, the script built, served and checked, then left no process behind.
- Verified failure: pointing at a dead port with `SKIP_SPAWN=1` exits 1.
- `scripts/check-toolchain.sh` -> exit 0 here; shellcheck and shfmt clean on both scripts.

## Hardening (2026-11-02, review gate)

- Chromium presence is probed by resolving `chromium.executablePath()` and checking the binary exists. Proof: with `PLAYWRIGHT_BROWSERS_PATH` pointing at an empty dir the gate prints the run line and exits 3, while `playwright install --dry-run` still exits 0.
- `e2e/checks.json` drives the measured ids (validated before launch); a renamed id fails with `measured elements present` and `app matches prototype - missing #...` instead of comparing nulls. Proof: `h1: #renamed-hero` gave `summary: 6/12 ok` and exit 1.
- The prototype leg can no longer be skipped silently: a missing prototype fails the run (`summary: 9/12 ok`, exit 1 when `SPEC/html` was moved away). `ALLOW_SKIP_PROTOTYPE=1` is the only opt-out and prints a note.
- Both scripts always build the preview binary; no prod fallback. `summary: 12/12 ok (12 checks, 12 with the prototype leg)` and `summary: 3/3 ok` against the live stack, and both also pass self-starting on a spare port with no stray process left.
- Feature split tested for both sets: `cargo test -p server` runs the prod-only tests (including review routes answering 404); `cargo test -p server --features preview` runs the preview ones. `tests/split.rs` asserts the split for whichever set is built.
