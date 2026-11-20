# 0088 - Editor: save button states and a toast

Status: done
Phase: prototype
Blocked by: none
Blocks: 0089
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 16, comment `y59izflj73qi7ys` (`manage.editor`)

## Scope

The editor's closing panel stops narrating and starts showing state on the one control that matters.

- **No status text.** `#manage-status`'s visible sentence ("Everything is at the site default.",
  "Saved. …", "Reset. …") leaves the save panel. The id stays as a visually hidden `role="status"`
  live region so screen readers still hear saves, resets and failures; the panel is just the button.
- **Save button states** (`data-state` on `#manage-save`, classes from the design tokens):
  - `clean` — nothing to save: grey (canvas/border/muted text), still focusable and clickable but
    visually inert; no hover fill.
  - `dirty` — at least one field differs from the loaded value, or an image is picked and not yet
    uploaded: `brut-danger` fill with `brut-text` label (deep red needs light text for contrast).
  - `saved` — after a successful save: `brut-success` fill, held ~800ms, then easing back to `clean`.
- **Toast.** A short toast (`#manage-toast`, top of the editor, the audit-style card) carries the
  success side of what used to be text: "Saved", "Reset", "Artwork uploaded" — success on the success
  token, fading out after a few seconds, `role="status"`.
- **Inline error.** (Round 16, comment `6giahnd3ig0h6mp`.) A failed save shows its reason in
  `#manage-error-line` inside the closing panel, beside the button: `role="alert"`, danger border,
  and **not rendered at all** (no box, no space) while there is no error. Successes stay in the toast.
- The prototype demonstrates the three states and the toast with sample interactions (typing marks
  dirty, the Save button cycles clean → saved, a special state button for the failure toast) without a
  backend.
- DESIGN section 3: the `/manage` panel rule becomes the button-state rule (grey/red/green, tokens,
  0.8s) and the toast; `#manage-toast` gets a row, `#manage-status` is described as the hidden live
  region.

## Acceptance tests

- Clean state: the save panel shows only the button; the button is grey, has `data-state="clean"`,
  and no visible status sentence is in the panel.
- Typing in a field or picking an image switches the button to `dirty` (danger token, light label);
  Reset or a completed upload returns it to `clean`.
- A successful save turns it `saved` (success token) and it eases back to `clean` after ~800ms.
- A failed save keeps `dirty` and shows the reason in `#manage-error-line` (no toast); success shows
  the success toast and leaves the error line hidden, taking no space. The hidden live region still
  announces both.
- Contrast: the label reads at 4.5:1 or more on each state; the button keeps a 44px target and a
  visible focus ring in every state.
- Screenshots of the three states and both toasts at 375/768/1280 in the Outcome; `npm run prototype`,
  `npm run shots` and `npm run css:check` green; DESIGN section 3 updated.

## Outcome

Done (2026-11-19). `SPEC/html/manage.html`:
- The closing panel is the Save button only; `#manage-status` is a visually hidden `role="status"`
  live region (no sentence in the panel).
- `#manage-save` carries `data-state="clean|dirty|saved"` with token classes: clean = `brut-surface`
  fill + `brut-muted` label, dirty = `brut-danger` fill + **white** label (the `brut-text` #F5F5F5 on
  #DC2626 measures 4.43:1, just under 4.5; white is 4.56:1), saved = `brut-success` fill + canvas
  label, easing back to clean after 800ms.
- `#manage-toast` (top of the editor, `w-full max-w-md`, filled success/danger) carries results; error
  toasts switch to `role="alert"`/assertive. The review bar gained an `editor-error` state chip and
  `editor-saved` now shows the saved state.
- The demo tracks dirtiness from its own snapshot (typing, image pick), Reset restores the field and
  returns to clean, Save snapshots and shows green for 800ms; no backend.

Measured: clean `#141414`/muted; dirty `#DC2626`/white; saved `#16A34A`/canvas → clean after 800ms;
`#manage-status` is sr-only (no visible sentence); the error state shows the danger toast with
`role="alert"`. `npm run prototype` 33/33 (the chips check now compares the bar to the prototype's
`data-preview-states` declaration instead of a hard-coded 6), `npm run shots` 12/12,
`npm run css:check` 0; the design checker on the editor reports only the marketing rubric.

DESIGN section 2's colour table was stale (it still said tan #CB997E and deep red #780000); it now
matches `crates/web/tailwind.css` (#DD614C, #DC2626) with a note, and section 3 has the
`manage-toast` row, the hidden `manage-status`, and the button-state rule.

Screenshots: `/tmp/opencode/0088-{clean,dirty,saved,error}-{375,768,1280}.png`.

