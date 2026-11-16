# 0032 - Tarot card and video modal (prototype)

Status: review
Phase: prototype
Blocked by: 0031
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`

## Scope

- `#tarot-card`: the artwork `the_dancer.png` as a `button` with the accessible name
  "Play the video for The Dancer"; hover lifts it and draws the tan ring; focus-visible ring.
- `#card-video`: the modal state in the prototype — 16:9 frame, title, close button, dimmed page
  behind it. The prototype shows the markup and the states; it does not load YouTube.
- `#listen-links`: Spotify, YouTube Music, Apple Music, Instagram, as a labelled list of external
  links.
- A note in the prototype marking the video id (`L0pX3p9YzhU`) as the CMS-editable field.

## Acceptance tests

- The card is keyboard reachable and has an accessible name in the prototype markup.
- Modal markup present with a close control and `aria-modal`/`role="dialog"` semantics.
- Listening links are external and labelled; no unlabelled icon-only links.
- `npm run prototype` still passes.

## Outcome

(pending)
