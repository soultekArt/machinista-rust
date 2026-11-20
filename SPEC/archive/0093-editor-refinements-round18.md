# 0093 - Editor refinements: padding, slimmer rail, no save toast, red fading error

Status: done
Phase: prototype
Blocked by: none
Blocks: 0094
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 18, comments `kfap2snmcpkytd7` (right separator padding), `hgzgqzaiemx28wo`
(rail width), `lhuxvq0b17bjk3k` (no save toast), `9xa5mazj35memet` (error text)

## Scope

Four refinements to the editor's chrome, all in `SPEC/html/manage.html`:

- **Right separator padding.** The content column keeps the same inset from the right rule as from the
  left one: the form gains `md:pr-10` (mirroring the groups' `md:pl-10`), so fields never touch the
  right line.
- **Slimmer rail.** The open rail halves: `md:w-28` (112px; was `md:w-56`), keeping the label, the
  toggle and the Home row readable. The collapsed strip stays `md:w-16` (44px target).
- **No save toast.** A successful save shows only the green button (800ms → grey); the toast is not
  used for it. Reset and upload keep their toasts (they have no other confirmation).
- **Red fading error.** `#manage-error-line` loses its box: red text in the danger token, no border or
  padding, and it fades out after the same 800ms as the button's green (then the line is empty and
  hidden). The button stays dirty meanwhile.
- DESIGN section 3: the rail width and the error-line rule; the save confirmation is the button, not a
  toast.

## Acceptance tests

- At 768/1280 the rightmost field/panel keeps ~40px from the right rule; the rail measures ~112px open
  and 64px collapsed; content, corner and footer join unchanged.
- Saving shows no toast at the top (the toast element stays hidden); the button is green for ~800ms
  then grey. Reset/upload still toast.
- The error line shows red text (danger token), no border, and disappears after ~800ms.
- `npm run prototype`, `npm run shots`, `npm run css:check` green; screenshots at 375/768/1280 in the
  Outcome.

## Outcome

Done (2026-11-19). `SPEC/html/manage.html`:
- `#manage-form` gains `md:pr-10`, mirroring the groups' `md:pl-10`: the fields and the closing panel
  keep 41px from the right rule (1px border + 40px).
- the rail pane is `md:w-28` (112px) open and stays `md:w-16` (64px) collapsed; the toggle script
  swaps the same two classes. At 112px the label, the toggle and the Home row still fit (no overflow);
  at 64px the label and the list fold away.
- a successful save shows only the button: the submit handler and the `editor-saved` state no longer
  call the toast. Reset keeps its toast, and the file input now toasts "Artwork uploaded..." like the
  app does (the prototype had no confirmation for it).
- `#manage-error-line` is `text-brut-danger` with no border, no padding and `transition-opacity
  duration-150`; it shows on `editor-error`, stays 800ms (the button's clock), fades over 150ms, then
  empties and hides. The button stays `dirty` throughout. Measured: opacity 1 at 120ms, hidden by
  ~900ms, `#manage-save` still `dirty`.

Measured at 768/1280: rail box 32..144 / 96..208 (112px), form 144..736 / 208..1184, first field's
right edge 695 / 1143, both columns ending at bottom 851 = `footerTop`; page bottom padding 0. At 375
the rail is a row, the form has no vertical rules, no right inset and no horizontal scroll.
`npm run prototype` 34/34, `npm run shots` 12/12, `npm run css:check` 0. `consistency.mjs` on the
editor state reports the same FAIL set as the pre-change page at 1280 and 768 (and fewer at 375);
every remaining one is recorded in DESIGN.md section 8.

DESIGN.md section 3 records the rail's 112px, the matching right inset, the save confirmation being
the button (toast for reset/upload) and the red fading error line; section 8's `text-contrast` row now
says `brut-danger` on the panel (4.3:1). Screenshots:
`/tmp/opencode/0093-{editor,error-live,saved-live}-{375,768,1280}.png` and
`/tmp/opencode/0093-collapsed-{768,1280}.png`.
