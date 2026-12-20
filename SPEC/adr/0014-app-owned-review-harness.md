# 0014 - The application repository owns its review harness and preview pages

Status: accepted (2026-12-20); amends 0010 and the repository split in plan 0138

## Context

Plan 0138 split the work between two repositories: the application (`soultekArt/machinista-rust`,
origin) and the template (`BobProf-Coften/web-app-rust`, template). It said template-owned files -
including `crates/web`, `crates/shared`, `scripts/` and the harness - go to the template
repository and are never mixed into an app run. Run 0162 then added the shared top menu,
application preview pages (`/library`, `/probe`) and stack wiring to `crates/web`,
`crates/shared` and `scripts/` in the application repository. The crate dependency boundary still
holds (the preview proxy talks HTTP and `crates/web`/`crates/shared` never import `machinista-*`),
but the ownership rule and the repository split disagree with how the application's review
surface now evolves.

## Decision

- The application repository owns the review harness and preview surfaces for this application:
  `crates/web`, `crates/shared`, the app-specific scripts and the prototypes/assets they serve
  are co-developed here with the native product.
- Generic template improvements (skills, workflow machinery, reusable harness fixes with no
  Machinista-specific behavior) still go to the template repository on their own branch/PR; the
  template's MIT notice remains in `THIRD_PARTY_NOTICES.md`.
- The crate dependency boundary from ADR 0010 stays: native crates never depend on `web`/`shared`,
  `crates/web`/`crates/shared` never depend on `machinista-*`, and the boundary test stays in the
  gate. The review harness remains development tooling and is not shipped in the native binary.
- Preview-only application surfaces stay behind the `preview` feature so the prod route contract
  (`/`, `/manage`, `/static/*`, `/sw.js`) is unchanged.

## Consequences

- App-specific preview changes no longer need a separate template PR before they can land, so
  manual review pages and the browser checks can track the product.
- The template repository remains the home of the reusable template baseline; upstream fixes can
  still be cherry-picked or synced.
- `CONTEXT.md`, `README.md` and plan history should describe the boundary this way; plan 0138's
  repository-split paragraph is amended by this record.

## Alternatives

- Keep the original strict split: rejected because the harness now serves product preview pages
  needed for mandatory manual review, and splitting those changes would slow every run.
- Move all preview/test surfaces into the native product: rejected because the Dioxus review shell,
  Inspect and comments are the development workflow; the native binary must not ship them.
