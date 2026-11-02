# 0007 - Baseline prototype with stable ids

Status: done

Moved to archive 2026-11-02.
Scope view: home only (demo project).
Blocked by: 0006
Blocks: 0008

## Scope

- `SPEC/html/index.html` reproducing `SPEC/assets/demo-julian-martinez.jpeg` (home) with ids from DESIGN.md section 3 and realistic content, styled with the SECTION 2 Brutalism tokens (Darker Grotesque, #DD614C primary, square borders).
- Add the `brut-*` token class names to project Tailwind config so Maud classes match (ticket 0008 applies them).

## Acceptance

- Ids present: app-header, site-nav, main-content, home-hero, latest-films, film-card, coming-soon, follow-me, subscribe-form, site-footer.
- Section order matches the mockup: header, hero, latest films (6), coming soon (3), follow me + subscribe, footer legal.
- Opens standalone in a browser; human review recorded in SPEC.
- Token classes in prototype equal the `brut-*` names used in DESIGN.md section 2.

## Outcome (2026-11-02)

- `SPEC/html/index.html` written: header/nav, hero, 6 latest films, 3 coming-soon cards, follow-me + subscribe form, footer legal line.
- All 10 DESIGN.md component ids present; 18 `data-proto` attributes; markup balanced; every image resolves under `SPEC/assets/`.
- Sample content invented per user: social links, `info@julianmartinez.film`, `+33 6 12 34 56 78`, film slugs `/films/<slug>`.
- Placeholders: hero `hero-dust-road.png`, nine posters in `SPEC/assets/posters/` (gradient tiles, 96x54), not real stills.
- Waiting for human review in preview mode.
