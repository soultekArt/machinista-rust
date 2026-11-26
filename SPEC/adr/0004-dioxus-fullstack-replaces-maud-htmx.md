# 0004 - Dioxus fullstack replaces Axum + Maud + htmx

Status: accepted (2026-11-16; amended 2026-11-25)

## Context

The template rendered HTML with Maud on Axum and added interactivity with htmx (`hx-boost`, `hx-post`,
fragment responses). FEATURE.md asks for rust-ui components and Tailwind. rust-ui is a copy-paste
registry for Dioxus; it has no Maud output. Its Tailwind v4 classes were the reason for the change.

## Decision

Dioxus 0.7 fullstack is the view and routing layer. Components are copied from rust-ui into
`crates/` as Dioxus RSX. Server functions replace the htmx form posts. Plain Axum handlers remain
only for `/assets`, `/sw.js`, the PWA manifest, and the preview routes that serve the raw prototype.
htmx is removed.

## Consequences

- Maud, `is_htmx` fragment logic and `hx-*` attributes are deleted; DESIGN.md section 6 is replaced.
- The `preview` feature (ADR 0001) still gates every review route and component.
- The prototype (`SPEC/html`) stays the visual source (ADR 0003). Dioxus views translate it; the
  prototype's `id` and `data-proto` ids still join comments to code.
- The prototype HTML no longer loads htmx or the Tailwind CDN; it links the built Tailwind CSS.
- Migration cost is paid once, in plan 0029 phase B; later features are written in RSX only.

## Amendment (2026-11-25)

The shared folder is served at `/static`, not `/assets`. Plain Axum handlers remain for `/static`,
`/sw.js`, `/__health`, `/manage/*` and `/content/media/*`, plus the preview routes that serve the raw
prototype; the manifest is a static file and the subscribe write is a Dioxus server function, not an
Axum handler. The `/about` route was removed with the one-page Soultek run and answers 404.
