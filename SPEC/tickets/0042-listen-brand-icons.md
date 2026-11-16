# 0042 - Brand icons on the listen links

Status: review
Phase: prototype
Blocked by: 0038
Blocks: 0035
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `xgyym8fcod31arl` (listen-links)

## Scope

- Each listening link gets its brand mark before the label: Spotify, YouTube Music, Apple Music,
  Instagram.
- Icons come from the design's own extracted artwork (`SPEC/assets/soultek/svg-01.png` …
  `svg-04.png`, 64×64) — real brand icons, not drawn substitutes. Each is verified against its
  brand before use and renamed to its brand (`icon-spotify.png`, `icon-youtube.png`,
  `icon-apple-music.png`, `icon-instagram.png`) so the mapping is not positional.
- Displayed at 20–24px with `alt=""` and `aria-hidden="true"`: the link's text is the accessible
  name, so the link is not announced twice.
- Icons sit inline with the label (`inline-flex items-center gap-2`), keeping the 44px tap height.
- If a brand's mark is missing from the extracted set, that link keeps its text label and the gap is
  reported, never filled with an approximation.

## Acceptance tests

- Four links, each with one brand icon and its label; no icon-only links.
- Icons are decorative to assistive tech (`alt=""`, `aria-hidden="true"`).
- No hotlinked image; all four live in `SPEC/assets/soultek/` and are served from `/static/soultek/`.
- `npm run prototype` stays 27/27.

## Outcome

Each link carries its brand mark (`icon-spotify`, `icon-youtube`, `icon-apple-music`,
`icon-instagram`), 20px with `alt=""`/`aria-hidden`, so the label stays the accessible name. The
Instagram mark was downloaded from the artist's site (the extracted set had Apple, Spotify, YouTube
and a chevron); the unused `svg-04`/`svg-05` remain as extracted reference.
