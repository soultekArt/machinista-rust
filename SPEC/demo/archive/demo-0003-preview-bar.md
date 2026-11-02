# 0003 - Preview top bar

Status: done
Blocked by: 0002
Blocks: none

## Scope

- `views/preview_bar.rs`, only rendered when feature `preview` is on and mode is preview.
- Buttons: Prototype (toggles iframe overlay), Inspect (toggles sidebar).

## Acceptance

- Layout test asserts the bar is present under the feature and absent otherwise.

## Outcome (2026-11-02)

- `preview::bar_markup(view)` renders the bar, iframe and sidebar; layout emits it only when a page names its prototype (`base_layout_in(..., Some("index"), ...)`).
- Shown/hidden via the `hidden` class because `.fixed`/`flex` override the `hidden` attribute.
- Tests: bar present with the feature, absent without it, absent on pages with no prototype.
