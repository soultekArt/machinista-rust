# Plan 0019 - Conclude the template

Status: in progress
Date: 2026-11-02
Source: `INIT.md`, `HANDOVER.md`, review of the state at commit `e3fe698`

## Goal

Close the gap between what `INIT.md` asks of the template and what it delivers, so a new project
starts from a working contract instead of known drift. `HANDOVER.md` section 2 marks the
prototype → review → implement → compare loop as done; this plan closes the rest: the review bar
the request actually specifies, the PWA it promises, a prod build that has been run, a review loop
whose comment and ticket statuses cannot silently diverge, one worked backend loop, and the demo
content removed.

## Drift found (evidence)

| # | Requirement | State | Evidence |
| --- | --- | --- | --- |
| D1 | `INIT.md` lines 36-40: preview bar has a **Prototype** button that switches the view to the rendered `SPEC/html/index.html`, plus **Inspect** | Only **Compare** exists: two iframes stacked vertically (prototype above, implemented below), a side-by-side nobody requested, plus a second render path (`?__preview_frame=1`) | `crates/server/src/routes/preview/mod.rs:354-370`, `routes/preview/inspect.js:35-46`, test `preview_bar_offers_compare_both` (`views/layout.rs:207`) |
| D2 | `INIT.md` line 1: app "can be installed as PWA" | Nothing: no manifest, service worker, icons or `theme-color` anywhere | repo-wide grep for `manifest` / `webmanifest` / `serviceWorker` |
| D3 | `INIT.md` line 1: "deployed on the web as web application" | Prod image never built (`HANDOVER.md` 3.6); no deploy or runtime config story beyond compose | `compose.yaml` profile `prod`, `Containerfile` |
| D4 | `INIT.md`: iterations "so status of comments, completion or related tasks are all in sync" | Comments carry no ticket link or status transition route; sync is enforced only by an agent reading `apply-comments` | `preview/mod.rs` routes: only GET list + POST create |
| D5 | `INIT.md`: backend updates go through the prototype first | Policy only; no worked HTMX ↔ PocketBase example to copy | `routes/home.rs` subscribe form is static |
| D6 | Template usable by a new project | Demo content in `crates/shared`, demo only in `SPEC/demo/`; `/dashboard` hard-codes "PocketBase Integration Status: Connected" | `crates/server/src/routes/dashboard.rs:8`, `crates/shared/src/lib.rs` |
| D7 | Docs describe the implementation | `HANDOVER.md` 1.3-4, `SPEC/WORKFLOW.md` "Prototype button compares", `CONTEXT.md` "preview bar gained Compare", `feature` skill step 6 "Compare in the preview bar" | those files |

## Decisions

- **D1 is fixed first.** It is the daily surface of the review loop and its test pins the drift.
  The requested behaviour wins: one **Prototype** button that switches the page to the raw
  `SPEC/html/<view>.html`, plus **Inspect**. **Compare is removed** (user decision, 2026-11-02):
  keeping it as a third button reintroduces the unrequested second render path, and app-vs-prototype
  equivalence is still proven by `npm run check` (`shots.mjs` measures both sides, `compare.mjs`
  checks component order and shared assets through the Prototype view).
- The prototype stays a standalone artefact: no review chrome is added to `SPEC/html/*.html`.
  The way back is the same bar button, pressed and darkened while the prototype shows (user
  decision, 2026-11-02) - no separate "back" button.
- D2 ships with the review tooling excluded from the service worker cache, so a cached page can
  never resurrect `/__preview` in a prod-like context.
- D4 becomes a server route (PATCH status / link ticket) so the sidebar and the `apply-comments`
  skill drive the same state machine from `shared::COMMENT_STATUSES`; no second list of statuses.
- D5 is one vertical slice (subscribe form → PocketBase), archived as the reference implementation.
- D6 is last: deleting `SPEC/demo/` is only safe once D7's docs no longer reference it.

## Ticket graph

| Ticket | Title | Blocked by | Scope |
| --- | --- | --- | --- |
| 0020 | Prototype button replaces Compare | - | UI (preview only) |
| 0021 | PWA baseline (manifest, icons, service worker) | - | UI + server route |
| 0022 | Prod image built, run and documented | 0020 | build/release |
| 0023 | Comment status and ticket link from the review UI | 0020 | backend (prototype first) |
| 0024 | Worked backend loop: subscribe form to PocketBase | 0022 | backend (prototype first) |
| 0025 | Remove demo content and the stub dashboard | 0021, 0022, 0024 | cleanup |

## Risks

- Removing Compare removes the only in-browser app/prototype view. Mitigation: `npm run check`
  keeps both legs and is already the gate for `validated` comments (`SPEC/WORKFLOW.md`).
- The PWA service worker is the one piece that survives a deploy; a bad cache strategy outlives a
  rollback. Scope it to static assets, never to HTML with `preview` data.
- 0023 adds the first write route for comments besides POST; it must keep the admin token
  server-side (invariant already pinned by `creates_a_comment_with_the_element_id_and_keeps_the_token_server_side`).
- 0024 needs a PocketBase collection plus migration; the chain is irreversible
  (`AGENTS.md` invariant), so the migration is additive only.

## Architecture change (2026-11-02, ticket 0020)

The review bar became a **shell**, per the owner's direction: the bar and the Inspect sidebar are the
wrapper's chrome; the reviewed page renders in one frame the wrapper owns.

- The app document carries no review chrome. In preview, the middleware reaches the page handler
  through a shell wrapper: `GET /` answers the page's `<head>` plus the shell markup (bar, frame,
  sidebar) and none of the page's body. The frame loads the page's clean document
  (`GET /?__preview_frame=1`, the handler's own output) or, on **Prototype**, the raw
  `/__preview/prototype/<view>`.
- Screen presets (Desktop/Tablet/Mobile) set the frame's width through one CSS variable; the bar,
  the frame's top edge and the sidebar are positioned from the same bar-height variable.
- Inspect is a region: `--side-w` narrows the frame, and the sidebar's colours are `SHELL_CSS` rules because
  it is built at runtime (Tailwind only compiled what the page head showed). Picks happen inside the
  frames: an injected picker posts `{type:"preview-pick"}` to the shell while Inspect is open, and a
  `data-proto` pick resolves to its visible twin's `#id`, so both displays write the same comment key.
- The frame's own navigations drop the frame flag. `is_frame` therefore also accepts a same-host frame
  referer **on any path** (an in-frame link is cross-path), and the shell re-adds the flag to same-origin
  link clicks inside the frame: the referer alone fails on the second click, because the nested shell has
  a Home link of its own. Last line of defence: a frame that ever contains `#preview-bar` is replaced by
  the clean document, and an empty page document (an unknown route's 404) sends it back to the app.
- Consequences: app and prototype are measured as equals (`npm run check` uses the clean document);
  there is no scrollbar lock and no scroll restore to keep pixels equal; and the shell document must
  never render the page itself (a regression the browser check now pins).

## Out of scope

Native app bundles (INIT.md: future step), CMS/admin UI, multi-tenant deploy, GitHub integration.
