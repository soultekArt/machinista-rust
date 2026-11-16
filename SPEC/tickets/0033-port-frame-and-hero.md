# 0033 - Port the Soultek frame and hero to Dioxus

Status: review
Phase: implement
Blocked by: 0031
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`

## Scope

- `crates/web/src/pages/home.rs`: the hero, translated class for class from the prototype.
- `crates/web/src/layout.rs`: Soultek header (wordmark + Get in touch) and footer identity; drop the
  `/about` route from `app.rs` and `shared::NAV`.
- `crates/web/tailwind.css`: the two fonts and any token the prototype introduced.
- `shared`: product name/author for Soultek; identity constants the footer uses.
- Images from `/static/soultek/...`; no hotlinks.

## Acceptance tests

- Failing test first: a render test asserts `#home-hero`, `#hero-title` and `#hero-subtitle` exist
  with their `data-proto` values.
- `cargo test -p web` in both feature sets; clippy `-D warnings`.
- `/about` returns 404; the nav has one entry.

## Outcome

The frame and hero are Dioxus: `layout.rs` carries the header (logo + booking link), the
listen band, the newsletter grid and the notice; `pages/home.rs` carries the hero. `/about` was
removed from the router and answers 404 (checked live). `shared` holds the Soultek identity, the
single nav entry, the four listening links and the new PWA copy. Both test sets pass; clippy clean.
