# 0054 - The opening never scales the video

Status: done
Phase: implement
Blocked by: 0049, 0053
Blocks: none
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `dsciukul5wl430a` (card-video) - its title half is ticket 0051

## Scope

The app still runs the old transition: at `open` it mounts `#card-video` — iframe included — and
scales the whole panel from 0.32. Measured 820ms after activation: `transform: matrix(0.687…)`, with
the title bar and video painted inside the scaled layer, so the video renders at 69% and is
upscaled (blurred, shimmering) while the embed loads. The prototype (0049/0053) moves only the
black back and paints content at final size, and measures clean.

- Port 0034 to the prototype's sequence: `#card-expander` is the only moving layer; `#card-video`
  and its content never receive a scale/transform during the opening.
- Mount the embed only once the expansion has landed (the content fade start, t+400ms after
  `open`). Before then the video area is the black field: no iframe, no `youtube-nocookie`
  request, no third-party paint inside the motion.
- Delete the transitional `card-expand` scale rule and the `:not(:has(#card-expander))` note in
  `crates/web/tailwind.css` now that the app has the expander.
- The frame's content changes only `opacity`; its box at first paint is its resting box.
- Keep the close path from 0053 (no flip, collapse of the back).

## Acceptance tests

- Sampling the whole open: between activation and the frame landing, `#card-video`'s computed
  `transform` is `none` and `document.querySelectorAll("#card-video iframe").length` is 0.
- The `youtube-nocookie.com/embed/...` request is absent from the motion window (activation → frame
  landed) and appears only afterwards.
- rAF frame deltas over the open: no frame above 34ms while the back moves (the prototype measures
  p95 16.7ms at 1x and at 4x CPU throttling); the embed's own first paint may land after the
  motion, never inside it.
- The frame's title-bar and video boxes at first paint equal their resting boxes (no scaled
  content), and the content fades in at final size.
- `e2e/card-video.mjs` gains both assertions (no scale on the frame, embed requested after the
  landing) and `npm run check` stays green.

## Outcome

The app now runs 0034's sequence only: `#card-video` never receives a transform (the transitional
`card-expand` scale and its `:has(#card-expander)` override are deleted from
`crates/web/tailwind.css`). The embed is gated behind `EXPAND_MS` (400, the stylesheet's
`card-content-in` delay): a `video_ready` signal is set when the back lands, with a generation
check so a close or re-open cannot mount it early, and reduced motion mounts it at once. The video
area before then is the black field; no `youtube-nocookie` request is made inside the motion.

Evidence (`npm run card-video` 24/24): every sampled frame from activation to landing has
`#card-video` transform `none`; 0/25 `open`-state frames before the landing have an iframe, 21/21
after; the first embed request is 1188ms after activation; rAF p95 is 19ms over the open (limit
34ms). The unit test `the_embed_mounts_when_the_frames_content_fades_in` ties `EXPAND_MS` to the
stylesheet's delay. `npm run check` 12/12 app + 28/28 shell.
