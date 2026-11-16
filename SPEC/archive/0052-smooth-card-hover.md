# 0052 - Smooth card hover, no jitter

Status: done
Phase: prototype
Blocked by: none
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `ivr8kr346vrccpj` (tarot-card)

## Scope

The hover currently transitions `transform` **and** `box-shadow` together on the large card
(`hover:scale-[1.03]` + `hover:shadow-[0_0_28px_…]`). Animating the shadow's blur repaints a
380×660 element every frame, and scaling the card re-rasterises the artwork and its 1px gradient
edge — together they read as jitter. The hover must stay quiet:

- **Glow without repaint.** Draw the tan ring as a static layer behind the card (a blurred
  `brut-gold-light` field, `aria-hidden`, `pointer-events-none`) whose **opacity** transitions
  0 → ~0.25. Nothing animates a shadow or a filter on the card itself.
- **Gentle magnification.** Scale the card `1.02` (was 1.03) over 300ms `ease-out`, with
  `will-change: transform` so the artwork is composited rather than resampled each frame. The
  transition covers `transform` only.
- The hit area, the accessible name, the 44px+ target and the click/keyboard behaviour do not
  change.
- `prefers-reduced-motion` keeps the glow (opacity only) and drops the scale.
- `SPEC/DESIGN.md` section 3: the card's hover rule records the static glow and the 1.02 scale.

## Acceptance tests

- The card's `transition-property` names only `transform`; no `box-shadow` transition exists on
  `#tarot-card`, and no `filter` is animated.
- A glow layer is present with `opacity: 0` at rest and a value > 0 on hover; it is
  `aria-hidden`/`pointer-events-none`.
- Computed scale on hover is 1.02 ± 0.002; `will-change` includes `transform`.
- With `prefers-reduced-motion: reduce`, hovering changes the glow but not the transform.
- Screenshots of rest and hover at 1280 and 375 look identical in layout (the card's box grows by
  the scale only).

## Outcome

The hover is quiet now. The card has a `.card-glow` layer (`absolute -inset-3 rounded-xl
bg-brut-gold-light blur-2xl`, `aria-hidden`, `pointer-events-none`) whose opacity transitions
0 -> 0.25; the card itself no longer carries a shadow or a `transform,box-shadow` transition.
`crates/web/tailwind.css` sets `#tarot-card { transition: transform 300ms ease-out }` and
`hover { transform: scale(1.02) }`, both under `prefers-reduced-motion: no-preference`, plus
`will-change: transform`. The glow is outside that media query, so reduced motion keeps it.

Evidence: computed `transition-property` is `transform`; `will-change` is `transform`; glow opacity
0 at rest, 0.25 on hover at 1280 and 375; hover scale 1.02 (matrix 1.02, box 1.02x); title box and
`scrollWidth` unchanged; with `reducedMotion: "reduce"` the glow is 0.25 and the transform is
`none`. Screenshots `e2e/screenshots/0052-{rest,hover}-{1280,375}.png`.
