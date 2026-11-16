# Plan 0030 - Soultek home page (init-app run)

Status: approved (2026-11-16)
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

## Outcome

(pending)
