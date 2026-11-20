# 0092 - Editor closed panel wired

Status: done
Phase: implement
Blocked by: 0091
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0091 (comment `s2l7wjkl2s9c6zl`)

## Scope

- `crates/web/src/pages/manage.rs`: the editor derives 0091's panel in Rust — the form carries the
  right border (`md:border-r md:border-brut-border`), `#manage-editor` and its row stretch (`flex-1`),
  and the page section drops its bottom padding while the editor is showing (the cards keep theirs).
  The bottom padding is conditional on the view: the Rust sets it per state, not via a script.
- The vertical rules end on the footer's top border at 768/1280; at 375 the rail is a row and there
  are no vertical rules.
- No change to the rail, the group insets, the corner or the save panel.
- Render test: the form carries the right border class, the editor/row carry `flex-1`, and the editor
  state's section carries the zero bottom padding (while the login render keeps its padding).

## Acceptance tests

- At 768/1280 the form's right border is 1px `brut-border` and both columns' bottom equals the
  footer's top; the app matches the prototype (screenshots in the Outcome).
- At 375: no vertical rules, no horizontal scroll, the editor keeps its top spacing.
- Login/setup renders keep their padding and centred card.
- `npm run check`, `npm run content-editing`, `npm run card-video`, `npm run css:check`, fmt, clippy
  and both test sets green.

## Outcome

Done (2026-11-19). `crates/web/src/pages/manage.rs`: the editor state renders
`pt-10 md:pt-16 pb-0 …` on the page section (the cards keep `py-10 md:py-16`), `#manage-editor` and its
row are `flex-1`, and `#manage-form` carries `md:border-r md:border-brut-border`. The render test
failed first on the missing right border, `flex-1` columns and `pb-0`, and the login test now pins that
the cards keep their padding.

Live (signed-in `/manage`, 375/768/1280): at 768/1280 the rail and the form both end at bottom **864 =
footerTop 864**, the form's right border is **1px**, and the page's bottom padding is **0**; at 375 the
rail is a row, the form has no vertical border, and its bottom still meets the footer. Screenshots:
`/tmp/opencode/0092-live-{375,768,1280}.png`.

Gates: fmt 0, clippy 0, prod tests 53, all-features 59, `npm run check` 12/12 + 34/34,
`content-editing` ok, `card-video` ok, `css:check` 0.
