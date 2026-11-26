# Plan 0097 - Template boundary and stable baseline

Status: done (2026-11-26); tickets 0098-0109 archived
Date: 2026-11-24
Source: the review request in `FEATURE.md`, an ADR-by-ADR audit, and a code/doc cross-check.
ADRs: 0001-0008 audited below; 0009 records the template/application boundary.

## Goal

Make this repository a stable base for a new application. A cloned template must:

1. pass its own gates (`check-toolchain.sh`, `check-skills.sh`, `commit-gate.sh`,
   `prod-smoke.sh`);
2. show the review bar and Inspect for **any** registered view, not only the home page;
3. edit any registered field from Inspect, on the page that owns it;
4. offer `/manage` with the setup -> login -> editor lifecycle for any registry, not only the
   current home fields;
5. keep template machinery (`preview/`, `manage/`, `serve.rs`, `pwa.rs`, the layout primitives)
   free of Soultek names, routes, field keys and page assumptions.

Soultek stays the worked example in this repository. It is moved behind an explicit
application-owned boundary, not deleted.

## What the ADR audit found

The decisions themselves still hold. The drift is in their references and in the parts of the
code that stopped short of the decision.

| ADR | Decision | State | Evidence |
| --- | --- | --- | --- |
| 0001 | `preview` is a compile-time feature | Holds. Prod binary refuses `APP_MODE=preview`; review modules are `cfg`-gated. | `crates/web/src/serve.rs`, `main.rs`, `app.rs`; 54/69 tests pass. |
| 0002 | PocketBase select keys are dash-free; labels in Rust | Holds. `COMMENT_STATUSES` and migrations agree. | `shared::COMMENT_STATUSES`, `1750000100`, `1750000200`. |
| 0003 | `SPEC/html` is the only visual source | Holds, but its paths and its guard are stale. | ADR says `crates/server/src/views`, `/assets`, and a test that no longer exists. |
| 0004 | Dioxus replaces Axum + Maud + htmx | Holds. No Maud/htmx remains. | The consequence list still names `/assets` and a PWA handler. |
| 0005 | One agent-neutral skill folder | Holds. Symlinks and index checks work. | `check-skills.sh`, `.agents/skills`. The current gate fails for other reasons (F12). |
| 0006 | Key/value content plus a typed registry | Types and store exist; the *page* half of the registry is not implemented. | `Page::Home` is hardcoded in layout, `/manage`, Inspect and the JS; see F4. |
| 0007 | `/manage` authenticates a dedicated editor server-side | Holds. Session, HttpOnly cookie, same-origin checks on writes. | `manage/auth.rs`, `manage/session.rs`, `manage/content.rs`. |
| 0008 | First-run setup claims an empty `editors` collection | Holds. Route re-checks emptiness and returns 409. | `manage/setup.rs`, `compose.yaml`; the migration comment is stale (F6). |

## Findings

### F1 - ADR and workflow references describe the pre-Dioxus tree (P1)

- `SPEC/adr/0001-preview-is-a-compile-time-feature.md:12` says `crates/server`; the crate is
  `crates/web`.
- `SPEC/adr/0003-prototype-is-the-single-visual-source.md:12-14` says `crates/server/src/views`
  and `/assets`; the code is `crates/web/src/pages` and `/static`.
- `SPEC/adr/0003...:22` cites `routes::home::tests::every_page_has_a_prototype`; no such test
  exists after the Dioxus port.
- `SPEC/adr/0004...:15` says Axum keeps `/assets`, the PWA manifest and preview routes; the code
  serves `/static`, serves the manifest as a static file, and also has `/__health`, `/manage/*`,
  `/content/media/*` and `/subscribe` (a Dioxus server function).
- `SPEC/WORKFLOW.md:10` still says `data-proto` in Maud; `:34` says `crates/server/src/views`;
  `:52-53` says `cargo test -p server` and `crates/server/tests/split.rs`; both are wrong and
  the split test does not exist.
- `AGENTS.md` describes `GET /about` as a route (it answers 404), and says the review shell's
  frame loads `/about`.
- `SPEC/NUMBERING.md:29`, `e2e/README.md:11`, `.agents/skills/prototype/SKILL.md:25` and
  `crates/web/src/serve.rs:1-2` still say `/assets` for the shared assets. The code uses
  `/static` because Dioxus owns `/assets`.

### F2 - `DEFAULT_HIDDEN_STATUSES` has no exhaustiveness guard (P2)

`SPEC/adr/0002...` says every status except `open` must be hidden. The list in
`crates/web/src/preview/comments.rs:22-29` is correct today, but the test at `:604-614` only
iterates the list it is given. A new `COMMENT_STATUSES` entry would compile and silently leak
into "This run". A test must compare both lists.

### F3 - The review shell maps routes to prototypes by a hardcoded match (P0 for new pages)

`crates/web/src/preview/shell.rs:70-78` is:

```rust
pub fn view_for(path: &str) -> &'static str {
    match path {
        "/about" => "about",
        "/manage" => "manage",
        _ => "index",
    }
}
```

A new route such as `/work` therefore gets `index`: the shell offers the home prototype for
`/work`, opens the wrong prototype in the frame, and files comments under `view = "index"`.
`/about` no longer exists. There is no test that every route has a prototype (F1), and
`has_prototype` only checks whether the guessed file exists, not that the guess is the route's
own view.

### F4 - ADR 0006's page model is not implemented outside `shared` (P0)

`Page` exists and `page_content` stores a page key, but every template path assumes `Home`:

- `crates/web/src/layout.rs:98`: the layout always reads `Page::Home` content. A second page
  would render the home fields.
- `crates/web/src/preview/edit.rs:48`: Inspect lists fields from `Page::Home` content.
- `crates/web/src/preview/edit.rs:192,210`: Inspect saves and resets against
  `Page::Home.key()`, even when the picked field belongs to another page.
- `crates/web/src/preview/inspect.js:323`: uploads hardcode `form.append("page", "home")`.
- `crates/web/src/manage/content.rs:44-47`: `/manage/state` builds the editor from
  `Page::Home` only.
- `crates/web/src/pages/manage.rs:64,85,120`: save, reset and upload hardcode
  `"page": "home"`; `:344,416,485,715` render the breadcrumb, rail and fields from
  `Page::Home`.
- `crates/web/src/manage/content.rs:85-120`: `validate` only checks that the key exists. It
  never checks `field.page == requested page`. A write can create a field of one page under
  another page's key, which no read path will ever render.
- `fields_for_anchor` (`shared/src/content.rs:352-355`) does not filter by page, so two pages
  with the same anchor would list each other's fields.

This is the concrete reason a new mockup does not get a working `/manage` or Inspect "by
default": the machinery is wired to Soultek's one page.

### F5 - Global chrome fields are stored as Home fields (P1, design)

`header.contact_email` and `footer.newsletter_body` are registered on `Page::Home`
(`shared/src/content.rs:244-267`), but they are site chrome, not home copy. A second page would
either share Home's values by accident or need a second copy. ADR 0006 needs a decision: a
site-level page/scope, or documented "chrome is owned by the home page".

### F6 - ADR 0008's migration comment contradicts the shipped setup flow (P2)

`pocketbase/pb_migrations/1750000400_page_content.js` says the editor account is created in
PocketBase's admin UI. ADR 0008 and `manage/setup.rs` implement first-run setup instead. The
comment must say that the migration creates the empty collection and the setup card claims it.

### F7 - The production smoke gate asserts routes the app no longer has (P0)

`scripts/prod-smoke.sh` checks:

- `:60` `/about` answers 200. `crates/web/src/serve.rs:65` answers 404, and `SPEC/archive/0068`
  already records this drift as "needs its own ticket".
- `:60` `/assets/hero-dust-road.png` answers 200. Assets are at `/static`; the demo asset is
  also a leftover.
- `:75` `sw.js` contains `/assets/manifest.webmanifest`. `SPEC/assets/sw.js` precaches
  `/static/manifest.webmanifest`.
- `:86` the prod binary must not contain `pocketbase_comments`, but the collection is
  `prototype_comments` (`preview/comments.rs:16`). The check passes for the wrong reason.
- `README.md:58` repeats the `/about` and `/assets` claims.

`SPEC/archive/0068` already filed this as follow-up work; it was never given an id.

### F8 - The shipped PWA manifest is still the demo identity (P0, user-visible)

`SPEC/assets/manifest.webmanifest:2-4` says "Robert Banziziki | Documentary Filmmaker" and
"Documentary filmmaker portfolio and newsletter." The app is Soultek and `shared::PWA_*`
(`shared/src/lib.rs:110-115`) says Soultek. Nothing reads the constants, and no test compares
the manifest to them. An installed PWA carries the wrong name.

`SPEC/assets/sw.js` precaches `/static/hero-dust-road.png`, the removed demo asset
(`SPEC/assets/hero-dust-road.png` is still in the tree). `crates/web/src/pwa.rs:9-26` only
asserts that every Rust entry appears in the worker; it does not reject extra entries or a
stale manifest.

### F9 - A new project inherits Soultek unless the lifecycle says otherwise (P1)

The template reset is not written down or checked:

- `crates/shared/src/lib.rs` holds `AUTHOR_NAME`, `PRODUCT_NAME`, `PRODUCT_TAGLINE`,
  `CONTACT_*`, `SOCIAL_LINKS`, `LISTEN_LINKS`, `NAV`, `PWA_*`.
- `crates/shared/src/content.rs` holds the complete Soultek field registry.
- `crates/web/src/app.rs:30-35` hardcodes Soultek's description, OG title, OG image.
- `crates/web/src/layout.rs:64` hardcodes the Soultek wordmark; `:214,:249` the copyright;
  `:167-172` the listen field keys; `:191` the `/static/soultek/` icon path.
- `crates/web/src/pages/home.rs` is Soultek's card and video.
- `SPEC/assets/soultek/*`, `SPEC/assets/manifest.webmanifest`, `SPEC/assets/sw.js`,
  `e2e/checks.json` and `SPEC/DESIGN.md` all carry the current app.

`init-app` (`.agents/skills/init-app/SKILL.md`) says to update DESIGN and write tickets, but
never says to replace the identity, registry, views, manifest, assets or measured ids.
`add-feature` does not say how a new page joins `Page`, the registry, the preview shell and
`/manage`. A new project would be "Soultek with a new prototype" until someone guesses the
whole list.

### F10 - `/manage` renders the login state on the server even for a signed-in editor (P1)

`pages/manage.rs:48-56,300` falls back to `manage::setup::initial_view()`, which returns only
Setup or Login (`manage/setup.rs:62-87`). It does not read the session. `layout.rs:21-27` does
read the session for the header. A signed-in editor therefore gets a server-rendered sign-in
card (with a Sign out button in the header) until the client fetches `/manage/state` and
replaces it with the editor. The comment at `pages/manage.rs:1-3` calls this a hydration
limit; for a stable editor lifecycle it should render the editor server-side.

### F11 - The repository gate is currently red for housekeeping reasons (P0 for the workflow)

`./scripts/check-toolchain.sh` exits 3:

- `SPEC/tickets/` is missing (git does not track empty dirs; no `.gitkeep`).
- `SPEC/archive/FEATURE.md` and `SPEC/archive/HANDOVER.md` are in the archive without a
  4-digit id; the user moved them there in the working tree.

`README.md:168` still points at root `HANDOVER.md`, which is deleted. `SPEC/issues.md` still
describes `/about` as the second page and the demo split as open work.

### F12 - `SPEC/plans/0029` still says phase C and D are pending (P1, history)

`SPEC/plans/0029-dioxus-migration-and-skill-set.md:3,109-110` says the demo run (Event RSVP)
and the handover are pending. The repository moved on to the Soultek and content-editing runs.
Either the phase C demo is still required, or the plan must record that it was superseded and
what replaced it. The handover file was moved to the archive without a replacement.
This is why `WORKFLOW` still cites the old `cargo test -p server` commands.

### F13 - Stale app data and stale comments (P2)

- `shared::PagePath`, `SOCIAL_LINKS`, `CONTACT_PHONE_DISPLAY`, `CONTACT_PHONE_HREF` are unused.
- `crates/server/` is an empty leftover directory (untracked; not a crate).
- `crates/web/src/preview/mod.rs:148` has `#[allow(dead_code)]` on `inspect_js_src`, which is
  used at `preview/shell.rs:155`.
- `crates/web/src/content.rs:160` has `#[allow(dead_code)] // wired by 0060/0061` on
  `content`, which is used by `manage/content.rs`.
- `crates/web/src/serve.rs:1-2` describes `/assets`, as above.
- `SPEC/assets/soultek/svg-00.jpg` through `svg-18.*` are extracted source images; at least
  several are not referenced by the prototype or app. The PWA precache still names
  `hero-dust-road.png`.

### F14 - Design tokens disagree across `DESIGN.md` and `CONTEXT.md` (P1)

`SPEC/DESIGN.md:32-33` says tan `#DD614C`, deep red `#DC2626` (the current Tailwind tokens).
`SPEC/DESIGN.md:237` and `:262` still say tan `#CB997E`, deep red `#780000`. `CONTEXT.md:45`
repeats the old pair. Ticket 0088 recorded the table fix but did not propagate it to sections
5 and 7 or to `CONTEXT`. Section 7 also says `/manage` is "the next run", which is now shipped.

## What still holds

The audit is not a rewrite of the ADRs. 0001, 0002, 0004, 0005 and 0008 hold as written; 0003
holds in substance; 0006's storage and validation hold, but its page scope does not; 0007
holds. The fixes below are additive or corrective, and the ADR history keeps its original text
with an "Amended" note rather than being silently rewritten.

## Proposed tickets

All are `Phase: implement`; there is no visual redesign in this run, so no prototype ticket is
needed. Each ticket carries its own tests. The first two are the critical path for a new
project; the rest make the current repository honest.

| Id | Title | Scope | Blocked by |
| --- | --- | --- | --- |
| 0098 | ADR and current-doc reconciliation | Correct 0001/0003/0004 paths, add status/amended notes to the index, add ADR 0009 (template vs application code), fix WORKFLOW/AGENTS/CONTEXT/DESIGN colours/README/NUMBERING/e2e README/prototype skill to `/static`, `-p web`, no `/about`, and the real commands. | none |
| 0099 | Application-owned registry and identity | Split generic content types/helpers from the Soultek registry and identity; one `site` module is the only file a new project replaces; template modules never name `Page::Home`, Soultek fields or Soultek assets. Add the `init-app` "reset the example" checklist (`SPEC/templates/app-reset.md`). | 0098 |
| 0100 | Route -> page -> prototype resolution | Replace `view_for`'s hardcoded match with registry resolution; remove `/about`; add `Page::from_path`/`prototype_name`; guard that every route maps to a page and every page has a prototype (or a declared exception). Add a second-page fixture test. | 0099 |
| 0101 | Page-aware Inspect editing | Payload includes the page; `list/save/reset/media` filter by page; JS sends the frame's page; tests for one anchor on two pages and for a wrong-page write. | 0099, 0100 |
| 0102 | Page-aware `/manage` | `state`, rail, breadcrumb, save, reset and upload use the requested page from `Page::ALL`; `validate` refuses a field key that belongs to another page; move `card.video_id`'s rule out of `manage/content.rs` into the registry. Tests for page selection and wrong-page writes. | 0099, 0100 |
| 0103 | Server-render the signed-in editor | `/manage` reads the session and blocking content on the server and renders Editor, not Login, so there is no sign-in flash; keep the client refresh. Route/component test with a planted session. | 0102 |
| 0104 | Production gate truth | Fix `prod-smoke.sh` (`/`, `/static/...`, no `/about`, `/static/manifest.webmanifest`, `prototype_comments`), update README; add a fast `serve::router` test that `/about` and every `/__preview/*` route are 404 in a prod build, so the gate has a unit guard too. | none |
| 0105 | PWA identity and precache | Make the manifest carry `shared::PWA_*` (generate it or test equality), fix the description/name, remove `hero-dust-road.png` and stale CDN origins from the worker, make the precache test two-way, and remove the demo asset. | 0099 |
| 0106 | Workflow housekeeping | Add `.gitkeep` to the six history dirs, choose the home for `HANDOVER.md`/historical `FEATURE.md` (not `SPEC/archive`), update `README`/`SPEC/issues.md`, and record plan 0029 phase C/D as superseded or done. | none |
| 0107 | Dead-code and leftover cleanup | Remove `PagePath`, `SOCIAL_LINKS`, `CONTACT_PHONE_*` and the empty `crates/server`; fix stale `allow(dead_code)` and `serve.rs` comments; remove unreferenced extracted assets; add the `DEFAULT_HIDDEN_STATUSES` exhaustiveness test. | 0098, 0099 |
| 0108 | Local browser checks find the Dioxus CLI | Resolve `dx` under `$CARGO_HOME/bin`/`~/.cargo/bin` when PATH lacks it, check it in `check-toolchain.sh`, and document the requirement. | none |
| 0109 | In-frame navigation keeps the page context | Publish `data-page`/`data-view` from the app page and read them in Inspect, so a client-side route change does not leave the previous page's fields/comments view. | 0100, 0101 |

## Risks

- **A page-aware registry is a real refactor.** It is test-first and the Soultek registry
  remains the fixture, so the current page is the regression test.
- **`APP_MODE` is compile-time.** None of this changes ADR 0001; the prod split stays a feature
  boundary.
- **The `editors` collection and `page_content` are live data.** No migration is needed for the
  refactor, and `pb_data` is never wiped.
- **The PWA manifest is a user-visible string.** A wrong name survives in an installed app;
  fixing it is a small but real release.
- **Historical documents.** ADRs and changelog entries are amended with notes, not silently
  rewritten; old plans keep their text.

## Acceptance tests

- `./scripts/check-toolchain.sh` and `./scripts/check-skills.sh` exit 0.
- `./scripts/commit-gate.sh --full` exits 0, including both test sets and `npm run check`.
- `./scripts/prod-smoke.sh` exits 0 against a prod image (and `--expect-fail` still self-tests).
- A new page added only to the registry/route modules (the fixture in 0100) gets its own
  prototype toggle, its own `view` for comments, page-scoped Inspect editing, and a `/manage`
  form, with no edits under `preview/` or `manage/`.
- The manifest's name/short_name/description equal `shared::PWA_*`; the precache list equals
  `sw.js`; no demo asset is referenced.
- `DESIGN.md` sections 2, 5 and 7 and `CONTEXT.md` name the same tokens.

## Out of scope

Redesigning the review shell or `/manage`; new application features; changing the comment
schema; a multi-tenant deploy; the Event RSVP demo if 0029 phase C is declared superseded.

## Outcome

Closed 2026-11-26. All eleven tickets (0098-0109) are archived with their outcomes.

Delivered: ADR 0009 and the corrected ADR/doc trail; the `shared::content` template vocabulary and
`shared::site` application registry/identity; route -> page -> prototype resolution; page-aware
Inspect and `/manage`; a server-rendered editor with a hydration seed; `data-page`/`data-view`
context that follows in-frame navigation; the corrected prod smoke gate and router test; the PWA
identity and exact precache; `.gitkeep` history folders and plan 0029 closure; dead asset/code
cleanup; and automatic discovery of the Dioxus CLI.

Verified: `./scripts/commit-gate.sh --full` exit 0 with 21 shared, 60 prod and 76 preview tests,
`npm run check` 12/12 app + 35/35 shell; `npm run content-editing`, `card-video` and
`subscribe-states` green; `PROD_PORT=3100 ./scripts/prod-smoke.sh` exit 0; `check-toolchain` and
`check-skills` exit 0. The review UI and both deploy stacks are live for the developer's review.
