# 0033 - Port the Soultek frame and hero to Dioxus

Status: done
Note: Prototype round 6 (0047): the title sits under the header and the card fills the rest of the screen; re-opened.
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

Re-opened and finished for prototype round 6 (0047). The hero is the prototype's: `#hero-title` is
the section's first child under the header (`gap-6`, `pt-6 pb-6`), one line of `PRODUCT_TAGLINE`, no
subtitle; the card row takes the remaining height (`flex-1 min-h-0`) with the card bounded by
`h-[calc(100vh-15rem)]` and its 827:1470 ratio. Markup is asserted by an SSR render test
(`dioxus-ssr` is now a dev-dependency), and `npm run check` measures 12/12 with `#home-hero` and the
card identical to the prototype at 375/768/1280.

Re-opened and finished for prototype round 7 (0050/0049). The title carries the prototype's
`[word-spacing:0.3em]` and the `clamp(1.5rem, 7.2vw, 4rem)` line, and the card row is the
`[container-type:inline-size]` the expansion measures against (`100cqw`). Evidence: the render tests
`the_title_carries_the_prototypes_gap_and_clamp` and `the_card_row_is_the_expansions_container`;
`npm run check` 12/12 app + 28/28 shell; `npm run card-video` 19/19.
