# 0024 - Worked backend loop: subscribe form to PocketBase

Status: todo
Blocked by: 0022
Blocks: 0025
Plan: `SPEC/plans/0019-conclude-the-template.md` (drift D5)

## Scope

- Prototype first: `SPEC/html/index.html` `#subscribe-form` gains its three states (idle, success,
  error) as separate examples with stable ids; DESIGN.md section 3 updated.
- PocketBase: additive migration creating the `newsletter` collection (email unique, consent,
  created) and a least-privilege rule (public create only, no public list).
- Rust: `POST /subscribe` (HTMX) validates email, writes through the PocketBase API server-side,
  returns the success/error fragment; 422 on invalid email, 502 when PocketBase is unreachable.
- `views/subscribe_form.rs` mirrors the prototype states. This is the reference implementation a
  new project copies for any HTMX → PocketBase write.

## Acceptance tests

- Unit: email validation table (empty, no `@`, too long, valid, trimmed).
- Route tests with a PocketBase stand-in (same pattern as the comment test): success fragment,
  422, 502; no token or raw PocketBase error leaks to the browser.
- `e2e`: submit the form in the app, see the success state; prototype states match by id.

## Outcome

(pending)
