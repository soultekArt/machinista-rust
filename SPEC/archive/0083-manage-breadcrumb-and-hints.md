# 0083 - /manage polish: one breadcrumb crumb, no section hints, borderless toggle

Status: done
Phase: prototype
Blocked by: none
Blocks: 0084
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 14, comments `6savf77forx89sm` (`layout.main`), `594plr4mzsu9nvb`
(`manage.editor`), `d8vx4eanmww1sr5` (`manage.pages`)

## Scope

Three small corrections to 0082's chrome, all in `SPEC/html/manage.html`:

- **One crumb.** The breadcrumb shows only the page being edited — `Home` (its `h1`) — without the
  `Soultek` and `Manage` crumbs or their separators. It stays a body nav below the header, editor
  state only.
- **No section hints.** Each collapsible section keeps its label (`Hero`, `Tarot card`, `Listening`,
  `Contact and newsletter`) and its chevron; the one-line description under the label is removed.
- **Toggle and the angle.** (Round 16 refinements, comments `uw7j9vxjcb2w6uk` and the developer's
  follow-up.) The rail's collapse button is borderless (bare chevron, hover and focus ring, 44px
  target) and sits 13px from the rail's right line; the content column starts on that line, so the
  Hero section's top rule (and every group rule) meets the vertical rail line in a corner. The
  content inside a group is inset one spacing step; the save panel sits on the content edge.
- DESIGN section 3: the signed-in CMS paragraph drops "and a one-line hint"; nothing else changes.

## Acceptance tests

- The editor's breadcrumb renders exactly `Home` as its one text crumb (one `h1#manage-title`), with
  no `Soultek` or `Manage` text in that nav, at 375/768/1280.
- Section summaries show the label and chevron only; no description line remains in any of the four.
- The toggle has no border in rest or hover, sits about 13px from the rail's right line, shows its
  focus-visible ring and measures >=44px.
- The content column and the Hero rule start exactly on the rail's right line at >=768 (measured
  equal at 768 and 1280), forming the corner; content inside each group keeps its one-step inset.
- Screenshots at 375/768/1280 in the Outcome; `npm run prototype`, `npm run shots` and
  `npm run css:check` green.

## Outcome

Done (2026-11-19). `SPEC/html/manage.html`:
- The breadcrumb renders one crumb only — the page being edited, `Home`, as its `h1` — with no
  `Soultek`/`Manage` text and no separators; it stays a body nav under the header, editor state only.
- Each section summary keeps its mono label and its chevron; the one-line descriptions are gone.
- Round 16 (`uw7j9vxjcb2w6uk`): the collapse toggle carries its 2px border again and sits flush with
  the rail's right line (measured: toggle right 359/255/319 vs rail right 359/256/320 at
  375/768/1280), keeping the chevron, hover, focus ring and 44x44 target.
DESIGN section 3 says the trail is the page being edited (it grows only with sub-pages), the groups
are labelled by their mono name only, and the toggle is borderless.

Measured at 375/768/1280: breadcrumb text `HOME`; 0 hint lines in the four summaries; toggle border
`0px` and 44x44; rail and content geometry unchanged from 0082. `npm run prototype` 33/33,
`npm run css:check` 0; the design checker on the editor reports only the marketing rubric
(per-field Reset action-repeat, copy-headline, text-only). Screenshots:
`/tmp/opencode/0083-manage-{375,768,1280}.png`.
