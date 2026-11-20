# 0095 - The section rules close the right corner too

Status: done
Phase: prototype
Blocked by: none
Blocks: 0094
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 19, comment `f3bqwut47iph0it` (`manage-section-hero`)

## Scope

In the editor, each group's top rule stops at the form's right padding (it ends 40px short of the
right vertical rule), so the left corner is closed at the rail's line while the right one is open.
Both corners close: the horizontal rules run the full width of the content column and meet the
vertical rule on each side, while the fields and the closing panel keep their 40px inset.

- Move the right inset off `#manage-form` (`md:pr-10`, added by 0093) and onto the column's contents:
  each section's summary and its grid, so `details#manage-section-*` keeps its full-width `border-t`,
  and `#manage-actions` takes an equivalent right inset itself.
- Nothing else moves: the rail (112px), the left inset, the save panel's box, the breadcrumb, the
  corner at the top and the columns meeting the footer's line stay as they are.
- At 375 nothing changes (no vertical rules, no inset); no horizontal scroll at any width.
- DESIGN section 3's CMS paragraph records that the rules close on both sides.

## Acceptance tests

- At 768/1280 each section's top rule touches both vertical rules: the rule's right edge equals the
  form's `right` (the right border), and its left edge the rail's line; the first field and the
  actions panel keep ~40px from the right rule.
- Both columns still end on `footerTop`; page bottom padding stays 0; the rail is still 112px open
  and 64px collapsed.
- At 375 the layout is unchanged (rules are row dividers, no vertical rules, no inset).
- `npm run prototype`, `npm run shots`, `npm run css:check` green; screenshots at 375/768/1280 in the
  Outcome; the consistency checker's FAIL set is not larger than before the change.

## Outcome

Done (2026-11-19). `SPEC/html/manage.html`: the 40px right inset moved off `#manage-form` onto the
column's contents — `md:pr-10` on each section's `summary` and grid, `md:mr-10` on `#manage-actions` —
so `details#manage-section-*` keeps its full-width `border-t`.

Measured: at 1280 the form is 208..1184 (1px right border) and each section's rule spans 208..1183, so
both corners close (left on the rail's line at 208, right on the rule at 1184); fields end at 1143
(41px from the form edge) and the panel is 248..1143. At 768: form 144..736, rules 144..735, fields
695, panel 184..695. Both columns still end at 851 = `footerTop`, page bottom padding 0, rail 112px
open / 64px collapsed. At 375 the rules are row dividers spanning 16..359 with no vertical rules, no
insets and no horizontal scroll; the layout is unchanged.

`npm run prototype` 34/34, `npm run shots` 12/12, `npm run css:check` 0. `consistency.mjs` on the
editor state reports the same counts as the 0093 page at 1280 (5 FAIL / 7 WARN) and 768 (27 / 2); at
375 it reports 6 FAIL / 10 WARN, the same set the page had before 0093 and stable across three runs
(the 0093 run's 3 / 4 was a lucky snapshot). No new check appears. The one not yet recorded,
`flush` on `#manage-actions` at 375 (the panel's last line meets the footer's rule because the editor
sheds its bottom padding), is now in DESIGN section 8 with the 0091 reason.

DESIGN section 3's CMS paragraph now says the section rules run the full column width and meet the
vertical rule on both sides. Screenshots: `/tmp/opencode/0095-editor-{375,768,1280}.png`.
