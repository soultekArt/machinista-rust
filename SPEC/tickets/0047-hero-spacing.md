# 0047 - Hero spacing follows the first-screen rhythm

Status: todo
Phase: prototype
Blocked by: none
Blocks: 0033
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `6rc96uip4qj05ie` (home-hero)

## Scope

The title sits too far from the header and the card too far down. Tighten the hero to a standard
first-screen rhythm while keeping the title centred between the header and the card:

- Header keeps its own padding; the hero's top padding drops so the title's cap height starts about
  one spacing step (24-32px at 1440, 16-24px at 390) below the header rule.
- The card moves up: the gap between the title block and the card shrinks, and the card no longer
  touches the fold — it keeps a bottom margin of one spacing step (24-32px).
- The title stays vertically centred in the space that remains between the header and the card; the
  three constraints (top gap, centring, bottom gap) are measured, not eyeballed.
- DESIGN.md section 3's hero rule records the two gaps.

## Acceptance tests

- Measured at 1440x900 and 390x844: title's top is 24-32px (desktop) / 16-24px (mobile) below the
  header; card's bottom is 24-32px above the fold; title centre within 8px of the gap midpoint.
- Header + hero still fill exactly one viewport; no horizontal scroll at 320.
- `npm run prototype` stays 27/27.

## Outcome

(pending)
