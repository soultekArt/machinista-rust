# 0031 - Soultek frame and hero (prototype)

Status: review
Phase: prototype
Blocked by: none
Blocks: 0033
Plan: `SPEC/plans/0030-soultek-home.md`

## Scope

- `SPEC/html/index.html`: Soultek home prototype.
  - Header: wordmark "Soultek" (Cinzel Decorative) and a single `Get in touch` link to the booking
    contact; `#site-nav`.
  - Hero `#home-hero`: `#hero-title` "Soultek", `#hero-subtitle` "Le voyage de Soulcito".
  - Footer `#site-footer`: listening links placeholder, © 2025 Soultek, and the newsletter section
    carried over from the template (`#subscribe-form`).
- Tokens in `crates/web/tailwind.css`: Cinzel Decorative and Libre Baskerville added; tan stays
  `brut-primary`, deep red `brut-danger`.
- Remove `/about` from the nav; the page is one view.
- Imagery extracted into `SPEC/assets/soultek/` and referenced as `/static/soultek/...`.

## Acceptance tests

- `npm run prototype` passes and the raw prototype route serves the file.
- Ids from DESIGN.md section 3 all exist in the prototype.
- No horizontal scroll at 375, 768, 1280; the title wraps rather than shrinks.
- No hotlinked image; every `src` is `/static/soultek/...`.

## Outcome

(pending)
