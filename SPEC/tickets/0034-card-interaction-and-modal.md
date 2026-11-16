# 0034 - Card interaction and video modal in Dioxus

Status: review
Phase: implement
Blocked by: 0032, 0033
Blocks: 0035
Plan: `SPEC/plans/0030-soultek-home.md`

## Scope

- The card is a `button` that sets `open`; the modal renders only when open.
- The embed is created on open with `https://www.youtube-nocookie.com/embed/L0pX3p9YzhU?autoplay=1`,
  so the page ships no third-party script until the click.
- Escape closes; the backdrop closes; focus moves into the modal and returns to the card on close.
- Closing unmounts the iframe, which stops playback.

## Acceptance tests

- Failing test first: a component test asserts the modal is absent until opened.
- `npm run check` passes; a browser check opens the card with the keyboard, asserts the iframe
  appears, presses Escape and asserts it is gone.
- No `youtube` request before the click (checked in the browser check).

## Outcome

The card sets `open`, the 16:9 frame renders only then, with
`youtube-nocookie.com/embed/L0pX3p9YzhU?autoplay=1`. Verified in the browser: no iframe before the
click, focus moves to Close on open, Escape closes, focus returns to the card, and the iframe is
unmounted (playback stops).
