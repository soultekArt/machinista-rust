# 0089 - Editor save states and toast wired

Status: done
Phase: implement
Blocked by: 0088
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0088 (comment `y59izflj73qi7ys`)

## Scope

- `crates/web/src/pages/manage.rs`: dirty tracking — a signal that starts `clean`, turns dirty when
  any editable field's value differs from the loaded value or an image file is chosen but not yet
  uploaded, and returns to `clean` after Reset or a completed upload. Saving sets `saved` for ~800ms
  then `clean`.
- The closing panel renders 0088's markup: `#manage-save` with `data-state` and the token classes for
  clean/dirty/saved; the visible status sentence is gone; `#manage-status` stays as the visually hidden
  `role="status"` live region (announcing saves, resets, uploads and failures).
- `#manage-toast` shows 0088's success toast; a failed save renders its reason in
  `#manage-error-line` (round 16, `6giahnd3ig0h6mp`) — hidden and empty when clean — and keeps the
  button `dirty`.
- The client reads field values the way it already does on submit; no new endpoint, no migration.
- Tests: a render test pins the three button states' classes/data-state and the hidden live region;
  the browser suite gains records for clean → dirty → saved → clean (and the failure toast), with the
  expected counts updated where the suite counts its records.
- The existing save/reset/upload behaviour is unchanged; only how state is shown changes.

## Acceptance tests

- Typing in a field turns the button `dirty` (danger classes) and `data-state` follows; Reset returns
  it to `clean`; a successful save shows `saved` (success classes) for ~800ms then `clean`.
- Picking an image marks `dirty`; a completed upload returns to `clean` with the success toast.
- A failed save shows the danger toast, keeps `dirty`, and the live region announces it; the panel has
  no visible status sentence in any state.
- Contrast ≥4.5:1, 44px target and focus ring in all three states at 375/768/1280.
- `npm run content-editing`, `npm run card-video`, `npm run check`, `npm run css:check` green; fmt,
  clippy and both test sets green.

## Outcome

Done (2026-11-19). The closing panel is the state machine 0088 designed: `SaveState`
(clean/dirty/saved) drives `data-state` on `#manage-save` with the token classes; a form-level
`oninput` recomputes dirtiness against the loaded values; a picked image is a pending upload until it
lands; Reset, a completed upload and a save return to clean. Success shows `#manage-toast` (green,
`role="status"`, hides after 3s); a failure renders `#manage-error-line` in the panel (`role="alert"`,
hidden and empty when clean) and keeps the button dirty. The visible sentence is gone; `#manage-status`
stays as a visually hidden live region.

Two problems found and fixed while wiring it:
1. Per-input `oninput` made fields *controlled* — the dirty re-render reset the DOM value, so the save
   sent `{"values":{}}` (422 "no values"). Tracking moved to the form (`oninput` bubbles) and the
   fields bind `initial_value`, so typing survives a re-render.
2. The live check clicked Save with Inspect open; the floating sidebar covers the panel, so the test
   closes Inspect first (a test-flow correction, not a product change).

Test-first: `the_save_panel_carries_the_state_without_a_sentence` failed before the change; five new
`content-editing` records pass — no status sentence, starts clean, typing makes it dirty, saved state
shows the toast, afterwards clean. Gates: fmt 0, clippy 0, prod 53, all-features 59,
`npm run check` 12/12 + 34/34, `card-video` ok, `css:check` 0.
