# 0066 - Inspect content panel: readable, uncramped

Status: review
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Comments: `v4wrj8lpvsouvpx` (listen-links, Inspect)

## Scope

Review comment: "In the inspect view, the fields are all cramped, analyse the UI UX and improve the
implementation."

The content panel (`#preview-edit` in the preview sidebar) squeezes labels, inputs, the reset chip
and the save under one another with no rhythm.

- Lay each field out as a labelled block: a full-width label, a full-width input or textarea
  (`rows` 2-3, resizable) and the Reset action on its own line aligned right, with the panel's
  spacing tokens between fields. Images show a preview, the file input and the hint in the same
  rhythm.
- One primary "Save content" action at the end, a `role="status"` line under it, and the panel
  scrolls with the sidebar (`#preview-inspect` already scrolls).
- Use the shell's own styles (SHELL_CSS), not Tailwind; 44px targets; text sizes consistent with the
  sidebar; no horizontal overflow at the sidebar's 384px width.
- Keep the pick/comment flow untouched.

## Acceptance tests

- At the sidebar width, a picked element's fields are separated by at least one spacing step, the
  inputs span the panel, the buttons are 44px tall, and nothing overlaps or clips.
- The panel scrolls with the sidebar; the frame width is unchanged (Inspect still hovers).
- Picking, editing, Save and Reset still work; the comment save/archive checks stay green.

## Outcome

The Inspect content panel is now a stack of labelled field blocks (SHELL_CSS, ticket 0066): a
full-width mono label, a full-width control (input for text/url/email, resizable textarea rows 3 for
multiline, image preview + file input + hint for the artwork) and a `field-actions` line with Reset
aligned right; `#preview-edit` spaces the blocks by 1rem. One full-width primary "Save content" sits
at the end with the `role="status"` line under it. Controls and Reset are 44px tall, and the panel
keeps the sidebar's 384px width without horizontal overflow; picking and the comment flow are
untouched.

Evidence (test first): the new browser checks in `e2e/content-editing.mjs` failed on the old panel
(gaps 0px, control 295 of 350px, Save 28.8px, Reset 29px) and pass after the change (gaps 16px,
control 322 of 350px, Save and Reset 44px, no sideways overflow). `npm run content-editing` ok;
`npm run check` 12/12 + 28/28; clippy, fmt, both test sets and `npm run css:check` clean.
Screenshot `e2e/screenshots/inspect-content-panel.png`.
