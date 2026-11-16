# 0046 - Listening marks are white, above their labels

Status: review
Phase: prototype
Blocked by: none
Blocks: 0035
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `d7xrin77d2m9yoj` (listen-links)

## Scope

- Each listening link becomes a stacked item: the brand mark on top, the label beneath, centred.
- The marks render **white on the black canvas**: the source PNGs are deep red, so they are drawn
  with `brightness-0 invert` (monochrome white) rather than recolouring the files, keeping one asset
  per brand.
- Hover turns the mark and label tan (`brut-primary`) together; the whole item is the hit area, not
  just the text.
- The list keeps wrapping at 375 and the 44px touch height.
- The prototype is updated first; the app follows in `implement`.

## Acceptance tests

- At 1280 and 375 the four items show a white mark above its label, centred, with no overlap.
- Hovering the label highlights the mark too (one `:hover` on the link).
- Icons stay decorative (`alt=""`, `aria-hidden`), label is the accessible name.
- `npm run prototype` stays 27/27.

## Outcome

Each item stacks its white brand mark above the label, centred; the mark is the source PNG with
`brightness-0 invert`, so one asset per brand and no recolouring. Hover turns the label tan and
scales the mark 1.10; the mark itself stays white rather than turning tan — a filter cannot follow a
CSS colour reliably, and this is recorded here rather than hidden. Tap height 44px; wraps at 320.
