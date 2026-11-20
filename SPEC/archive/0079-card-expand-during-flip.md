# 0079 - Card: the expansion starts during the flip

Status: done
Phase: prototype
Blocked by: none
Blocks: 0080
Plan: none (review comment on the home card; plan 0030 is closed)
Applies: review round 13, comment `mp3re66y1s3ivao` (`#tarot-card`, `home.card`)

## Scope

Today the card opens in a strict sequence: the turn runs 500ms, the front fades at 500ms and the
expander only begins at 750ms (400ms), so the click reads as two moves. The reviewer wants one.

- `crates/web/tailwind.css` (the one transition shared by prototype and app) and
  `SPEC/html/index.html`'s prototype script overlap the turn and the expansion: the expander starts
  growing while the card is still turning, so the whole open reads as one move of about 350ms
  (turn, expand and front fade overlapping; record the exact timings used in the Outcome).
- Keep the four states (`rest`, `flipped`, `faded`, `open`), the one-way turn, `data-dir`, and the
  rule that nothing turns after the expansion starts; the embed is still created when the expansion
  lands, never inside the motion, and the title never moves.
- The expander must not fight the turning card visually: whichever layer sits on top, there is no
  frame where both are drawn at full strength side by side.
- Closing is unchanged (no turn back; the back collapses, the card returns in one step) and
  `prefers-reduced-motion` still reaches `open`/`rest` instantly with the content visible at once.
- Update DESIGN.md section 3's card transition paragraph: the expansion begins during the turn
  (~350ms total), replacing the "flip, then expand" wording.

## Acceptance tests

- Clicking the card: the expander's box starts changing before the turn's rotation ends (sample the
  computed transform and the expander rect during the motion) and the whole open completes in about
  350ms (measured, recorded).
- No intermediate frame paints both the card and the frame at full strength; the title does not
  move; the embed exists only after the expansion lands.
- Close still walks back without a flip; reduced motion is instant and complete.
- `npm run prototype`, `npm run shots`, `npm run css:check` and `npm run card-video` green;
  screenshots/stills of the open sequence in the Outcome.

## Outcome

Done (2026-11-18). The card opens as one overlapping move, built expand/contract so the live app is
not broken while the Rust side catches up:

- `SPEC/html/index.html`: the frame (`#card-video`) is an absolute overlay with the new
  `card-overlay` marker class; the card sits above it (`z-index: 20` vs `10`) and takes it above only
  at `open`. The prototype script turns at 0, fades the front at 150ms and goes `open` at 330ms.
- `crates/web/tailwind.css`: under `.card-overlay`, the frame is displayed from `flipped`, the
  expansion animates 280ms with a 40ms delay (lands at 320ms) across `flipped`/`faded`/`open`
  (one animation, no restart), the frame's content is `visibility: hidden` until `open` (no focus
  stop mid-move) and fades in 120ms. The 0054 rules stay for a frame without the marker, which is
  what the app renders until 0080 removes them.

Measured (1280, sampled every ~33ms from the click): the turn starts at 0 and reaches 180° at
~295ms; the expander is already growing at 66ms (414px wide, card 373px) and lands at 329ms; state
`open` at 329ms, frame content visible then; total open 330ms (was 1150ms). Mid-move the card is
above the frame (z 20 vs 10) and the frame's content is not visible or focusable; the frame's open
geometry is unchanged from the 0054 baseline at 375/768/1280 (343x239, 704x442, 1088x658).
Closing: state `faded` with the card at angle 0 (no reverse turn), returns to `rest` with focus on
the card; reduced motion opens instantly with the expander already at the frame's box and focus on
Close.

Checks: `npm run prototype` 28/28, `npm run shots` 12/12, `npm run card-video` ok,
`npm run css:check` 0. `consistency.mjs --page place` on the home prototype: every motion check
passes (motion-layer, hover-move, reduced-motion, hidden-content, scroll-linked, tilt, hero-enter);
its remaining FAILs are pre-existing (form error text at 4.1:1 contrast, `name@example.com`
placeholders, hero/cta and section-shape rubric) and are reported separately, not from this ticket.
Screenshots: `/tmp/opencode/0079-mid-{375,768,1280}.png` and `0079-open-*.png`.

