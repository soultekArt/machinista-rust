# 0026 - Hero author name from review comment

Status: done
Blocked by: none
Blocks: none
Source: review comment `8kinf1x09iy4ado` (run r001, view `index`, element `home-hero`) -
"Replace the name of the Author by: Robert Banziziki"

## Scope

- Prototype first: `SPEC/html/index.html` hero `<h1 id="hero-name">` (line 46) carries the name.
- Rust: `crates/server/src/routes/home.rs` hero, `data-proto="home.hero"`.
- Name is project identity: the value belongs in `crates/shared` (a single constant), not inline in
  the view, so the page title and hero cannot drift.

## Open question

"What is the author's name?" - answered as "Robert Banziziki" by the comment; confirm it is the full
public spelling (accents, surname form) before `validated`.

## Acceptance tests

- Prototype and app render the same name (existing `npm run check` parity compares the hero).
- One constant holds the name; no literal in `views`/`routes`.

## Outcome (2026-11-02)

- `shared::AUTHOR_NAME = "Robert Banziziki"`; `PRODUCT_NAME` aliases it, so hero, header, title and
  copyright all read one constant. Prototype title/header/copyright updated to match.
- Tests: `the_hero_renders_the_author_from_shared`, `document_title_matches_the_prototype` (snapshot
  moved with the prototype). Gate: fmt, clippy, tests (31/34), `npm run check` 12/12 + 24/24.
- Identity is one block in `shared`: `AUTHOR_NAME`, `CONTACT_EMAIL`, `CONTACT_PHONE_DISPLAY/HREF` and
  `SOCIAL_LINKS`. The footer renders them; `views`/`routes` hold no identity literal. The prototype
  mirrors the same strings, so both frames match (`npm run check` 12/12).
- Test `the_footer_renders_the_shared_contact_and_no_old_identity` pins it: the shared email/phone are
  rendered and no demo identity survives. Screenshot `e2e/screenshots/app-1280.png` reads
  `soul.tek.music@gmail.com`.
- Comment `8kinf1x09iy4ado`: `implemented` → `validated` (human, "consider the task done") → `archived` via `POST /__preview/comments/:id/archive`.
- Settled by the human: demo values are fine (2026-11-02), so no confirmation is pending. The email was `soul.tek.music@gmail.com` (the repo's git identity) because no other contact for
  Robert existed in the project; the phone is unchanged (`+33 6 12 34 56 78`), and `SOCIAL_LINKS` are
  placeholder handles under Robert's name - all acceptable as demo data.
