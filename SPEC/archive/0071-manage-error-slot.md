# 0071 - /manage cards keep their size when an error appears

Status: done
Phase: prototype
Blocked by: none
Blocks: 0070
Plan: `SPEC/plans/0055-content-editing.md`
Comments: `bq7zr5uhnpodily` (manage-login), `58l0a2wrwaqz6s1` (manage-login, signup)

## Scope

Both `/manage` cards — `#manage-login` and `#manage-setup` — currently grow when their error line
(`#manage-error`, `#manage-setup-error`) is shown, because the hidden paragraph takes no space and
the section is vertically centred, so the whole card and its submit move. Fix the layout, not the
copy:

- Reserve the error line's space between the fields and the submit in both cards: a fixed-height
  slot that is present in every state, tall enough for the longest error at 320px (the slot's
  measured height goes in the ticket's outcome), so showing or hiding the error changes neither the
  card's height nor the submit's position, and the card stays centred.
- The error keeps `role="alert"`, stays `hidden` (out of the accessibility tree) when there is no
  error, and reads as one line at 375 and up.
- The error copy stays as it is ("That email and password do not match." / "The account was not
  created. Check the fields and try again."); no new fields or ids. The prototype state switch
  keeps Sign in · error and Setup · error as the way to see it.
- DESIGN.md section 7's `/manage` rule notes the reserved error line, so the app's copy of the
  classes carries it.

## Acceptance tests

- Measured in the browser at 375/768/1280: the card's bounding box and the submit's `y` are
  identical with the error hidden and shown, within 1px; the card stays centred under the header.
- At 320 the error text fits the slot with no horizontal scroll and no line clipped.
- The error is absent from the accessibility tree when hidden and announced when shown; the ids
  and state markers are unchanged.
- `npm run prototype` and `npm run shots` stay green; screenshots of both cards in both states at
  the three widths reviewed. The design-taste-frontend checker's findings are recorded (the
  `/manage` deviations in DESIGN.md section 8 stand).

## Outcome

(pending)

## Outcome

Both cards reserve their error line in a fixed-height wrapper around the paragraph: login
`min-h-[60px] md:min-h-10` (60px up to 375, 40px at 768+), setup `min-h-20 md:min-h-[60px]` (80px
at 320/375, 60px at 768+). The paragraph itself stays `hidden` until its state, so no invisible text
sits in the layout (the checker's `hidden-content` FAIL the first attempt triggered is gone). The
slot is sized from the measured error copy: login 60/40px, setup 80/60px.

Evidence: in the browser at 320/375/768/1280 the card's height and top are identical with the error
hidden and shown — login 408/404, setup 596/540 — and there is no horizontal scroll. The login and
setup error states still show the line, `role="alert"` intact. `npm run prototype` 28/28 and
`npm run shots` 12/12; the design-taste checker on the login reports only the `/manage` deviations
already recorded in DESIGN.md section 8. Screenshots `e2e/screenshots/proto-manage-{login,login-error,setup,setup-error}-{375,768,1280}.png` (login/setup refreshed).
