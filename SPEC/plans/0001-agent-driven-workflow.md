# Plan 0001 - Agent-driven prototype-first workflow

Status: proposed
Date: 2026-11-02
Source: `INIT.md`

## Goal

Turn this template into a workflow where a visual design becomes a reviewed HTML prototype, then a Rust implementation, with every review comment traceable from prototype element to Rust component.

## Decisions taken

- Preview/prod split via cargo feature `preview` (prod binary has no review code). A runtime `APP_MODE` env var is used only for the preview server's configuration, not for compilation.
- Dev-only PocketBase comment collection created by a PocketBase migration in the repo, applied on container start.
- Skills live in `.claude/skills/`, checked against `SPEC/WORKFLOW.md`.
- This first change is documentation only.
- Demo project for validating the workflow: Julián Martínez portfolio, mockup in `SPEC/assets/demo-julian-martinez.jpeg`, home view first (plan 0002).
- DESIGN.md section 2 is the template's default Brutalism design system (Darker Grotesque/JetBrains Mono, primary #DD614C, square shapes, hard borders). Prototype and Maud must share the same token class names (`brut-*`) in a Tailwind config.

## Architecture

```
SPEC/html/*.html  ──(preview route)──►  browser
        ▲                                   │ Inspect comment
        │                                   ▼
   apply-comments skill  ◄── PocketBase `prototype_comments` (+ `prototype_threads`)
        │
        ▼
crates/server/src/views + routes (data-proto="view.component")
        │
        ▼
preview compare ──► validated
```

### Preview mode (feature `preview`)

- `APP_MODE=preview` default in compose for the dev service; prod image built with `--no-default-features`.
- Top bar (single Maud component in `src/views/preview_bar.rs`, compiled only under the feature):
  - **Prototype** - toggles an iframe pointing at `/__preview/prototype/<view>` which serves `SPEC/html/<view>.html` (whitelisted names, read-only, `text/html`).
  - **Inspect** - loads `GET /__preview/inspect.js`, a right sidebar listing comments for the current view, element picker (click → nearest ancestor with `[id]` or `[data-proto]`), textarea, save.
- Comments API (feature-gated): `POST /__preview/comments`, `GET /__preview/comments?view=` proxied server-side to PocketBase with an admin token from env. Browser never sees the token.
- Prod: routes and bar are behind `#[cfg(feature = "preview")]`; `/__preview/*` returns 404 and there is no top bar.

### PocketBase collections (migration)

`prototype_comments`: `view` (text), `element_id` (text), `proto_path` (text, `data-proto`), `body` (text), `status` (select: open/in-progress/prototype-ready/implemented/validated/wontfix), `ticket` (text, optional), `created`/`updated` (built-in).
`prototype_threads` (optional, phase 2): `comment` (relation), `body`, `role` (human/agent).

API rules: list/create allowed only to admin (server proxy), so nothing is world-writable.

### Packaging

- `Containerfile` copies `SPEC/html` into the image (dev only concern, harmless in prod).
- Compose gets two app targets: `app` (prod, no default features) and `app-preview` (feature `preview`, env token).

## Risks

- Tailwind CDN classes must match between prototype and Maud - mitigated by rule 4.4.
- PocketBase version drift in `ghcr.io/muchobien/pocketbase` - pin a tag, migrations file kept in `pocketbase/pb_migrations`.
- `.dockerignore` does not exclude `SPEC/`, fine because prototypes are intentionally shipped in preview images.

## Tickets

0001 mode switch, 0002 prototype route, 0003 preview bar, 0004 inspect picker + comments API, 0005 PocketBase migration + compose service, 0006 DESIGN.md questionnaire, 0007 prototype with ids, 0008 prod stripping + build targets, 0009 skills.

## Out of scope now

Native app bundling (PWA evaluation only), multi-user review without auth, comment notifications.
