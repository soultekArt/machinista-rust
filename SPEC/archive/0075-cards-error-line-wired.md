# 0075 - Cards' plain error line and colours wired

Status: done
Phase: implement
Blocked by: 0074
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Applies: 0074 (comments `0fr2wd0hpsluy51`, `4xra04cmglsbttm`)

## Scope

- The Rust `/manage` view (`crates/web/src/pages/manage.rs`) renders both error paragraphs exactly as
  0074's prototype: the message without the bordered box, in the prototype's text colour, inside the
  existing reserved slot.
- `#manage-error` and `#manage-setup-error` stay, `role="alert"` stays, `hidden` still binds to the
  query flag (`error=credentials|unavailable`, `error=setup`), and the slot's `min-h-*` classes stay
  so showing the message never resizes the card or moves the submit.
- No behaviour change: the same failures show the same message; nothing new is logged or echoed.
- If 0074 moved the colour into `crates/web/tailwind.css` tokens, the compiled stylesheet is
  regenerated (`npm run css`) and `npm run css:check` stays green.

## Acceptance tests

- Render tests: each error paragraph has its id, `role="alert"`, `hidden`, and the slot class; neither
  carries `border-brut-danger` nor a `px-3 py-2` box class; a chosen colour class or token is present.
- Browser: with the error shown and hidden at 375/768/1280, the card's box and the submit position do
  not change (the 0071 invariant still holds with the box removed).
- `cargo fmt --check`, clippy `-D warnings`, both test sets, `npm run css:check` and
  `npm run content-editing` green.

## Outcome

Done (2026-11-18). `crates/web/src/pages/manage.rs` renders both error paragraphs exactly as 0074's
prototype: the message in body text led by a mono tan `Error` label, no `border-brut-danger` box and
no box padding. `#manage-error` / `#manage-setup-error`, `role="alert"`, the `hidden` binding to
`error=credentials|unavailable` / `error=setup` and the reserved slots (`min-h-[60px] md:min-h-10`,
`min-h-20 md:min-h-[60px]`) are unchanged, so the card cannot resize.

Test-first: `the_error_lines_are_plain_text_with_an_error_label` failed on the box class before the
change and passes after, covering both views (id, role, slot, label). Gates: `cargo fmt --check` 0,
clippy `-D warnings` 0, `cargo test -p web --no-default-features --features server` 50 passed,
`--all-features` 56 passed, `cargo test -p shared --all-features` 15 passed, `npm run css:check` 0,
`npm run content-editing` ok (the cards' flow still works live), `npm run check` 12/12 + 33/33.
