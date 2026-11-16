# 0041 - Title is two words, centred above the card

Status: review
Phase: prototype
Blocked by: 0037
Blocks: 0033
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `u6459gf5zc9du5n` (home-hero)

## Scope

- `#hero-title` reads **ImMoRtAL MemORIES** — the same casing, with a space between the two words.
- Layout: the card anchors near the bottom of the first screen; the title is vertically centred in
  the space between the header and the card, not stacked directly on top of it.
  Concretely: a two-row hero where the title row takes the free space and centres its content, and
  the card row sits at the bottom with a fixed gap.
- The title keeps its clamp so it still fits 320px, and the space is a real space (wrapping allowed
  between the words if a narrow screen needs it).
- DESIGN.md section 3's hero rule updated to state the two-word title and the placement.

## Acceptance tests

- One `h1` with the text `ImMoRtAL MemORIES`.
- Title's vertical centre sits between the header's bottom and the card's top (measured in the
  browser at 1440x900 and 390x844, not by eye).
- Header + hero still fill exactly one viewport; no horizontal scroll at 320.
- `npm run prototype` stays 27/27.

## Outcome

The title is `ImMoRtAL MemORIES` (the app reads it from `shared::PRODUCT_TAGLINE`) and
sits in a `flex-1` row that centres it between the header and the card; the card anchors at the
bottom of the first screen. Measured at 390x844 and 1440x900: title centre within ~12px of the gap
midpoint, card inside the viewport, no horizontal scroll.
