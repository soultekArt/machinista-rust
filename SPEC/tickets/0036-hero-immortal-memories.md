# 0036 - Hero reads ImMoRtALMemORIES

Status: review
Phase: prototype
Blocked by: none
Blocks: 0033
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `p80vpl1bife6ehy` (home-hero)

## Scope

- `SPEC/html/index.html`: `#hero-title` becomes **ImMoRtALMemORIES** (exact casing, one line);
  `#hero-subtitle` ("Le voyage de Soulcito") is removed.
- `SPEC/DESIGN.md` section 3: drop the `hero-subtitle` row, keep `hero-title`.
- Section 1/7 wording: the site's title is `ImMoRtALMemORIES`; "Soultek" stays the wordmark.

## Acceptance tests

- The prototype has one `h1` reading `ImMoRtALMemORIES`, no subtitle element.
- The title does not overflow at 375px (wraps or scales within the viewport).
- Every `data-proto` id in DESIGN.md section 3 still exists in the prototype.

## Outcome

Hero is one line, `ImMoRtALMemORIES`, at `text-[clamp(1.5rem,7.5vw,4rem)]` (fits 320px); no subtitle element. DESIGN.md dropped the `hero-subtitle` row.
