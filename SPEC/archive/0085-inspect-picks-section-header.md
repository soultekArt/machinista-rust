# 0085 - Inspect picks a section header

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: none (review-tooling behaviour, found while reviewing the editor)
Applies: review round 14, comment `m7ajmn2ofwwtp2f` (`manage.editor`)

## Scope

A section header in the editor is a `<summary>`, so 0081 lets its clicks through: with Inspect open
the section collapses instead of being selected, and a section cannot be commented on.

- `crates/web/src/preview/picker.js`: while picking is on, a click on a `summary` inside an element
  with an id or `data-proto` (the editor's `#manage-section-*` groups) picks that element instead of
  toggling it. Elsewhere, and with picking off, summaries keep their normal behaviour.
- The pick sends the section's id (`manage-section-hero`, …) so the sidebar shows it; a section has
  no `data-proto` of its own, so no paired pick is expected. The comment is anchored to the section.
- The toggle keeps working with Inspect closed, and the card exception from 0081 is unchanged (a
  component that is itself a control is picked).
- Preview-only; `npm run check` stays green (its shell records move if the suite's count changes).

## Acceptance tests

- With Inspect open on `/manage` (editor), clicking a section header selects `#manage-section-*` in
  the sidebar and does not collapse the section; the comment can be saved against it.
- With Inspect closed, clicking the header still collapses/expands the section.
- `#manage-pages-toggle` and other controls keep passing through with Inspect open.
- `npm run prototype` and `npm run check` green; the picker's script passes `node --check`; a
  recorded run in the Outcome.

## Outcome

Done (2026-11-19). `crates/web/src/preview/picker.js`: while picking is on, a click on a `summary`
inside an element with an id or `data-proto` is not treated as a plain control — the picker selects
the section it opens (`#manage-section-*`) instead of letting the click collapse it. The paired picker
skips disclosure headers too: the section has no `data-proto`, so the precise section id from the
first picker is what the sidebar shows (`#manage-editor` overwrote it at first — found by the live
check and fixed). With Inspect closed, summaries toggle as before; other controls (the rail toggle,
form fields, links) still pass through.

Evidence: `npm run content-editing` has a new leg, "inspect: a section header picks its section and
does not collapse it" — it failed first (`pickedSection: #manage-editor`) and now passes with
`{"pickedSection":"#manage-section-card","stillClosed":true}`. The suite is ok overall, including its
0081 "form controls usable and unpicked" records; `npm run check` 12/12 + 33/33, `card-video` ok,
`css:check` 0, fmt 0, clippy 0, tests 52/58.
