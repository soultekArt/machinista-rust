# 0017 - Inspect sidebar filters handled comments by status

Status: done
Blocked by: none
Blocks: none
Source: live feedback 2026-11-02: "after applying a comment the previous comments are still listed in preview".

## Scope

- The sidebar defaults to comments that still need action (`open`); an Open/All filter shows the rest.
- Server-side filtering: `GET /__preview/comments?view=` excludes `in_progress`, `prototype_ready`, `implemented`, `validated`, `wontfix`; `&closed=1` includes everything (nothing is hidden from PocketBase or the stored record).
- Status labels rendered in prose ("In progress", "Prototype ready") from keys that stay dash-free.

## Acceptance

- Default list shows only `open`; the filter switches to all with `aria-pressed` reflecting state.
- Handler test pins the filter expression.
- Verified live against the running container with 3 non-open comments.

## Outcome (2026-11-02)

- `routes::preview::list_filter` + `DEFAULT_HIDDEN_STATUSES`, test `default_filter_hides_handled_comments`.
- `inspect.js`: `scope` state, Open/All chips, status labels, empty state ("No open comments.").
- Live: default `index · 0 open` -> "No open comments."; All -> 3 comments with labels Won't fix / Validated (screenshots `e2e/screenshots/inspect-all.png`).
- Checks: `cargo test -p server --features preview` 17 + 2 + 3 passed; default 9 + 2 + 3; `npm run check` 12/12 + 3/3.
