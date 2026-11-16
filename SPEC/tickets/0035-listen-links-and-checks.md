# 0035 - Listening links, footer identity and the browser checks

Status: todo
Phase: implement
Blocked by: 0034
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`

## Scope

- `#listen-links` in the footer (or under the card, as the prototype shows) with the four external
  links and `rel="noreferrer"`.
- Footer: © 2025 Soultek, the newsletter section, no filmmaker copy left.
- `e2e/checks.json`: new measured ids (hero, title, subtitle, card, listen links).
- Delete the filmmaker's `hero-dust-road.png` reference and any unused template copy.

## Acceptance tests

- `npm run check` 39/39 with the new selectors; `npm run shots` writes three widths.
- No reference to the filmmaker identity remains in the app, the prototype or `shared`.
- Every link opens the right destination; Instagram/label text is visible, not icon-only.

## Outcome

(pending)
