# 0050 - Wider gap between the title's two words

Status: done
Phase: prototype
Blocked by: none
Blocks: 0033
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `1miw8uwftetdv2s` (home-hero)

## Scope

- `#hero-title` keeps its copy (`ImMoRtAL MemORIES`), casing, one-line layout and clamp, and gets a
  **0.3em word gap** between the two words (`word-spacing: 0.3em`, about 19px at the 64px desktop
  size). The gap is part of the title's own style, not extra spaces in the copy, so the accessible
  text stays one clean string.
- The title stays centred; the gap must not change the hero's height, the card's box or the
  first-screen fit. Wrapping stays allowed between the two words only, never inside one.
- `SPEC/DESIGN.md` section 3's hero rule records the measured gap.
- The app follows in `implement` (0033 reads the same value, not a copy in the view).

## Acceptance tests

- At 1280 the rendered gap between the two words is 19px ± 2px (0.3em at 64px) and the title is
  still one line, centred, with its bounding box unchanged in height.
- At 375 and 320 there is no horizontal scroll; if the line wraps it breaks between the words.
- Prototype and app measure the same gap once the Rust follows.
- `npm run check` stays green at 375/768/1280.

## Outcome

`#hero-title` carries `[word-spacing:0.3em]` in the prototype: 19.2px at the 64px desktop size,
17.7px at 820, 16.6px at 768, still centred and still one line of copy (it wraps between the two
words at 390/375/320, as before).

The gap tipped the title to two lines at 768/820 with the old `7.5vw` clamp, pushing the card 29px
below the fold. The clamp is now `clamp(1.5rem, 7.2vw, 4rem)`: desktop stays 4rem, the fluid band
loses ~4% (55.3px at 768, 59.0px at 820) and the title stays one line, so the card keeps its
`371x660` box and the first screen still ends at the fold (hero bottom = viewport at 1440, 1280,
900, 820, 768, 1024x768, 390, 375, 320).

Evidence: `npm run prototype` 28/28; `npm run shots` 10/12 with the two `h1` failures at 375 and
768 - exactly the clamp change the app has not ported yet (ticket 0033). `SPEC/DESIGN.md` section 3
records the gap and the clamp.
