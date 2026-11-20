# 0090 - The pick crosshair follows Inspect, not the display

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: none (review-tooling defect, reported by the developer)
Applies: developer report 2026-11-19: "toggling prototype mode switches the cursor to a crosshair for selecting; expected only when Inspect is active"

## Scope

`crates/web/src/preview/mod.rs` injects the pick cursor with

```css
[data-preview-pick] #main-content *, [data-preview-pick] [data-proto] { cursor: crosshair }
```

which matches the attribute's **presence**. `picker.js` writes the attribute on every frame load
(`data-preview-pick=""` when picking is off, `"on"` when on), so every preview frame shows the
crosshair the moment the picker loads — in the app display and the prototype display alike — even
with Inspect closed.

- The style keys on the value: `[data-preview-pick="on"]`, exactly as the picker's own click guard
  (`!== 'on'`) already does.
- Nothing else changes: with Inspect open the crosshair stays, picking works, and the prototype
  display offers it only while Inspect is open.

## Acceptance tests

- Prototype display, Inspect closed: `#main-content *` and `[data-proto]` compute `cursor: auto`
  (never `crosshair`).
- Prototype display, Inspect open: they compute `crosshair`.
- The app display behaves the same way (crosshair only with Inspect open).
- `npm run prototype` and `npm run check` green, with the new record counted.

## Outcome

Done (2026-11-19). `crates/web/src/preview/mod.rs` injects the pick cursor with
`[data-preview-pick="on"]` instead of the attribute-presence selector. The picker writes
`data-preview-pick` on every frame load (`""` off, `"on"` on), so the presence selector armed the
crosshair in every preview frame — the prototype display included — the moment the picker loaded.
Now the value decides, matching the picker's own `!== 'on'` guard.

Evidence: a new shell record, "the pick cursor follows Inspect, not the display", failed first
against the old build (`{"cursorOff":{"content":"crosshair","component":"crosshair"},"cursorOn":"crosshair"}`)
and now passes (`{"cursorOff":{"content":"auto","component":"auto"},"cursorOn":"crosshair"}`). The
prototype suite is 34/34 (expected count raised to 34), `npm run check` 12/12 + 34/34, fmt 0,
clippy 0.

