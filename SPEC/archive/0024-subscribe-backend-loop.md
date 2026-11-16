# 0024 - Worked backend loop: subscribe form to PocketBase

Status: done
Blocked by: 0022 (done)
Blocks: 0025 (archived done)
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

## Outcome (2026-11-16)

- **Prototype first:** `SPEC/html/index.html` gained a `subscribe-states-heading` reference with the
  three states as complete copies of the form - `#subscribe-success`, `#subscribe-error`
  (typed value kept, `aria-describedby`), `#subscribe-unavailable`; DESIGN.md section 3 lists the
  three ids. Screenshot: `e2e/screenshots/subscribe-states.png`.
- **PocketBase:** `1750000300_newsletter.js` creates `newsletter` (email uniques, consent,
  consent_at, source), idempotent, additive. Least privilege: `createRule: ""` (public create),
  list/view/update/delete null - live: public list 403, public create 200.
- **Rust:** `routes/subscribe.rs` - `POST /subscribe` in the *base* router (prod and preview alike,
  pinned by `the_subscribe_route_exists_in_both_builds`), form body (`Form`), trimmed validation
  (empty, shape, empty labels, 64-byte local part, 254 cap), consent required, writes through the
  PocketBase API with no token, answers the fragment with its real status (maud alone always sends
  200), PocketBase 400 -> 422, outage -> 502; the reason is logged, never rendered.
- **View states:** `views/subscribe_form.rs` mirrors the prototype states under the swap id
  `#subscribe-form` with `data-proto="footer.subscribe-{success,error,unavailable}"`; a view test
  pins each marker.
- **Defects the work found:** the write's `400 -> 422` arm sat below a catch-all and was dead (a
  duplicate went out as 502); error fragments answered 200 because `maud::Markup::into_response`
  is always `200 OK`; `double..dot@example.com` passed validation (the empty-label check only
  looked at the domain); the error states emitted no state marker at all, so they were
  indistinguishable from the idle form. Each is pinned by a test.
- **Checks:** `cargo test -p server` 35 + 4 + 3, `--features preview` 60 + 4 + 3, fmt, clippy
  `--all-features`, `server::split` both sets.
- **Live, against the running stack:** success 200, duplicate 422, invalid 422, missing consent 422,
  PocketBase stopped 502 (no backend detail in the body), one row stored with `consent_at`.
- **Browser leg:** `npm run subscribe-states` (`e2e/subscribe-states.mjs`) - success, duplicate, and
  the three prototype ids, 5/5. Caveat recorded: HTMX 2.0.4 loads and processes but never issues its
  request in this machine's headless Chromium (a bare HTMX page fails too), so the script submits
  with HTMX when the build supports it and otherwise replays the same body, header and swap and
  says which path it took. The project's own `npm run check` never exercised HTMX before this.
