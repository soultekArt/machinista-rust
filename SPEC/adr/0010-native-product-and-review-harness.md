# 0010 - The native product and the web review harness share one repository

Status: accepted (2026-12-06); amended by 0012 (2026-12-19) and 0014 (2026-12-20)

## Context

This repository started as a web-app template: a Dioxus fullstack application served the product
page, the review shell, Inspect and `/manage`. Machinista is a native Linux application with a USB
HID controller, a real-time audio engine and a project file format. It has no desktop GUI and its
browser page is a later milestone. Keeping the product in the web template would either force the
native engine into a web process or strand the review workflow.

## Decision

One Cargo workspace holds two independent layers:

- **Product:** `crates/machinista-core`, `crates/machinista-controller`, `crates/machinista-audio`
  (from Milestone 1), `crates/machinista-testkit` and `crates/machinista-app`, producing the
  `machinista` binary. These crates never depend on `crates/web` or `crates/shared`.
- **Review harness:** the template's `crates/web` and `crates/shared` stay as development tooling.
  They serve the HTML prototypes, the Inspect sidebar, PocketBase comments, `/manage` and the
  browser checks. They never depend on `machinista-*` and are not part of the native binary or its
  release artifacts.
- **Shared visual source:** `SPEC/html/` holds the prototypes for both layers. The review home is a
  Dioxus page; the controller probe is a pixel-exact HTML spec whose ids map to native modules
  (DESIGN.md section 3).
- The native product opens no network listener. The review harness binds localhost and remains a
  development tool.

## Consequences

- The product is one binary with no Python, C++ or web runtime; the review loop is preserved.
- Two build paths coexist: `cargo build -p machinista-app` for the product, the existing
  `cargo build -p web --features preview` plus `npm run check` for the harness. CI gates both.
- `npm run check` proves the review home against its prototype; `probe.html` is checked by
  `npm run prototype` because no product app frame can match a 256x64 HID display.
- The template modules in `preview/`, `manage/`, `serve.rs` and `content.rs` stay template-owned and
  are not edited to fit Machinista.
- The browser-page milestone can replace the harness's home placeholder with the real page without
  touching the native crates.

## Alternatives

- Separate `machinista-rs` repository: cleaner product tree, but loses the prototype/comment loop and
  the existing browser checks. The owner chose one repository on 2026-12-06.
- GPUI for the product UI: rejected on 2026-12-06; it cannot serve the HTML review loop and the MVP
  has no desktop GUI.
- Making the Dioxus app the product now: pulls the deferred browser milestone into the hardware
  spike and contradicts FEATURE.md's milestone order.
