# 0051 - The video frame carries no title

Status: done
Phase: prototype
Blocked by: none
Blocks: 0034
Plan: `SPEC/plans/0030-soultek-home.md`
Comments: `tyqnu90qtfq6t8n` (card-video)

## Scope

- Remove the visible `The Dancer` heading from the video frame (`#card-video-title`, the `h2` in
  `#card-video`'s top bar). The comment asks for no mention of the work's title in the frame; the
  card's artwork alt text and the control's name are not visible mentions and stay.
- Keep the top bar and its Close control (it is the focus target on open and the only in-frame way
  out). With the heading gone the bar right-aligns its one control (`justify-end`) and keeps its
  height so the frame's box does not change.
- The dialog still needs an accessible name: replace `aria-labelledby="card-video-title"` with
  `aria-label` (e.g. "Video"). No `#card-video-title` id remains.
- `SPEC/DESIGN.md` section 3: the frame's rule no longer names a title bar; it says the frame is the
  16:9 video with a Close control.
- The app follows in `implement` (ticket 0034): `pages/home.rs` renders the same bar.

## Acceptance tests

- `#card-video-title` is absent and the text `The Dancer` does not appear inside `#card-video`.
- The frame's role/name pair still names the dialog (`aria-label` non-empty), and Close is the first
  focus target on open.
- The frame's box is unchanged (header height, 16:9 video, same edges as the header's content).
- `npm run check` and `npm run card-video` stay green once the app follows.

## Outcome

The visible `The Dancer` heading and `#card-video-title` are gone. The bar is `justify-end` with its
one control, and carries `min-h-[41px]` so it keeps the 24px title line + `py-2` + rule it had
before; measured at 1280 the bar is 41px, so removing the heading alone did not resize the frame.
The dialog is named by `aria-label="Video"`; Close is still the first focus target on open.
`SPEC/DESIGN.md` section 3's transition and accessibility rules now describe the frame as the 16:9
video with a Close control and no title.

Evidence: prototype browser check (temporary script, 2026-11-16) - `#card-video-title` 0 matches,
`The Dancer` absent from `#card-video`'s text, `aria-label` present with no `aria-labelledby`, bar
41px, focus on `#card-video-close`.

The frame's outer box grows 12px in each dimension from the 6px content inset that ticket 0053
requires; the bar itself is unchanged.
