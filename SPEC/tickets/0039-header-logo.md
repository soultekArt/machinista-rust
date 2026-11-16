# 0039 - Header uses the supplied Soultek logo

Status: review
Phase: prototype
Blocked by: none
Blocks: 0033
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `ov3o0qe7qsuq97f` (app-header)

## Scope

- Copy the supplied wordmark (`~/Downloads/soultek.webp`, 256×45, white on transparent) into the repo
  as `SPEC/assets/soultek/soultek-logo.webp`; the prototype and app must not depend on a local file
  outside the repo.
- `#app-header`: replace the text wordmark (`Soultek` in Cinzel Decorative) with the image,
  `alt="Soultek"`, height-bounded (`h-6 md:h-7`, width auto) so it keeps its 256:45 ratio. The link to
  `/` and its hover/focus states stay.
- `SPEC/DESIGN.md` section 3: the header rule now says the wordmark is the supplied image, not type.
- The footer copyright line keeps the text name; only the header carries the logo.

## Acceptance tests

- The header renders the image from `/static/soultek/soultek-logo.webp` at its natural ratio, no
  distortion at 320/768/1440.
- The link still has an accessible name ("Soultek" via `alt`), a visible focus ring, and points to `/`.
- `npm run prototype` stays 27/27; no text wordmark remains in the header.
- The asset is inside `SPEC/assets/` (one asset home, served at `/static`).

## Outcome

The supplied wordmark is `SPEC/assets/soultek/soultek-logo.webp` (256x45), rendered at
`h-6 md:h-7` with `alt="Soultek"`; the header link keeps its focus ring and points to `/`.
