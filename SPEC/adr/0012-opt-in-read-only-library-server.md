# 0012 - Opt-in read-only library server in the native binary

Status: accepted (2026-12-19); amends 0010

## Context

ADR 0010 kept the native product free of a network listener and left the browser page to the
Dioxus review harness. Milestone 2 (FEATURE.md sections 9 and 12) starts the browser page server
with a read-only library, and the original app's library page is the product's file-management
surface for later milestones. Moving the browser library into the review harness would either
make the product depend on development tooling or leave the real page outside the product.

## Decision

- The native binary gains one explicit command, `machinista serve`, backed by a new
  `machinista-web` crate. `run` and every other command still open no listener.
- In Milestone 2 the server binds loopback (`127.0.0.1`) only; a non-loopback bind is refused
  until LAN access and `X-Machinista-Token` authentication arrive with the editable browser page
  in Milestone 4.
- The server serves only read-only routes: sources/list, sample preview/download with HTTP
  Range, project list/JSON download and preset list/download. There are no upload, edit, move or
  delete routes in this milestone.
- The page is translated from `SPEC/html/library.html` in `crates/machinista-web` and embeds the
  shared files from `SPEC/assets`; the crate depends on `machinista-core` and never on
  `crates/web` or `crates/shared`.

## Consequences

- ADR 0010's "no network listener" statement now applies to `run` and the non-server commands;
  `machinista serve` is the documented exception.
- Packaging must include the embedded page assets; `machinista serve` is a shipped product
  command, so the prototype review and browser checks cover the native page as well as the raw
  prototype.
- The review harness stays development tooling and keeps serving only the prototypes, comments,
  `/manage` and its own browser checks.

## Alternatives

- Keep the browser library in the Dioxus review harness: rejected because it would either ship
  the template harness or strand the product page in dev tooling.
- A separate daemon/process: rejected for Milestone 2; one binary already owns the state and
  library, and read-only local HTTP needs no isolation.
- Enable LAN access and token auth now: deferred to Milestone 4 with the editable page so this
  milestone ships the smallest safe read-only surface.
