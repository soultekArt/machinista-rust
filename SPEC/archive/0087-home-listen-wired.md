# 0087 - Home listen band wired

Status: done
Phase: implement
Blocked by: 0086
Blocks: none
Plan: none (follows 0086)
Applies: 0086 (comment `60r2jzjw5f9kfux`)

## Scope

- `crates/web/src/layout.rs`: `ListenLinks` and the footer's listen section render 0086's classes
  verbatim — centred heading and list, tighter vertical padding under the card, same ids
  (`#listen-links`, `#listen-heading`), `data-proto="home.listen"` and four links.
- The newsletter block, the notice and the manage footer are untouched.
- The layout tests that pin the listen markup (four marks above their labels, white marks, one
  `noreferrer` per link) keep passing; the centred classes are added to their expectations if the
  tests read classes.

## Acceptance tests

- Rendered home: the listen heading and list are centred at 375/768/1280 and sit close under the
  card's screen; ids and `data-proto` unchanged; four links with their marks.
- `npm run shots` 12/12 and `npm run check` green; `npm run prototype` and `npm run card-video` still
  green; app matches the prototype at the three widths.
- fmt, clippy, both test sets green.

## Outcome

Done (2026-11-19). `crates/web/src/layout.rs`: the listen band's container is
`py-6 flex flex-col items-center gap-3 text-center` and its list is `justify-center`, matching
0086's prototype. Ids, `data-proto`, the four links and everything below are unchanged. The two
layout tests that pin the listen markup were updated to the centred contract: the mark/label count now
matches `flex-col items-center gap-1` (the container is also a column, so the old selector matched
five), and the stack test pins `flex flex-col items-center gap-3` while keeping the "no right-aligned
row" assertions.

A new test, `the_listen_band_is_centred_under_the_card`, failed first (no `items-center`,
`text-center`, `justify-center`, `py-6`) and passes now. `npm run shots` is back to 12/12 — the three
`listen` comparisons that failed during 0086 now match — and `npm run check` is 12/12 + 33/33, with
`card-video` ok and `css:check` 0; fmt 0, clippy 0, tests 52/58.
