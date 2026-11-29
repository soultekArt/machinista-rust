# Plan 0030 - Soultek home page (init-app run)

Status: done (2026-11-16)
Date: 2026-11-16
Source: `FEATURE.md` (Soultek) and the grill of 2026-11-16.
ADRs: none new; ADR 0003 (prototype is the visual source) and 0004 (Dioxus) apply.

## Goal

Turn the template's example into the Soultek site: one home page with the title, the tarot card that
opens a video, the listening links and the newsletter form. Prototype first (phase 1), then Dioxus
(phase 2). The CMS (inspect editing, `/manage`, PocketBase-backed content) is the next run.

## Decisions taken

1. **Fresh project.** `init-app` runs against FEATURE.md: DESIGN.md sections 1-2 and 7 are Soultek's;
   the filmmaker example is replaced.
2. **One page.** Home only. `/about` is removed from the nav; the newsletter form stays in the footer.
3. **Colour.** Black canvas and white text (soultek.art); tan `#CB997E` and deep red `#780000`
   (landing design) as accents.
4. **Type.** Cinzel Decorative (display), Libre Baskerville (body), JetBrains Mono (labels) — the
   site's faces, read from its computed styles.
5. **Video.** The card opens `https://www.youtube.com/watch?v=L0pX3p9YzhU` in a modal, loaded on
   click through `youtube-nocookie.com`. Nothing autoplays.
6. **Imagery.** Extracted from the design SVG (19 embedded images) and downloaded from the artist's
   site (the tarot card), downscaled into `SPEC/assets/soultek/`. Nothing is hotlinked; the 24 MB SVG
   stays in `designs/` as reference.
7. **Content is static for now.** Copy, links and the video id live in the page; the CMS run moves
   them to PocketBase with static fallback.

## Tickets

| Id | Phase | What |
| --- | --- | --- |
| 0031 | prototype | Soultek frame and hero: tokens, type, header, footer, hero title/subtitle, subscribe section. |
| 0032 | prototype | Tarot card and video modal, listening links, states. |
| 0033 | implement | Port the frame, hero and tokens to Dioxus; remove `/about` and the filmmaker home. |
| 0034 | implement | Card interaction and modal in Dioxus, with focus handling and the lazy embed. |
| 0035 | implement | Listening links, footer identity, images from `SPEC/assets/soultek`, checks updated. |
| 0036 | prototype | Review `p80vpl1bife6ehy`: hero reads ImMoRtALMemORIES, subtitle removed. |
| 0037 | prototype | Review `wxqrgp302owpml6`: card fits the viewport, no play badge, hover magnify, flip to a black back, expand to 16:9 and play; close returns the card. |
| 0038 | prototype | Review `ih8n8khl1xt8uj8`: listen links stack under the heading. |
| 0049 | prototype | Review `3ah8kfr1cq349gh`: one flip, then the black back expands into the 16:9 frame; content fades in. |
| 0050 | prototype | Review `1miw8uwftetdv2s`: a 0.3em gap between the title's two words. |
| 0051 | prototype | Review `tyqnu90qtfq6t8n`: no visible title in the video frame. |
| 0052 | prototype | Review `ivr8kr346vrccpj`: a quiet hover (static glow, opacity only, 1.02 scale). |
| 0053 | prototype | Review `jywzgrc358gzvw1`: no flip on close; the frame keeps the expanded card's edge. |
| 0054 | implement | Review `dsciukul5wl430a`: the opening never scales the video; the embed mounts after the expansion. |
| 0110 | prototype | Review `2j6or3fuxbolea6`: the hero's full-bleed Desert Sand shader, a dark title outline and a scrim behind the title band. |
| 0111 | implement | Port that shader to the Dioxus home page: same GLSL, full-bleed band, paused while the video frame is open and while the tab is hidden. Cancelled: absorbed by 0113 (plan 0112). |
| 0115 | prototype | Review `h7mr2jb0xwck18p`: the tarot card's corners round to 12px like a playing card; the video frame stays square. |
| 0119 | prototype | Review `cv2pgxjwdmegkic`: the card turns dark and fades out before the frame expands, with no gold contour during the transition. |
| 0120 | implement | Port that opening to the Dioxus card: turn 0-300, fade 300-500, expand 500-780, content 780-900; update the card-video check. |

## Risks

- **A 24 MB reference SVG** is easy to commit by accident: it stays untracked or in `designs/` only,
  and never enters a container.
- **The card artwork is a PNG from the artist's site.** It is used as supplied; if licensing changes,
  swap the file, not the layout.
- **Cinzel Decorative is wide.** The title must wrap at 375px rather than shrink; the browser check
  measures `h1` height at three widths.
- **The modal is the only client state on the page.** If hydration fails, the card must still be a
  link to the video (progressive enhancement), not a dead button.

## Acceptance tests

- Phase 1: `npm run prototype` passes (shell, raw prototype route, component order, images); the
  prototype renders at 375/768/1280 without horizontal scroll; every id in DESIGN.md section 3 exists.
- Phase 2: `cargo test -p web` in both feature sets; `npm run check` 39/39; the card opens the modal
  by keyboard and click, Escape closes it and focus returns; `e2e/checks.json` points at the new ids.

## Review round 1 (2026-11-16)

Four comments: three became tickets (0036-0038, all `Phase: prototype`); `ih8n8khl1xt8uj8`
(subscribe checkbox) is `wontfix` by decision — in Inspect mode the picker disables interaction so
elements can be picked granularly, which is what that click was. The subscribe form itself toggles
when Inspect is closed (verified in the browser).

## Review round 2 (2026-11-16)

One comment: `ov3o0qe7qsuq97f` (app-header, "Update the logo with the provided logo file"). The file
supplied with it is `soultek.webp` (256x45, white on transparent). Became ticket 0039
(`Phase: prototype`).

## Review round 3 (2026-11-16)

Three comments: `a2w3iymaun1wxj9` (card glow), `u6459gf5zc9du5n` (two-word centred title),
`xgyym8fcod31arl` (listen icons) became tickets 0040-0042, all `Phase: prototype`. The card treatment
was measured on soultek.art rather than guessed (`linear-gradient` black to `#DCC49E`, inner border
`#634F36`), and both colours join the token set.

## Implementation (2026-11-16)

All six tickets are built: 0033-0035 (the Dioxus port) and 0039-0042 (logo, gradient edge,
two-word title, brand icons, applied to the prototype first and then translated). Evidence:
`cargo clippy --workspace --all-targets --all-features -D warnings` clean, `cargo test -p web` in
both feature sets (5 and 9 tests), `npm run check` 12/12 app + 27/27 shell, `npm run
subscribe-states` 5/5, `npm run css:check` and `npm run lint` clean, `/about` answers 404.

## Review round 4 (2026-11-16)

Four comments. `76zhuhvyeihol3t` (checkbox) and `87j57aohzly07ln` (card click) were one defect: the
picker script lived inside the app document and desynced Dioxus hydration, so no handler fired in
the shell. Fixed by injecting the picker from the shell (`/__preview/picker.js`) and keeping
`__preview_frame=1` through the router's history writes (ticket 0045, verified in the browser).
`d7xrin77d2m9yoj` (white stacked marks) and `6rc96uip4qj05ie` (hero spacing) became 0046 and 0047.

## Review round 5 (2026-11-16)

Three comments on the card-to-video transition (`3dc573xv6dmub8w`, `h2r1x2met3y2b9d`,
`qrltqqrqp3lcyso`) are one defect: the card stayed visible behind an absolutely-positioned panel and
the sequence was wrong. Became ticket 0048, with the title fixed in place by decision.

## Review round 6 (2026-11-16)

Two comments after the round-5 handover. `3ah8kfr1cq349gh` (tarot-card) reported the card flipping
twice: reproduced at 60fps, the flip reaches 180° at 500ms and then animates **back** towards 0°
because the `faded` state matched no rotate rule. The developer chose to have the black back grow
into the frame (not the current zoom from 32%) -> ticket 0049. `1miw8uwftetdv2s` (home-hero) asks
for more space between the two title words; 0.3em chosen -> ticket 0050. Both are `Phase:
prototype`; 0034 and 0033 follow them in `implement`.

## Review round 7 (2026-11-16)

Three comments after the prototype round for 0049/0050. `tyqnu90qtfq6t8n` (card-video) removes the
visible "The Dancer" title -> 0051. `ivr8kr346vrccpj` (tarot-card) reports a jittery hover, caused
by transitioning the shadow's blur and rescaling the artwork -> 0052. `jywzgrc358gzvw1` (tarot-card)
asks for no flip when closing and one edge while expanding (the frame's own border must not show)
-> 0053. All `Phase: prototype`; 0034 follows them in `implement`.

## Review round 8 (2026-11-16)

One comment, `dsciukul5wl430a` (card-video): the opening is jittery when the video renders, and the
title is still in the frame. Measured: the app scales the panel (with the iframe inside) to 0.687 at
820ms, so the video paints at 69% and upscales; the prototype moves only the black back and holds
60fps (p95 16.7ms at 1x and 4x CPU). The title half is ticket 0051; the motion fix is 0054
(`Phase: implement`, blocked by 0049/0053).

## Implementation, round 7 (2026-11-16)

0051-0053 landed in the prototype and were approved; 0033 and 0034 then ported 0048-0053 to the
app in the same round. `home.rs` owns `Direction` with the close's `faded -> rest` sequence, a
`CardVideo` component with no title and the expander as its one edge, the quiet glow and the
`0.3em` title gap; `crates/web/tailwind.css` carries the hover and transition rules for both.

Evidence: clippy `-D warnings` clean, `cargo fmt --check` clean, 17 tests in the prod feature set
and 21 with `--all-features`; `npm run check` 12/12 app + 28/28 shell; `npm run card-video` 19/19.

## Implementation, round 8 (2026-11-16)

0054: the expansion's moving layer is only the back. The transitional `card-expand` scale and the
`:has(#card-expander)` fallback are gone from `tailwind.css`; the embed mounts from a `video_ready`
signal 400ms after `open` (`EXPAND_MS`, the content-fade delay, tied by a unit test), with the
generation guard and an instant path under reduced motion. `npm run card-video` grew to 24 checks:
the frame is never scaled, no iframe appears before the landing, the request comes after it, and the
open holds p95 19ms.

Evidence: 18 tests in the prod feature set and 22 with `--all-features`; `npm run check` 12/12 app +
28/28 shell; `npm run card-video` 24/24.

## Outcome

Shipped: one screen with the title, the tarot card that flips once and expands into the 16:9 video,
the listening links and the newsletter form. Prototype rounds 1-8 (tickets 0031-0054) were reviewed
in preview, and the Dioxus port keeps every id and `data-proto` from DESIGN.md section 3. The card's
transition is the shared stylesheet's (one turn, the back as the frame's only edge, content at final
size, no flip on close); the embed is created 400ms after `open`, never inside the motion.

Evidence: `cargo fmt --check` and clippy `-D warnings` clean; 18 tests in the prod feature set and
22 with `--all-features`; `npm run lint` and `npm run css:check` clean; `npm run check` 12/12 app +
28/28 shell; `npm run card-video` 24/24; `./scripts/commit-gate.sh --full` exit 0. The review run's
comments are validated and archived; the sidebar moved to `r002` (`shared::REVIEW_RUNS`).

## Outcome (2026-11-29 review round)

Tickets 0115, 0119 and 0120 closed the card's review: the card alone carries a 12px playing-card
radius, its opening now turns to the black back, fades the contour and card out, then expands the
16:9 frame (port in 0120), and the hero's shader refinements (0116-0118) sit under it. Evidence in
plan 0112's outcome; the tickets are archived.
