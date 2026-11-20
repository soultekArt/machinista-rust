# 0074 - Cards: the error message without the red box

Status: done
Phase: prototype
Blocked by: none
Blocks: 0075
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 12, comments `0fr2wd0hpsluy51` (`#manage-login`), `4xra04cmglsbttm` (`#manage-setup`)

## Scope

Both cards (`/manage` sign-in and first-run setup) style their error line as a bordered red box today
(0071 added the reserved slot around it; the box itself predates that). The reviewer wants the box
gone and a quieter, minimalist error: the message stays, the enclosing border and padding box do not.

- `SPEC/html/manage.html`: `#manage-error` and `#manage-setup-error` render as plain text — no
  `border-2 border-brut-danger`, no box padding/background. Pick the text colour from the design
  tokens (a red-family text token, or the muted/primary pair) and say in the ticket's Outcome which
  one and why; the error must stay legible on the card's surface and meet contrast.
- The reserved slot from 0071 stays exactly as it is: the card's box and the submit button do not
  move when the message appears, and `hidden` still removes it from the accessibility tree
  (`role="alert"` unchanged).
- Both prototype states (`Sign in · error`, `Setup · error`) show the new treatment.
- Ids and `data-proto` values are unchanged; rename nothing.

## Acceptance tests

- The two prototype error states show the message as plain text: no `border-brut-danger` and no
  `px-3 py-2` box on either error paragraph; the text colour is a design token.
- With the error shown and hidden, each card's bounding box and the submit button's position are
  identical (measure at 375/768/1280).
- `role="alert"` and the `hidden` attribute keep working; the message is not announced when hidden.
- Ids `#manage-error`, `#manage-setup-error` and their slots are unchanged; screenshots at
  375/768/1280 in the Outcome.

## Outcome

Done (2026-11-18). Both cards' error line is plain text: a mono tan `Error` label leads the sentence
in body text, and the 2px `border-brut-danger` box with its padding is gone. 0071's reserved slot is
untouched (`min-h-[60px] md:min-h-10` on login, `min-h-20 md:min-h-[60px]` on setup), so nothing
moves: measured with the error shown and hidden at 375/768/1280, the card box and the submit box are
identical on both cards (login 343x408 at 375, 448x404 at 768/1280; setup 343x596, 448x540).
`role="alert"`, `hidden` and the ids are unchanged. DESIGN section 3's error-slot rule records the
plain line. Screenshots: `/tmp/opencode/p12-login-error-*.png`, `/tmp/opencode/p12-setup-*.png`.
Rust wiring is 0075.

