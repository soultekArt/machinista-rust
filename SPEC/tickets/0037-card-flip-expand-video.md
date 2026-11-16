# 0037 - Card flip, expand and video

Status: review
Phase: prototype
Blocked by: 0036
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `22oat0lbg0d6oti` (tarot-card)

## Scope

The card becomes one continuous interaction, and it must fit the first viewport with the title:

- **Size:** title + card together fill the first screen at 1440×900 and at 375×812 — the card is
  bounded by the remaining height (`max-height` in viewport units), not a fixed width.
- **Rest state:** artwork only. No play badge, no caption overlay.
- **Hover:** a slight magnification (scale ~1.03) with the tan ring; `prefers-reduced-motion`
  keeps the ring and drops the scale.
- **Click / Enter / Space:** the card flips on its Y axis; the back is black with a thin tan frame.
  The black back then grows to a 16:9 frame and the video plays inside it (YouTube embed, loaded at
  that moment through `youtube-nocookie.com`).
- **Close:** a close control and Escape reverse it — the frame shrinks back, the card flips to its
  face and returns to its original size and position; focus returns to the card; the iframe unmounts
  so playback stops.
- The prototype shows the rest, hover and open states as markup plus the CSS for the two states; the
  timed animation itself is implement-phase work.

## Acceptance tests

- Title + card fit inside one viewport at 1440×900 and 375×812 with no crop of the figure.
- No play badge remains; the card still has the accessible name and `aria-haspopup="dialog"`.
- The open state is a 16:9 frame; the close control and Escape semantics are documented in the
  prototype markup.
- `prefers-reduced-motion` variant documented.

## Outcome

Card is height-bounded (`min(62vh,34rem)`, ratio 827/1470) and the header+hero fill exactly one viewport at 390/768/1440. No play badge. Hover magnifies 1.03 (motion-safe) with the tan ring. Click flips to a black back, then opens a 16:9 panel; close/Escape reverse it and restore focus. The panel is `visibility: hidden` when closed so it leaves the tab order. Embed loads only on open.
