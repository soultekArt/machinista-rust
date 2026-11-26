# 0098 - ADR and current-doc reconciliation

Status: done
Phase: implement
Blocked by: none
Blocks: 0099, 0104, 0107
Plan: `SPEC/plans/0097-template-boundary-and-stable-baseline.md`
Found by: the ADR-by-ADR audit of 2026-11-24

## Scope

Make the documentation describe the Dioxus tree that exists, without rewriting history. ADR text
keeps its original decision; stale references get an "Amended" note at the end. Historical plans
and changelog entries are not edited.

- **ADR 0001** - `crates/web`, not `crates/server`. The consequence line names the real gate
  commands: `cargo test -p web --no-default-features --features server` and
  `cargo test -p web --all-features`.
- **ADR 0003** - views live in `crates/web/src/pages`; shared assets are served at `/static`, not
  `/assets`; the cited `routes::home::tests::every_page_has_a_prototype` no longer exists. State
  that 0100 adds the replacement guard.
- **ADR 0004** - `/static`, and the real plain-Axum list: `/static`, `/sw.js`, `/__health`,
  `/manage/*`, `/content/media/*`, plus the preview routes; the manifest is a static file; the
  subscribe write is a Dioxus server function.
- **ADR 0007/0008** - the index marks 0007 "accepted, amended by 0008"; 0008 stays as written.
- **ADR 0009** - add the decision "template machinery and application code have one boundary":
  `preview/`, `manage/`, `serve.rs`, `pwa.rs` and the layout primitives never name a page, field,
  route or asset of the current application; the application-owned registry and identity are the
  only replacement point. 0099 implements it.
- **ADR index** - add a Status column; every ADR has a one-line status.
- **`SPEC/WORKFLOW.md`** - rule 4 says Dioxus, not Maud; the prototype/app section names
  `crates/web/src/pages` and `/static`; the Playwright section uses the real commands
  (`cargo test -p web ...`) and stops citing `crates/server/tests/split.rs`; 0104 adds the real
  route guard.
- **`AGENTS.md`** - routes are `/` and `/manage` (`/about` answers 404); `pocketbase/` holds the
  comment, newsletter, editor and content migrations; `shared` holds the template vocabulary and
  the application-owned registry; the project-home list matches the current files.
- **`CONTEXT.md`** - the current colour pair matches `DESIGN.md` section 2 and
  `crates/web/tailwind.css`; mockups have one home (`SPEC/mockups/` or `designs/`, chosen here);
  the `shared` description includes the registry.
- **`SPEC/DESIGN.md`** - sections 2, 5 and 7 name the same tan `#DD614C` and red `#DC2626`;
  section 7 says `/manage` has shipped, not "the next run"; section 1's surfaces match.
- **`README.md`** - no `/about` 200 claim; assets under `/static`; the stale "0024 subscribe
  write once that lands" line is corrected; resolve the `HANDOVER.md` link with 0106; the tests
  block stays the single home for commands.
- **`SPEC/NUMBERING.md`, `e2e/README.md`, `.agents/skills/prototype/SKILL.md`** - assets are
  `/static/...`, not `/assets/...`.
- **`SPEC/issues.md`** - refresh the open template items; remove the `/about` second-page and
  demo-split items that no longer describe the tree; point at this plan for the remaining work.

No behaviour changes in this ticket. 0104 owns the `prod-smoke.sh`/README route details; 0106
owns the archive and `HANDOVER` home; 0099 owns the `init-app` reset checklist. Coordinate the
README edits rather than making conflicting copies.

## Acceptance tests

- A repo-wide search of the live docs (exclude `SPEC/archive/`, `SPEC/demo/`, historical plans
  and changelog entries) finds no `crates/server`, no `data-proto` in Maud, no "assets live at
  `/assets`", and no `/about` route claim.
- `SPEC/adr/README.md` lists 0001-0009 with statuses; 0007's amendment by 0008 is visible.
- `SPEC/DESIGN.md` section 2, section 5, section 7 and `CONTEXT.md` name the same two accent
  values; a `grep` for `CB997E`/`780000` in the live design/CONTEXT text is empty.
- The command lines in `README.md`, `SPEC/WORKFLOW.md`, `AGENTS.md` and `scripts/commit-gate.sh`
  agree (`cargo test -p web ...` in both feature sets).
- `SPEC/issues.md` no longer describes `/about` as a live second page.
- ADR 0009 exists and states the boundary that 0099 implements.

## Outcome

Implemented 2026-11-25. ADRs 0001, 0003 and 0004 keep their decisions and gained dated amendments
with the Dioxus paths (`crates/web`, `crates/web/src/pages`, `/static`, the two `-p web` test
commands, the real Axum route list, `/about` 404). The ADR index gained a Status column, and ADR 0009
records the template/application boundary.

`SPEC/WORKFLOW.md` now says Dioxus RSX, `crates/web/src/pages` and the real test commands; it no
longer cites `crates/server/tests/split.rs` or `target/debug/server`. `AGENTS.md` routes are `/` and
`/manage` (/about 404), its shared description includes the content registry, and its history home is
`SPEC/setup/HANDOVER.md`. `CONTEXT.md` and `SPEC/DESIGN.md` use the current tan `#DD614C` / red
`#DC2626` pair and no longer say `/manage` is the next run. `README.md`, `SPEC/NUMBERING.md`,
`e2e/README.md` and the `prototype` skill use `/static`; `README.md` no longer claims `/about` 200.

The start example is the home page plus the newsletter form; the current registry and identity remain
application-owned for 0099 to move. `SPEC/issues.md` now points at plan 0097 and the live tickets.

Verified: `./scripts/check-skills.sh` exits 0; `git diff --check` clean. The stale-reference greps
over the live (non-archive, non-changelog) documents are empty apart from the original ADR decision
text, which the amendments now qualify.
