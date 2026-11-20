# 0086 - Home: the listen band centred and closer to the card

Status: done
Phase: prototype
Blocked by: none
Blocks: 0087
Plan: none (review comment on the home page; plan 0030 is closed)
Applies: review round 15, comment `60r2jzjw5f9kfux` (`#listen-links`, `home.listen`)

## Scope

The listening links stay in the footer band, but the band reads as part of the hero's screen: centred
and tighter under the card.

- `SPEC/html/index.html`: `#listen-heading` and the brand list are centred horizontally (heading
  above, the four marks in one centred row that wraps on phones), and the band's vertical padding is
  reduced so the links sit just below the card's area rather than a screen's padding away. Keep the
  section's top rule (the card/footer boundary) and the section's width/edges.
- Nothing else moves: ids (`#listen-links`, `#listen-heading`), `data-proto="home.listen"`, the four
  links and their marks, the newsletter block and the notice below are unchanged.
- DESIGN section 3's listen rule gets the centring and the tighter spacing (it currently says the
  links stack left-aligned under the heading).

## Acceptance tests

- At 375/768/1280: the heading and the four links are horizontally centred; the band's top padding is
  visibly smaller than today (record the value) and the links read directly under the card's screen;
  the marks still sit above their labels, white on black, one asset per brand.
- The band keeps its ids, `data-proto`, and the four link targets; the newsletter and notice are
  unchanged; no horizontal scroll at 320-1280.
- `npm run prototype`, `npm run shots`, `npm run css:check` green; screenshots at the three widths in
  the Outcome.

## Outcome

Done (2026-11-19). `SPEC/html/index.html`: the listen band's container is
`py-6 flex flex-col items-center gap-3 text-center` (was `py-12 flex flex-col gap-4`) and its list is
`justify-center`, so the heading and the four marks are centred and the band sits just under the
card's screen. The section keeps its top rule, ids (`#listen-links`, `#listen-heading`),
`data-proto="home.listen"`, the four links/marks, and leaves the newsletter and notice untouched.
DESIGN section 3's listen rule records the centring and the tighter spacing.

Measured: band top at 901px (the card's screen ends at 900), heading and list share the centre at
every width; band height 193px at 375 and 133px at 768/1280 (was 245/185), so it reads as the card's
last line. `npm run prototype` 33/33, `npm run css:check` 0. `npm run shots` reports 9/12: the three
"app matches prototype @<width>" checks fail on `listen` because the app still renders the old band —
that is 0087's job, and the app/prototype comparison is expected to fail during this prototype round.
The design checker (home, 390) reports only pre-existing findings (subscribe-error contrast 4.1:1,
`name@example.com` placeholders, the subscribe checkbox off-grid, copy/cta rubric), none from this
change. Screenshots: `/tmp/opencode/0086-home-{375,768,1280}.png`.
