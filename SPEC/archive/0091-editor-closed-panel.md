# 0091 - Editor closed by two lines that meet the footer

Status: done
Phase: prototype
Blocked by: none
Blocks: 0092
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 17, comment `s2l7wjkl2s9c6zl` (`manage.editor`)

## Scope

The editor is bounded as a panel: vertical rules on both sides, both running down to the footer's top
line.

- A **right separator**: the content column (the form) draws a 1px `brut-border` rule on its right
  edge, matching the rail's line. Left line (rail's right border), right line (content's right border).
- **Both lines reach the footer**: in the editor state the page sheds its bottom padding, the editor
  and its row stretch (`flex-1`), and the columns keep their full height, so each vertical line ends
  exactly on the footer's top border. The cards (login/setup) keep their centred layout and padding.
- Nothing else moves: the content insets, the corner at the top (0083/0084), the save panel, the
  groups and the rail behaviour stay as they are.
- DESIGN section 3's CMS paragraph records the closed panel and where the lines stop.

## Acceptance tests

- At 768/1280: the form's right border is 1px `brut-border`; the rail's bottom and the form's bottom
  equal the footer's top (`footerTop`) at both widths; the editor state's bottom padding is 0.
- At 375 (rail as a row) there are no vertical rules, the form keeps its width and no bottom gap is
  introduced.
- Login and setup keep their current padding and centred card.
- `npm run prototype`, `npm run shots` and `npm run css:check` green; screenshots at 375/768/1280 in
  the Outcome; DESIGN section 3 updated.

## Outcome

Done (2026-11-19). `SPEC/html/manage.html`:
- the form draws a 1px `brut-border` rule on its right edge, mirroring the rail's line;
- `#manage-editor` and its row are `flex-1`, and the page sheds its bottom padding in the editor
  state (`page.style.paddingBottom = 0`), so both vertical rules run from the top of the columns to
  the footer's top line. The login/setup cards keep their padding.

Measured at 768/1280: rail box 32..256 / 96..320 and form 256..736 / 320..1184, both ending at
bottom 851 = `footerTop` 851; form right border 1px; page bottom padding 0. At 375 the rail is a row,
the form has no vertical border and there is no bottom gap. `npm run prototype` 34/34,
`npm run shots` 12/12, `npm run css:check` 0. Screenshots:
`/tmp/opencode/0091-columns-{375,768,1280}.png`.
