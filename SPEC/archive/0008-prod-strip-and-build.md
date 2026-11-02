# 0008 - Prod stripping and build targets

Status: done (app code); Tailwind config deferred
Blocked by: none
Blocks: none

Also: Tailwind configuration (fonts Darker Grotesque + JetBrains Mono, `brut-*` colours, `rounded-none`) shared by prototype and app; layout.rs and the home route moved from the slate/indigo palette to the dark Brutalism tokens (ticket 0007 prototype first). The existing `/dashboard` route is kept but re-skinned with the same tokens.

## Acceptance

- Prod image: no `/__preview/*` route, no top bar. Preview image: both present. (Code side covered by `layout::prod_tests` / `layout::preview_tests`; container not built here.)
- `cargo clippy --all-targets --all-features -- -D warnings` passes.

## Outcome (2026-11-02)

- `Containerfile` takes `ARG PREVIEW` (default `false`); the prod image builds without `--features preview`, so review code is not in the binary. `SPEC/assets` is shared; prototypes are not copied into either image.
- Compose: `app` (prod, `PREVIEW=false`, `APP_MODE=prod`) and `app-preview` (profile `preview`, `PREVIEW=true`, `APP_MODE=preview`, host `SPEC/html` mounted read-only on port 3001).
- `.dockerignore` also excludes `.gg` and `.git`.
- Verified locally: both feature sets build, clippy and tests clean in both. Not verified: an actual `podman build` (image pull + long cargo build not run here).
- Deferred: shared Tailwind config. The app keeps the Tailwind browser CDN with the same `@theme` block as the prototype, which is why the visual comparison now matches. Moving to a compiled stylesheet is a separate ticket (would also drop the runtime CDN dependency).
