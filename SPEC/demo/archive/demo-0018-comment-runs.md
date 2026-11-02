# 0018 - Comment scopes: current run, archived status, archived comments filed with tickets

Status: done
Blocked by: none
Blocks: none
Source: live request 2026-11-02: "add the status archived meaning a comment of an older feature run, the related tickets in /SPEC/archive, the current preview has to show comments of the current run, open / validated or skipped (ALL)".

## Scope

- New status `archived` (older feature run) and a `run` field on `prototype_comments`; labels in `shared::REVIEW_RUNS` / `COMMENT_STATUSES`, current run `r001`.
- Sidebar scopes: `active` (default: this run, actionable), `open` (every run, actionable), `all` (this run incl. validated and skipped; archived never). Archived comments are reached from `SPEC/archive`, not the preview.
- The sidebar shows the current run and where archived comments live (`GET /__preview/run`).
- Server migration `1750000200` replaces the collection by schema (0.40 cannot add fields), copying records; `1750000201` finalises the copy on an existing database.

## Acceptance

- Filters pinned by tests, including that `all` excludes `archived` and `open` spans runs.
- New comments carry `run` = current run (test + live).
- Live: 3 scopes return the expected sets; archived smoke record invisible everywhere.

## Outcome (2026-11-02)

- Schema: `run` field + `archived` value live; 3 existing records kept (ids unchanged), smoke record set to `archived`.
- Live scopes: active 2, all 4 (validated x2, open x2), open 2; `/__preview/run` -> `{"label":"First run","run":"r001"}`; sidebar shows `run r001 · First run · archived comments: SPEC/archive`.
- Bug found and fixed by the live run: new comments were created without a run and matched no scope; the payload now sets it, pinned by test.
- Archiving a comment is now the last step of `/apply-comments` step 7, recorded in the archived ticket.

## Review-gate follow-up (2026-11-02)

- `list_filter` rewritten: `all` = `view && run && status != "archived"` (nothing else filtered), `active` = `view && run && hidden-set`, `open` = `view && hidden-set` (spans runs). Removed the redundant closure in the hidden-status mapping.
- Tests: `every_status_has_the_expected_visibility_in_each_scope` (7 statuses x 3 scopes) and `in_progress_and_implemented_are_listed_only_by_all_scope`; the original two filter tests kept.
- Live: temporarily set `follow-me` to `in_progress` and `latest-films` to `implemented`; scopes returned active 0, all 4 (`validated`, `validated`, `in_progress`, `implemented`), open 0. Both restored to `open` afterwards (active 2 / all 4 / open 2).
