# 0013 - Nav routes

Status: todo
Blocked by: 0011
Scope change 2026-11-02 (ticket 0015): nav is Home + About only, so only `/about` remains. `/films`, `/screenings`, `/contact` are dropped.
Blocks: none

## Scope

- `/films`, `/about`, `/screenings`, `/contact` with prototype files first, then Rust; each returns `hx-boost` fragments.

## Acceptance

- Each route has a prototype id set in DESIGN.md section 3 and a matching Rust component.
