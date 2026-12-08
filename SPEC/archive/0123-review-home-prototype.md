# 0123 - Review home prototype

Status: done
Phase: prototype
Blocked by: none
Blocks: 0124
Plan: `SPEC/plans/0121-init-machinista-rust.md`
Prototype: `SPEC/html/home.html`
Comments: none

## Scope

Write the review dashboard that the Dioxus harness renders at `/`. It is development tooling, not
the product's browser page: a status surface that tells the developer where the run stands.

- **Overview (`home-overview`):** product name `Machinista`, the line "Native Rust rewrite -
  controller-first", the current milestone (`Milestone 0 - hardware spike`), the run id (`0121`) and
  the licence (`GPL-3.0-or-later`). The one `h1` is `home-title` inside this block.
- **Roadmap (`home-roadmap`):** the six phases from plan 0121 with a status chip per phase
  (`done`, `current`, `next`, `later`).
- **Checklist (`home-checklist`):** the MK2 acceptance steps from FEATURE.md section 11.2 (enumerate,
  displays, controls, LEDs, MIDI, audio deferred, project deferred, soak, fixtures, oracle) with a
  per-step marker.
- **Prototypes (`home-prototypes`):** links to the raw probe prototype
  (`/__preview/prototype/probe`), the original web UI reference and the hardware log path.
- **Footer (`home-footer`):** the run branch, the date and the "review harness only" note.

The page uses the dark studio tokens and system-ui/monospace from DESIGN.md section 2. It names no
Soultek content and carries no marketing copy.

## Acceptance tests

- `SPEC/html/home.html` opens and is styled by `/static/tailwind.css`; no network font or CDN.
- Ids `home-overview`, `home-title`, `home-roadmap`, `home-checklist`, `home-prototypes`,
  `app-header`, `home-footer` exist exactly once; one `h1`; landmarks in order.
- The roadmap and checklist are readable at 375, 768 and 1280; no horizontal scroll; focus rings
  are visible.
- The page contains no Soultek copy, no tarot card, no newsletter form and no video.
- The probe link points at the raw prototype route, not at a product route.
- The prototype is ready for `npm run check` after ticket 0124 points `e2e/checks.json` at it.

## Review

- Prototype: `/__preview/prototype/home` (raw route; the shell's Prototype mapping lands in 0124).
- Checker (design-taste-frontend consistency, 1440): 11 FAIL, 16 WARN. The remaining findings are
  the dashboard's status-card visual checks, pixel-art upscaling and deliberate hero/footer air;
  every one is recorded as an accepted deviation in `SPEC/DESIGN.md` section 8. The 1440/768 grid
  is exact and every section sits on the screen; the phone column scrolls rather than cutting.
- `npm run shots` is 6/12 only because the Dioxus home is still Soultek until 0124; the prototype
  leg's screenshots are in `e2e/screenshots/`.
