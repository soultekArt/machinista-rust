# 0115 - Round the tarot card's corners

Status: done
Phase: prototype
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `h7mr2jb0xwck18p` (tarot-card)

## Scope

The comment: "slightly round the corners of the card as a playing card". The developer chose 12px,
card only; the video frame stays square (2026-11-28).

- `#tarot-card` gets one 12px radius on its outer frame, and the same radius on the hover glow, the
  `.card-inner` face and the black back, so no square corner peeks through. The artwork is clipped
  by the radius at its painted edge; the figure is untouched.
- The video frame (`#card-video`, `#card-expander`, the 16:9 content edge) stays square - it is
  chrome, and the card's roundness is the card's alone. The opening therefore ends on the frame's
  current square silhouette.
- One value, in `crates/web/tailwind.css`: a `--radius-card` token or an equivalent shared class, so
  the prototype and the app copy one class instead of a number in three places. No other radius
  token changes (`--radius-*` stay 0 for chrome).
- `SPEC/DESIGN.md` section 2's shape rule currently says the card keeps its painted border, "not a
  CSS radius"; amend it deliberately (rule 7) with this comment as the reason.
- The app's classes follow in `implement` (0113 already edits `home.rs`).

## Acceptance tests

- At 1440 the card's four outer corners measure a 12px radius; at 320/375 the same 12px reads as a
  playing card and does not clip the artwork's figure.
- The glow, inner face and back follow the radius; the video frame and its expander remain square.
- The card's box, 827:1470 ratio, `calc(100vh - 15rem)` height and fold position are unchanged; no
  horizontal scroll at 320.
- `npm run prototype` and `npm run shots` keep their counts; DESIGN.md section 2 records the
  exception.

## Outcome

Built 2026-11-29: `--radius-card: 12px` and `rounded-card` on the card's frame, glow, face and back; the video frame stays square. Evidence: measured 12px/0px at 1440 and 390; `npm run prototype` 35/35, `npm run shots` 12/12.
