# 0015 - Apply review comment: nav keeps only Home and About

Status: done (comment validated by the human 2026-11-02)
Blocked by: none
Blocks: 0013 (nav routes)
Source: PocketBase `prototype_comments` ("Keep only an About link") on `#app-header`, left in the live preview instance on 2026-11-02.

## Scope

1. Prototype first: `SPEC/html/index.html` nav becomes Home + About.
2. Rust: `shared::NAV` becomes Home + About, layout renders from it unchanged.
3. Validate by comparing the running preview app against the prototype; close ticket 0013's Films / Screening Events / Contact routes as dropped.

## Acceptance

- Nav has exactly two links in prototype and app, same order, same hrefs.
- Active link keeps its underline in both.
- Ticket 0013 trimmed to what is left of it.

## Outcome (2026-11-02)

- `shared::NAV` is `[("Home", "/"), ("About", "/about")]` with a test pinning it; no layout markup change was needed.
- Prototype nav updated, `aria-current` underline kept on Home.
- Deployed with `./scripts/dev-stack.sh --build` (exit 0). Live check: app and prototype iframe both report `[{Home, /}, {About, /about}]`.
- PocketBase record set to `prototype-ready` with `ticket: 0015`; `validated` is the human's call.
- Dropped from scope: Films, Screening Events, Contact routes (ticket 0013).
- Dead links removed after the review gate flagged them: the six poster tiles linked to `/films/<slug>` (no such route). They are now plain tiles (`<article data-proto="home.film-card">`) in `SPEC/html/index.html` and `views/film_card.rs`, with the title kept for screen readers.
- Guards: `routes::home::tests::home_links_only_to_routes_that_exist` (no `/films`, `/screenings`, `/contact` hrefs) and `tests/routes.rs` (`/`, `/dashboard` answer; the three dropped paths are still absent).
- Second bug found while verifying: the active nav link's extra classes were dropped by Maud (`class=(HEADER_LINK) " underline…"` emitted the text after the attribute). Fixed with a composed class value and pinned by `layout::preview_tests::active_nav_link_carries_the_underline_in_the_class_attribute`.
- Final live check: `curl http://127.0.0.1:3001/` shows Home + About with the underline inside `class`, zero dead hrefs; browser confirms app and prototype naves match. `/about` returns 404 (ticket 0013 open).

- PocketBase comment `lxdqlc29f0cvqwm`: `validated` (human, 2026-11-02), archived 2026-11-02 under run `r001`.
