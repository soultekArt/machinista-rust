# Plan 0002 - Demo project: Julián Martínez portfolio

Status: in progress
Date: 2026-11-02
Source: mockup `SPEC/assets/demo-julian-martinez.jpeg`, DESIGN.md sections 2 and 7

## Goal

Validate the whole loop on one real-looking site: mockup → reconciled DESIGN.md → home prototype → human review → Rust implementation → preview comparison → subscribe backend.

## Decisions

- Home view only for the first pass; other nav routes become tickets.
- Dark Brutalism (see DESIGN.md section 7): monochrome chrome, primary as interaction signal, moderate scale.
- Images: local placeholders in `SPEC/assets/`, no hotlinks.
- Subscribe form included, prototype first, PocketBase `newsletter` collection.

## Ticket graph

| Ticket | Title | Blocked by |
| --- | --- | --- |
| 0007 | Home prototype with stable ids | 0006 (done) |
| 0010 | Interactive states in prototype (hover, loading, error) | 0007 |
| 0011 | Implement home in Rust (layout, hero, film grid, footer) | 0007 |
| 0012 | Subscribe backend: PocketBase `newsletter` + `POST /subscribe` | 0007, 0005 |
| 0001-0005, 0008 | Preview mode / inspect / comments infra | - |
| 0013 | Nav routes: Films, About, Screening Events, Contact | 0011 |

## Out of scope

CMS for films, admin UI, real film assets, PWA manifest.
