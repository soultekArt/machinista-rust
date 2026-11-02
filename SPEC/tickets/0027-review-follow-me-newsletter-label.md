# 0027 - Newsletter label above the social links in the footer

Status: done
Blocked by: none
Blocks: none
Source: review comment `ihlf9kid2nq8czd` (run r001, view `index`, element `follow-me`) -
"Add a Newsletter label above the social links."

## Scope

- Prototype first: `SPEC/html/index.html` `#follow-me` (line 122), new label above the `<ul>`.
- Rust: `crates/server/src/views/layout.rs` `#follow-me` section, `data-proto="footer.follow-me"`.
- The label sits above the social list; it must not collide with the `#subscribe-form` section,
  which owns the newsletter action.

## Acceptance tests

- Prototype keeps the new label (id-stable) and the app mirrors its classes and `data-proto`.
- `npm run check` parity for the footer leg.

## Outcome (2026-11-02)

- Prototype `#follow-me-newsletter` above the social list; Rust mirrors it with the same id, class and
  `data-proto="footer.follow-me-newsletter"`.
- Test: `the_footer_labels_the_social_links_as_newsletter` (id, marker, label before the list).
- Comment `ihlf9kid2nq8czd`: `implemented` → `validated` (human) → `archived` via the endpoint.
