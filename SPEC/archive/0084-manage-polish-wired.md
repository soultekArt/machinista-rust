# 0084 - /manage polish wired

Status: done
Phase: implement
Blocked by: 0083
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0083 (comments `6savf77forx89sm`, `594plr4mzsu9nvb`, `d8vx4eanmww1sr5`)

## Scope

- `crates/web/src/pages/manage.rs`: the editor's breadcrumb renders the page being edited only
  (`Page::Home.label()` as its one `h1`, no `Soultek`/`Manage` crumbs or separators); the section
  summaries keep the label and the chevron but drop the one-line hint; the rail toggle is borderless
  (bare chevron, 44px target, focus ring) and the content column starts on the rail's line with the
  group rules meeting it in a corner (round 16 refinements, `uw7j9vxjcb2w6uk` + follow-up); the
  group content and the save panel keep their one-step inset.
- The render tests change with the contract: the breadcrumb test asserts the nav has one crumb and
  no `Soultek`/`Manage` text; the section test asserts no hint line; the toggle test asserts no
  border class and the focus-visible classes.
- No behaviour change: collapsing, saving, signing out and picking are untouched.

## Acceptance tests

- Render tests: exactly one crumb (`Home`, `h1#manage-title`); no `Soultek`/`Manage` in the
  breadcrumb; no hint text under any section label; the toggle carries no `border-` class and keeps
  `min-h-11`, `min-w-11` and the focus-visible ring; the content column carries the zero-gap row and
  the group content the one-step inset.
- Live at 375/768/1280: the breadcrumb reads `Home`, the sections show labels only, the toggle has
  no border and still collapses the rail.
- Untouched suites stay green: `npm run prototype` (33/33), `npm run content-editing`,
  `npm run card-video`, `npm run check`, `npm run css:check`; fmt, clippy and both test sets.

## Outcome

Done (2026-11-19). `crates/web/src/pages/manage.rs` renders 0083 verbatim: the breadcrumb has one
crumb (the page being edited, `Home`, as its `h1`) with no `Soultek`/`Manage` trail; the section
summaries keep their mono label and chevron only; the rail toggle lost its border classes and keeps
`min-h-11 min-w-11` plus the focus-visible ring.

Test-first: the render test gained one-crumb, no-hint and borderless-toggle assertions and failed on
all three before the change. Gates: fmt 0, clippy 0, prod tests 52, all-features 58,
`npm run check` 12/12 + 33/33, `npm run content-editing` ok, `npm run card-video` ok,
`npm run css:check` 0.

Round 16 follow-up (2026-11-19): the toggle is borderless with `md:-mr-3`, the content column starts
on the rail's line (`md:gap-0`) so every group rule meets it in a corner, and the group content
(`md:pl-10`) and the save panel (`md:ml-10`) keep one inset. The render test pins the toggle's lack of
border, the zero-gap row, eight `md:pl-10` insets and the single `md:ml-10`; it failed first on the
missing classes. Gates after the change: fmt 0, clippy 0, prod tests 53, all-features 59,
`npm run check` 12/12 + 34/34, `content-editing` ok, `card-video` ok, `css:check` 0.
