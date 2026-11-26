# 0003 - One prototype home, translated into Rust

Status: accepted (2026-11-02; amended 2026-11-25)

## Context

Earlier drafts had both an intermediate HTML copy under `crates/` and a demo view, so prototype and
app could drift silently.

## Decision

`SPEC/html/<view>.html` is the only visual source. Rust views in `crates/server/src/views` translate
it class for class and keep the same `data-proto` markers and element ids. `/assets` is served from
`SPEC/assets` in prod and preview, so prototype and app load the same images. A prototype is never
copied into `crates/`.

## Consequences

- Every rendered component carries `data-proto="<view>.<component>"`; the sequence must match the
  prototype and be non-empty.
- A prototype element `id` is the comment join key: renaming one orphans its comments.
- A page with no prototype still names one (`dashboard`), and `routes::home::tests::every_page_has_a_prototype`
  pins that every non-dashboard page has a `SPEC/html/<view>.html`.

## Amendment (2026-11-25)

The Rust views live in `crates/web/src/pages`, not `crates/server/src/views`. Shared files are served
at `/static`, because Dioxus owns `/assets`; the folder on disk is still `SPEC/assets`. The cited
`routes::home::tests::every_page_has_a_prototype` test went with the Maud tree; the Dioxus
replacement is the route -> page -> prototype guard in ticket 0100 (plan 0097), not a route-module
test.
