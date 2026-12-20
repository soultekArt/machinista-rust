# 0185 - Required checks config, UI id contract, SSR marker test and orphan-comment flag

Status: done
Phase: implement
Blocked by: none
Blocks: 0186, 0187
Plan: `SPEC/plans/0182-review-harness-hardening.md`
Prototype: `SPEC/html/{home,manage,library,probe,controller}.html` (no visual change)
Comments: none

## Scope

Protect the prototype/app/comment join key and make checks configuration mandatory.

- Commit `e2e/checks.json` (remove from `.gitignore`) and require it in `e2e/lib.mjs` with no
  default/fallback selectors.
- `scripts/check-ui-contract.mjs` + `npm run contract`: validate prototype ids and `data-proto`
  markers against `SPEC/DESIGN.md` §3, Dioxus RSX for `home`/`manage`, duplicate/kebab rules, and
  the committed `SPEC/ids.json` baseline; `--update` is explicit only.
- Add `SPEC/ids.json`; add missing DESIGN rows (`library.main`, `manage.pages`).
- Add home SSR test pinning the `home.*` `data-proto` order against `SPEC/html/home.html`.
- Inspect (`crates/web/src/preview/inspect.js` + `shell.css`): label comments whose element id is
  absent from the current frame as `orphaned` with warning styling.

## Acceptance tests

- Missing or malformed `e2e/checks.json` fails the check run immediately.
- `npm run contract` passes on the committed tree, fails on an un-baselined prototype id/marker
  change, DESIGN omission or RSX drift; `SPEC/ids.json --update` regenerates only deliberately.
- Missing element ids in PocketBase comments render as orphaned in the sidebar.
- Rust home SSR marker-sequence test passes; JS/shell lint passes.

## Outcome

Implemented. `.gitignore` no longer ignores `/e2e/checks.json`; `e2e/lib.mjs` throws a clear error
when `checks.json` is missing/malformed and has no `EMPTY_CHECKS` fallback. Added
`scripts/check-ui-contract.mjs` (`npm run contract`) checking 5 prototypes / 120 ids / 72 data-proto
markers against DESIGN §3, RSX and `SPEC/ids.json`; added `SPEC/ids.json`, DESIGN rows for
`library.main` and `manage.pages`. Added home SSR ordering test
`the_dashboard_marks_match_the_prototype_sequence`. Inspect marks orphaned comments and `shell.css`
styles `.comment.orphan`/`.orphan-label`. Evidence: `npm run contract` pass, missing-checks
simulation fails as expected, web preview tests 65/65.
