# 0028 - Poster caption on hover in Latest Films

Status: done
Blocked by: none
Blocks: none
Source: review comment `zipd2a7q46emzda` (run r001, view `index`, element `latest-films`) -
"Second current-run note: posters get a caption on hover."

## Scope

- Prototype first: `SPEC/html/index.html` `#latest-films` (line 51) poster cards.
- Rust: `crates/server/src/routes/home.rs` `data-proto="home.latest-films"` and the poster card
  component, plus `data-proto="film.card"`.
- Hover-only content must stay accessible: the caption is also reachable on focus, and the poster
  keeps its alt text.

## Acceptance tests

- Caption appears on hover/focus in both displays; parity check passes.
- Keyboard focus reveals the same caption (no hover-only information).

## Outcome (2026-11-02)

- `home.film-caption` on each released card: hover shows it (`group-hover`), and a focusable
  overlay button makes the card reachable by keyboard (`group-focus-within`) - verified live: idle 0,
  focus 1, hover 1.
- Six captions for six released cards (nine cards include coming-soon, which keeps its status label).
- Comment `zipd2a7q46emzda`: `implemented` → `validated` (human) → `archived` via the endpoint.
