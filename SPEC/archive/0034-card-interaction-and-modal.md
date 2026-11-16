# 0034 - Card interaction and video modal in Dioxus

Status: done
Note: Prototype round 6 (0048): the card flips, fades, expands into the frame; re-opened.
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

Re-opened and finished for prototype round 6 (0048). `pages/home.rs` now owns the card's four
states as `CardState` (`rest -> flipped -> faded -> open`) with the prototype's timings (0/500/250
open, 0/200/500 close), a generation counter so a second activation cannot interleave with the
first, and a reduced-motion branch that reaches the end state instantly. In `open` the card is
unmounted and the 16:9 frame takes its place in the flow; Escape and Close walk the sequence back
and focus returns to the card. The state CSS moved from the prototype's inline `<style>` into
`crates/web/tailwind.css`, so app and prototype run the same rules.

The new `npm run card-video` browser check proves it in the browser: no YouTube request before the
click, keyboard open, title rect unchanged, frame edges equal to the header's content width
(96..1184 at 1280), focus into Close and back to the card, click/Close path, instant reduced motion.
It also caught a prototype defect from round 6: the frame is a flex item, so
`w-[calc(100%+2rem)]` shrank to its content (400px). `shrink-0` was added to the prototype
(`SPEC/html/index.html`) and the app; both now span the header width.

Re-opened and finished for prototype rounds 7 (0048/0049/0051/0052/0053). `CardState` now takes the
run's `Direction` for `card_hidden`/`frame_mounted`, so the close's `faded` step keeps the frame
mounted while the back collapses and hides the card; the close sequence is `faded -> rest`
(0/200ms) with no flip back. The frame moved into a `CardVideo` component: `aria-label="Video"`, no
title, a `min-h-[41px]` right-aligned bar, `p-[6px]` content inset and the decorative
`#card-expander` as the only field and edge. The card gained the static `card-glow` layer and lost
its shadow/scale-1.03 classes and `overflow-hidden`, all matching the shared stylesheet.

Evidence: render tests `the_closing_faded_step_holds_the_frame_and_hides_the_card`,
`the_card_runs_the_prototypes_states_in_order`, `the_open_frame_has_no_title_and_one_edge`,
`the_card_hover_is_the_prototypes_quiet_glow`, `the_embed_exists_only_when_the_frame_is_open`;
`npm run card-video` 19/19 (single turn, close with no turn, no visible title, frame border 0,
expander = frame box, content inset 6px, focus); `npm run check` 12/12 app + 28/28 shell.
