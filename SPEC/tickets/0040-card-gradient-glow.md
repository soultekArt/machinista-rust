# 0040 - Card edge becomes the site's gradient glow

Status: review
Phase: prototype
Blocked by: 0037
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `a2w3iymaun1wxj9` (tarot-card)

## Scope

Replace the 2px tan border with the treatment measured on soultek.art:

- **Outer edge:** a 4px gradient frame, `linear-gradient(to bottom right, #000 0%, #000 70%, #DCC49E 100%)`,
  radius 12px (`rounded-xl`), achieved as a `p-1` wrapper around the card.
- **Inner edge:** 2px solid `#634F36` (the site's `border-gold`), radius 8px (`rounded-lg`).
- **Glow on hover:** the gradient's light end brightens (or an equivalent soft outer shadow in
  `#DCC49E` at low alpha); no hard colour change. `prefers-reduced-motion` keeps the glow, drops the
  movement.
- **Tokens:** add `--color-brut-gold: #634F36` and `--color-brut-gold-light: #DCC49E` to
  `crates/web/tailwind.css`; the frame uses them (no raw hex in the markup).
- **DESIGN.md:** section 2 records the two colours; section 3's card rule replaces "tan ring" with
  the gradient edge; section 3's "square edges" exception now names the card as rounded like the
  source.
- The flipped back keeps a matching gradient edge so the flip does not flash a rectangle.

## Acceptance tests

- No `border-brut-primary` remains on the card; the two tokens exist and are used.
- At 375/768/1440 the frame renders at the artwork's ratio with the gradient visible at the
  bottom-right corner only.
- Hover shows the brighter edge; focus-visible still shows a ring that is not the gradient.
- `npm run prototype` stays 27/27.

## Outcome

The card is the site's edge: `p-1` wrapper with
`linear-gradient(to bottom right, #000 0%, #000 70%, var(--color-brut-gold-light) 100%)`, inner
`border-2 border-brut-gold`, `rounded-lg`; hover adds a soft `#DCC49E` glow. Tokens `brut-gold`
(#634F36) and `brut-gold-light` (#DCC49E) live in `tailwind.css`.
