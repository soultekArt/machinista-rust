# 0012 - Subscribe backend

Status: todo
Blocked by: 0007, 0005, 0010
Blocks: none

## Scope

- PocketBase `newsletter` collection (e-mail unique, source, created) via migration.
- `POST /subscribe` (HTMX): validate e-mail, insert via server-side admin proxy, return success fragment or error fragment with `aria-describedby`.
- Prototype shows the same fragments first (ticket 0010).

## Acceptance

- Tests: invalid e-mail → 422 fragment, duplicate → friendly message, success → confirmation; no token or e-mail leaked to logs.
