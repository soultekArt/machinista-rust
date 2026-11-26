# 0107 - Dead-code and leftover cleanup

Status: done
Phase: implement
Blocked by: 0098, 0099
Blocks: none
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
Found by: the ADR/implementation audit (F13, F2)

## Scope

Remove the pieces the old tree left behind, and pin the one status rule that currently relies on
a human remembering it.

- Remove the unused `shared::PagePath`, `SOCIAL_LINKS`, `CONTACT_PHONE_DISPLAY` and
  `CONTACT_PHONE_HREF`; if the current app still needs social or phone data, move it into the
  application-owned identity module from 0099 instead of leaving dead constants in the template.
- Delete the empty untracked `crates/server/` directory; nothing in the workspace references it.
- Remove stale `#[allow(dead_code)]` where the item is used: `preview::inspect_js_src` (used by
  `preview/shell.rs`) and `content::content` (used by `manage/content.rs`). Keep the allowance on
  the vendored rust-ui crate and on genuinely test-only values.
- Fix the stale comments: `serve.rs` says `/assets` where the service is `/static`; any other
  comment that still calls the shared folder `/assets` is corrected in 0098, so this ticket only
  takes the code-local ones.
- Remove unreferenced extracted assets (`SPEC/assets/soultek/svg-*.jpg|png`,
  `soultek-logo.png`) once 0105 has removed `hero-dust-road.png`; keep the card artwork, the four
  brand marks and the wordmark actually used. A short reference check (grep the prototype, the
  Rust sources, `sw.js` and the manifest) proves every remaining asset is used.
- Add the missing exhaustiveness test for `DEFAULT_HIDDEN_STATUSES`: every `COMMENT_STATUSES`
  key except `open` is hidden, and `archived` is hidden from every scope. A future status without
  a hidden default must fail the test, not leak into "This run".

## Acceptance tests

- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings` and both test
  sets pass; `SPEC/assets` has no unreferenced file and no demo asset.
- The `DEFAULT_HIDDEN_STATUSES` test fails when a status is added to `COMMENT_STATUSES` and not
  to the hidden list (demonstrated by a temporary local edit, then reverted).
- No `PagePath`, `SOCIAL_LINKS` or `CONTACT_PHONE_*` symbol remains outside historical documents;
  no empty `crates/server` directory remains.
- The stale `allow(dead_code)` attributes are gone and clippy stays clean.
- The active asset set is only the card, the four listening marks, the wordmark and the icon
  files; `sw.js`, `pwa.rs`, the prototype and the Rust views reference them.

## Outcome

Implemented 2026-11-25. Removed the unused `PagePath`, `SOCIAL_LINKS`, `CONTACT_PHONE_*` and the
empty untracked `crates/server/`; removed the stale `allow(dead_code)` on `inspect_js_src` and
`content`, and fixed the `serve.rs` comment to `/static`. The unreferenced extracted `svg-*` images
and `soultek-logo.png` are gone; the remaining assets are the card, the four brand marks, the
wordmark and the icons.

`reset_field` is now `cfg(feature = "preview")`, so a prod server build does not warn about it.
`DEFAULT_HIDDEN_STATUSES` has an exhaustiveness test: every `COMMENT_STATUSES` key except `open`
must be hidden, so a new status cannot leak into "This run".

Verified: `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test -p shared` (21),
prod web tests (59) and preview web tests (76) pass.
