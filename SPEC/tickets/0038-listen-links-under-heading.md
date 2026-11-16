# 0038 - Listen links under the heading

Status: review
Phase: prototype
Blocked by: none
Blocks: 0035
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `wxqrgp302owpml6` (listen-links)

## Scope

- `SPEC/html/index.html`: `#listen-links` stacks — the "Listen" heading on its own line, the four
  links directly beneath it, left-aligned, wrapping on narrow screens.
- No right-aligned row and no `justify-between` in that block.
- `SPEC/DESIGN.md` section 3 component rule updated to say the links sit under the heading.

## Acceptance tests

- At 1280 and 375 the links begin below the heading, sharing its left edge.
- The list wraps without horizontal scroll at 375.
- Links stay external and labelled; `npm run prototype` still passes.

## Outcome

Listen heading and links stack, left-aligned on the container edge; links wrap at 390px with a 44px touch height.
