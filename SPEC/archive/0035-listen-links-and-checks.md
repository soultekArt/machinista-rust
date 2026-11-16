# 0035 - Listening links, footer identity and the browser checks

Status: done
Note: Prototype round 6 (0046): the listening marks are white and stacked above their labels; re-opened.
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

Re-opened and finished for prototype rounds 5-6 (0046). `layout.rs` gained a `ListenLinks`
component that mirrors the prototype exactly: the heading with the list directly beneath it, each
item a stacked external link (brand mark above the label, `flex-col items-center`), the mark drawn
white with `brightness-0 invert` at `size-6`, hover turning mark and label tan together, 44px touch
height and the accessible name carried by the label (`alt=""`, `aria-hidden` on the mark). Render
tests pin the marker count, the white filter and the stacked slot.

The footer comparison also found stale template copy in the app: the section heading read
"Subscribe Form" (`text-2xl font-bold`) and the form carried `md:col-span-2`, which pushed it under
the newsletter instead of beside it. It now matches the prototype (`font-display text-xl`,
"Subscribe", no colspan), with a render test.

Evidence: `npm run check` 12/12 app + 27/27 shell, `npm run card-video` 12/12, `npm run
subscribe-states` 5/5.
