# 0011 - Implement home view in Rust

Status: done

Archive note: comparison executed 2026-11-02, see "Comparison" below.
Blocked by: 0007
Blocks: 0013

## Scope

- `views/layout.rs`: dark tokens, `app-header`, `site-nav`, `site-footer` (+ `follow-me`).
- `views/film_card.rs`: one component, `data-proto="home.film-card"`.
- `routes/home.rs`: `home-hero`, `latest-films`, `coming-soon`, class strings copied from the prototype.
- `tailwind.config.js` with `brut-*` tokens and both fonts; DESIGN.md section 3 table used as the checklist.

## Acceptance

- Route test asserts each `data-proto` value is present once per page.
- Classes on each component equal the prototype; preview comparison recorded in SPEC.

## Outcome (2026-11-02)

- `server` split into lib + bin for route tests; `Serde` added, `tower-http` `fs` feature.
- Layout, hero, latest films, coming soon, footer and subscribe markup mirror `SPEC/html/index.html` class for class.
- Data (films, social links, contact, nav) lives in `crates/shared` so the prototype and app stay in sync.
- Tests: 5 route tests (ids, `data-proto` counts, active nav, HTMX fragment, full page) + 3 shared tests. Clippy `-D warnings` and `cargo fmt --check` clean.
- Manual run: `/` 200, `/assets/posters/meet-meat.png` 200, 10 distinct `data-proto` markers.
- Caveat: Tailwind is loaded from the CDN in the browser; ticket 0008 adds the shared Tailwind config.

## Comparison vs prototype (2026-11-02)

Scripted diff of live `/` against `SPEC/html/index.html`:

- All 8 layout/home ids present; 10 distinct `data-proto` values with identical counts (9 film cards) and identical order.
- Class strings per `data-proto` component: no missing or extra classes.
- Head parity: Tailwind CDN, fonts, `@theme` tokens, HTMX present in both.
- Text parity: identical apart from screen-reader-only film titles ("We Are Here:" ...) that the coming-soon cards emit on purpose.
- Drift fixed: document title read "Julián Martínez | Julián Martínez"; now title = "<product> | <tagline>" via `shared::PRODUCT_NAME` / `PRODUCT_TAGLINE`, with a title snapshot test (server) and product-name test (shared).
- Not verified: pixel rendering (headless browser unavailable in this environment). Static HTTP servers on 3311/3312 were stopped after the diff.

## Visual comparison (2026-11-02, headless Chromium via Playwright)

Screenshots at 375/768/1280px for app and prototype: `.gg/screenshots/{app,proto}-*.png` (gitignored).

Measured parity after fixes: body background, font family, hero `h1` size, section `h2` size, header/hero/grid boxes and horizontal-overflow flag are identical on both at all three widths.

Found and fixed:

- App rendered with no styles at first; the theme CSS block was replaced with a single escaped `@theme` string and the stray brace removed. `@import "tailwindcss"` was tried and reverted: it makes the CDN build fetch `/tailwindcss` (404) and only adds preflight.
- Mobile header wrapped into three lines at 375px and the prototype page scrolled horizontally (423px at 375px). Both now stack brand/nav below `md` and wrap nav links; no horizontal scroll at any width. DESIGN.md section 5 updated.
- Consent checkbox label rendered in the body font; now `font-mono` like the other form labels, in both prototype and app.

Remaining: screenshots show gradient posters only, as designed for placeholders.
