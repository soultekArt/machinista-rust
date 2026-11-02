# 0014 - Apply review comment: scrim behind coming-soon status labels

Status: in-progress
Blocked by: none
Blocks: none
Source: PocketBase `prototype_comments` record "Status labels sit on light posters and are hard to read; add a dark scrim behind them." on `#coming-soon-heading` (`home.coming-soon`), left in the live preview instance on 2026-11-02.

## Scope

1. Prototype first: `SPEC/html/index.html`, give the status label a readable backdrop without adding colour.
2. Implement in Rust (`views/film_card.rs`) with the same classes.
3. Validate by comparing the running preview app against the prototype.

## Acceptance

- Status label rendered over a dark scrim in prototype and app, classes identical.
- Contrast of the label against its scrim at least WCAG AA for small text.
- Visual comparison recorded before the comment is set to `validated`.

- PocketBase comment `r1eqpe5ii1bdohi`: `validated` (human, 2026-11-02), archived 2026-11-02 under run `r001`.
