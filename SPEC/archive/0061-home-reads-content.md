# 0061 - The home page reads content

Status: done
Phase: implement
Blocked by: 0057, 0059
Blocks: 0063
Plan: `SPEC/plans/0055-content-editing.md`

## Scope

- Load the home page's content server-side (a Dioxus loader/server future that dehydrates into the
  client, so hydration sees the same values) and pass it to the hero, the card, the nav, the
  newsletter and the listen list.
- Fields: hero title; card image (media URL), alt and label (the accessible name); video id (embed
  URL); the four listen URLs; contact email; newsletter body. Everything else stays static.
- No rows → the exact current page; PocketBase down → the same defaults and a logged warning.
- The card image falls back to `/static/soultek/card-the-dancer.png`; an override uses
  `/content/media/home/card.image?v=<updated>`.
- Tests: refactor the components to take the content (or a context); render with defaults and with
  every field overridden; assert the ids/`data-proto` are unchanged, the embed URL uses the id, and
  the image src, nav email, listen hrefs and newsletter body follow the content.

## Acceptance tests

- With no rows the page renders identically to today (the existing checks stay green).
- With every field overridden the page shows them and keeps every id and `data-proto`.
- A PocketBase outage at render yields the defaults, not an error page.
- `cargo test -p web` both feature sets; `npm run check` green.

## Progress

The components are content-ready: `Home`, `CardVideo`, `Header`, `ListenLinks` and `Footer` read
`shared::content::Content` from context (`try_consume_context`, so a render without a provider uses
the registry's defaults), `embed_url` takes the video id, and `Content`/`Value` are serializable for
a loader. A render test proves the home shows a provided title/image with every id and `data-proto`
unchanged; the existing default render tests still pass.

The loader is wired: `Shell` holds a `Signal<Content>`, renders the static fallbacks, and loads the
saved content once after hydration through the `load_content` server function; every component
(header, home, card, listen, footer) reads the signal, so all 11 fields update together. Verified in
the frame: a saved `hero.title` appears after load, the card still flips (hydration intact), no
console errors, and reset returns the default.

Deviation resolved: the SSR loader is now the blocking read + embedded JSON described below.

## SSR restored (drift fix)

The client-only load is gone. `content_blocking` (ureq, server feature) reads the page's rows
synchronously during SSR, merges them with the registry and caches the result; the layout embeds
the resolved content as a JSON script (`#content-data`) and the client hydrates from that same JSON
(`read_embedded_content`), so there is no suspense, no flash and crawlers see the saved values.
`invalidate` clears both the async (/manage, Inspect) and the blocking (SSR) caches.

Verified with a saved `hero.title`: the frame's SSR HTML contains the JSON and the value, Playwright
shows it with no console errors, and the content-editing/card-video/`npm run check` suites stay
green. The earlier hydration failure only affected the SuspenseBoundary loader; this path has no
suspense.

## Outcome

Done (2026-11-20). `content_blocking` (`crates/web/src/content.rs`, ureq behind the `server`
feature) reads the page's `page_content` rows during SSR, merges them over the registry defaults and
caches the result for `CACHE_TTL` in a second, blocking cache; `layout.rs` embeds the resolved
content as `#content-data` and `read_embedded_content` hydrates the client from that JSON, so the
saved values are in the first HTML (no suspense, no flash, crawlers see them). Header, home, card,
listen and footer read the `Signal<Content>` context, and `try_consume_context` keeps a render
without a provider on the registry defaults. No rows renders today's page; a PocketBase outage
renders the same defaults with a `tracing::warn!`. `the_home_renders_saved_content` pins a provided
title, media URL and video id with every id and `data-proto` unchanged, and
`invalidate` clears both caches on a save or reset. Both test sets, `npm run check` and the
content-editing/card-video suites green; checked live in the frame (saved title shown, then reset
back to `ImMoRtAL MemORIES`).
