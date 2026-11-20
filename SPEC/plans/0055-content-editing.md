# Plan 0055 - Content editing: Inspect and /manage

Status: done (2026-11-20)
Date: 2026-11-16
Source: `FEATURE.md` (the inspect, `/manage` and static-asset paragraphs) and the grill of 2026-11-16.
ADRs: 0006 (key/value store + typed registry), 0007 (editor account), 0008 (first-run setup while
`editors` is empty); 0001 (preview is compile-time) and 0003 (prototype is the source) apply.

## Goal

The artist changes the home page's copy, tarot artwork, video id and links without a deploy: from
Inspect while developing, and from a login-protected `/manage` in production. Content lives in
PocketBase and falls back to the static values the page already has.

## Decisions taken

1. **Editor identity.** A dedicated PocketBase auth collection `editors` (one account), checked
   server-side; the PocketBase token stays on the server, in an in-memory session behind an
   HttpOnly, SameSite=Strict cookie scoped to `/manage` (ADR 0007).
2. **Storage.** `page_content` rows (`page`, `key`, `value`, `asset`, unique page+key), public read,
   editor write. The typed field registry (label, kind, anchor, static default) lives in
   `crates/shared`; writes are validated against it and unknown keys are refused (ADR 0006).
3. **Fields in this run.** All visible copy, the card artwork and the links:

   | Key | Kind | Edits (prototype id) | Static fallback |
   | --- | --- | --- | --- |
   | `hero.title` | text | `hero-title` | `shared::PRODUCT_TAGLINE` |
   | `card.image` | image | `tarot-card` | `/static/soultek/card-the-dancer.png` |
   | `card.alt` | multiline | `tarot-card` | the artwork's alt text |
   | `card.label` | text | `tarot-card` | "Play the video for The Dancer" |
   | `card.video_id` | text | `card-video` | `L0pX3p9YzhU` |
   | `listen.spotify` | url | `listen-links` | the Spotify album |
   | `listen.youtube_music` | url | `listen-links` | the YouTube Music playlist |
   | `listen.apple_music` | url | `listen-links` | the Apple Music album |
   | `listen.instagram` | url | `listen-links` | the Instagram profile |
   | `header.contact_email` | email | `site-nav` | `shared::CONTACT_EMAIL` |
   | `footer.newsletter_body` | multiline | `newsletter` | the current sentence |

   Logo, brand icons, form chrome, SEO/meta and the copyright stay code-owned (a later run).
4. **Surfaces.** `/manage` ships in prod (one view, two states: login, then the Home form). Inspect
   gains an Edit action on a picked element in the preview build only. Both call one server-side
   content service and the same validation; the preview write path keeps the existing admin-token
   pattern, prod uses the editor session.
5. **Save is live.** A save writes PocketBase, invalidates the read cache and the next request shows
   it. Reset removes the row and the field falls back. Reads are server-side with a 30s cache; a
   PocketBase outage renders every fallback.
6. **Images.** Uploaded to the record (`png`/`jpeg`/`webp`, ≤5 MB), served by the app at
   `/content/media/<page>/<key>?v=<updated>`, with the static file as the fallback. No PocketBase
   URL in the page and no hotlink. No resizing in this run.
7. **One page now.** The registry is keyed by page; `/manage` lists the Home form and grows a page
   selector when there is a second page.
8. **No public link** to `/manage`; it is reached by URL.

## Tickets

| Id | Phase | What | Blocked by |
| --- | --- | --- | --- |
| 0056 | prototype | `/manage`: one view, two states (login; editor), field rows, ids and DESIGN.md rows. No backend. | none |
| 0057 | implement | `editors` and `page_content` migrations; the field registry in `shared`; the read service (PocketBase + static fallback + 30s cache). | none |
| 0058 | implement | Editor login/logout and the server-side session; HttpOnly cookie, same-origin guard, route tests. | 0057 |
| 0059 | implement | Content write API: validate, save, reset, upload, `/content/media/...`, cache invalidation; tests. | 0057 |
| 0060 | implement | The `/manage` view wired to 0058/0059: login state, Home form, image preview/upload, save/reset/status, sign out. | 0056, 0058, 0059 |
| 0061 | implement | The home page reads content: title, card image/alt/label, video id, listen URLs, contact email, newsletter body; static fallbacks; render tests. | 0057, 0059 |
| 0062 | implement | Inspect editing in the preview shell: a picked element lists its fields and saves through the preview-only write path. | 0057, 0059 |
| 0063 | implement | End-to-end: `e2e/content-editing.mjs`, docs, changelog. | 0060, 0061, 0062 |
| 0064 | prototype | `/manage` login: only the sign-in card, centred. | none |
| 0065 | implement | `/manage` renders one header and the thin footer (no public listen/newsletter); applies 0064. | 0064 |
| 0066 | implement | Inspect content panel: readable field blocks, uncramped. | none |
| 0069 | prototype | `/manage`: setup card for an empty `editors` collection; the login card loses its subtitle. | none |
| 0070 | implement | First-run editor setup: empty check, `POST /manage/setup`, create + sign in; login subtitle removed and the error slot applied; applies 0069 and 0071. | 0069, 0071 |
| 0071 | prototype | `/manage` login and setup cards reserve the error line, so showing an error never resizes the card. | none |
| 0072 | prototype | `/manage` editor layout: page rail, four grouped field sections, closing Save/status panel. | none |
| 0073 | implement | The CMS layout rendered from the registry (pages + sections), editor state only; applies 0072. | 0072 |
| 0074 | prototype | `/manage` cards: the error message without the red enclosing box, minimalist colour. | none |
| 0075 | implement | The cards' plain error line and colours wired; applies 0074. | 0074 |
| 0076 | prototype | Editor: breadcrumb under the logo (no rail, no heading block), collapsible registry groups, no display type on `/manage`, header sign-out while signed in. | none |
| 0077 | implement | The editor layout above rendered from the registry, sign-out in the header; applies 0076. | 0076 |
| 0078 | prototype | Prototype state chips move into the review shell's yellow bar, prototype display only. | none |
| 0082 | prototype | `/manage` chrome: breadcrumb in the body below the header, slim collapsible page rail with a toggle; 0077 applies it. | none |
| 0083 | prototype | `/manage` polish: one breadcrumb crumb (`Home`), no section hints, borderless rail toggle. | none |
| 0084 | implement | The polish above wired; applies 0083. | 0083 |
| 0085 | implement | Inspect picks a section header (`#manage-section-*`) instead of collapsing it while picking is on. | none |
| 0086 | prototype | Home: the listen band centred and tight under the card. | none |
| 0087 | implement | The listen band wired; applies 0086. | 0086 |
| 0088 | prototype | Editor: no status sentence; the Save button shows clean/dirty/saved on the design tokens, plus a toast for results. | none |
| 0089 | implement | The save states and toast wired; applies 0088. | 0088 |
| 0090 | implement | The pick crosshair follows Inspect, not the display (developer report). | none |
| 0091 | prototype | Editor closed by two vertical rules that run down to the footer's top line. | none |
| 0092 | implement | The closed panel wired; applies 0091. | 0091 |
| 0093 | prototype | Editor refinements: right-separator padding, half-width rail, no save toast, red fading error. | none |
| 0094 | implement | The refinements wired; applies 0093 and 0095. | 0093, 0095 |
| 0095 | prototype | The groups' rules close the right corner too: the column's inset moves off the form. | none |

## Risks

- **PocketBase 0.40 cannot add a field in place.** The two collections are new records in one
  additive migration; later fields are registry entries, not migrations (ADR 0006).
- **Session in memory.** A server restart signs the editor out; one editor makes this acceptable.
- **A single app instance.** Cache invalidation is in-process; a second replica would need at most
  the 30s TTL to converge. Documented, not built.
- **PocketBase down.** The public page must render all fallbacks; `/manage` reports the outage. The
  read path never returns a half-filled page.
- **Uploaded weight.** ≤5 MB and no resizing; a large artwork is the editor's choice.
- **Preview and prod can share a database in a staging setup.** An Inspect save is live; the shell
  warns in the sidebar.
- **The token is the crown jewel.** It stays server-side, in a cookie the JS cannot read; no route
  echoes it and raw PocketBase errors never reach the page.
- **`anchor` couples a field to a prototype id.** Renaming an id is a contract change (DESIGN.md
  section 3), not a rename on one side.
- **Parity check vs content.** `npm run check` compares the static page; the content-editing check
  resets every field it saves, and a live edit is reset before the gate. A long edited title would
  otherwise wrap and move the card.
- **The end-to-end check needs an editor.** It creates a temporary `editors` account through the
  admin API, runs, and deletes it; no credential is committed.

## Acceptance tests

- Phase 1: `npm run prototype` and `npm run shots` on `/manage`; every id in DESIGN.md section 3
  exists; the two states render at 375/768/1280 without horizontal scroll.
- Phase 2: `cargo fmt --check`, clippy `-D warnings`, both test sets; `npm run check`; the new
  `npm run content-editing` check proves login, a text save shown on the home page, an image upload,
  a reset back to the static value, sign out, and that an unauthenticated write is refused.
- No credential appears in any response; a wrong password and an unknown field key are 401/422; a
  5 MB+ or `image/svg+xml` upload is refused; a PocketBase outage still renders the static page.

## Review round 9 (2026-11-17)

Five comments on the `/manage` view. `704ambu1f7h1ixh` (duplicate header), `sqlwpaog0tht99e` (listen
banner) and `kh5ex45p3c9zr0w` (newsletter) are one layout regression: the route stacks the public
`Shell` and `ManageShell`, so the frame has two headers and the public footer -> 0065. `78ppt30mttrsj7y`
("keep only the login page and center it") is a visual change -> 0064 first, then 0065. `v4wrj8lpvsouvpx`
(the Inspect content panel is cramped) -> 0066.

## Review round 10 (2026-11-18)

Two comments on `/manage`. `b189yyy9s3ew24u` (keep sign-in, remove the card's subtitle) is a copy
change. `2nmvmyo42k6i8e7` (offer sign-up when no editor exists) is new behaviour: the account can
only be created in the PocketBase admin UI today, so the first deployment gets a setup card that
exists only while `editors` is empty (ADR 0008). The pair is 0069 (prototype) -> 0070 (implement):
the setup state is designed and reviewed before Rust, and the subtitle change rides the same two
tickets.

## Review round 11 (2026-11-18)

Four comments after the 0069 review. `bq7zr5uhnpodily` and `58l0a2wrwaqz6s1` are one defect: the
login and setup cards grow when their error line appears, and the centred card then moves. The fix
is a reserved error slot in both cards -> 0071 (prototype), applied by 0070 alongside 0069, so the
backend ticket owns both cards' final layout. `mxcybv14670cd8b` asks for a left page menu and
`oeljub23f4kh2cc` for a CMS-style editor layout; they reshape one pane, so they share a pair rather
than two redesigns: a rail listing the registered pages (Home today), the fields grouped into Hero /
Tarot card / Listening / Contact and newsletter, and one closing Save/status panel (in flow; a
sticky bar hid focused fields) -> 0072 (prototype) and 0073 (implement). The plan's "one page now"
decision 7 is pulled forward as a list that grows by a row. Setup and login stay card-only; both
comments' changes appear only after signing in.

## Review round 12 (2026-11-18)

Eight comments left while reviewing 0069-0073; the developer answered each clarification. `0fr2wd0hpsluy51`
(login) and `4xra04cmglsbttm` (setup) are one change: the error message loses its red enclosing box and
gets a quieter colour, while 0071's reserved slot keeps the card from resizing -> 0074 (prototype) and
0075 (implement). `bom66xnxabe12yg` ("remove") was withdrawn and is `wontfix`, no ticket.

The editor comments are one reshape, so they share a pair: the breadcrumb under the logo replaces both
the page heading block and 0072's rail; the four registry groups become collapsible; no display type
remains on `/manage`; and the header's "Get in touch" becomes the sign-out while signed in
-> 0076 (prototype) and 0077 (implement). The rail added in 0072/0073 is therefore retired after one
review round - the breadcrumb is the page indicator, and `Page::ALL` grows the trail rather than a
sidebar.

`gbnibj9j9yj9r3m` is review tooling, not the app: the prototype state chips leave the page and move
into the shell's yellow bar, visible only in the prototype display -> 0078, which also makes the shell
ask a prototype for its states instead of hard-coding `manage`.

0078's phase is `implement`, not `prototype`: the yellow bar is the review shell's own chrome
(`crates/web/src/preview/shell.rs`), rendered by Rust and never present in `SPEC/html`, so the
`prototype` skill's "do not touch Rust" rule applies. The bar's design is specified in the ticket and
reviewed in preview after it lands.

## Review round 13 (2026-11-19)

`opncxxm459qrjt7`: the breadcrumb 0076 placed in the site header belongs to the body — just below the
header, showing the page and any sub-pages — and the editor needs a slim, collapsible page menu on
the left (a column at ≥768, a row on phones) that expands to sub-pages. 0076's rail had been removed
in round 12; this brings it back as the page selector, with the breadcrumb above the content. The
revised chrome is 0082 (prototype); 0077 applies 0082 instead of 0076's header breadcrumb, so
0077's four editor comments stay `in_progress` until that lands.

## Review round 14 (2026-11-19)

Four comments after 0082/0077. `6savf77forx89sm` (the breadcrumb should show only the page being
edited, not `Soultek / Manage`), `594plr4mzsu9nvb` (the section hints are noise next to the names) and
`d8vx4eanmww1sr5` (no border around the collapse chevron) are one polish pass -> 0083 (prototype) and
0084 (implement). `m7ajmn2ofwwtp2f` is review tooling: a section header is a `summary`, so 0081 lets
the click through and it collapses; while picking is on the header should select its
`#manage-section-*` instead -> 0085 (implement, no prototype surface).

## Review round 15 (2026-11-19)

`60r2jzjw5f9kfux`: the listening links should read as the hero's last line - centred and tighter
under the card - rather than a footer band a screen's padding away. They stay in the footer band
(the newsletter and notice below are untouched) -> 0086 (prototype) and 0087 (implement). This is
the first comment of the round on the home page; the plan's surface is otherwise `/manage`.

`aq2mjs9kcb1dpeb` ("the title and the content has to be centered to the page", left on `#listen-links`)
arrived during 0084/0085/0087. The listen heading and links are centred by 0086, and the developer
confirmed it is done; no new ticket, the comment is linked to 0086 for the record.

## Review round 16 (2026-11-19)

`y59izflj73qi7ys`: the closing panel's running commentary should go; the Save button itself carries the
state. Clarified with the developer: design tokens, not literal traffic lights (`clean` grey, `dirty`
`brut-danger` with light text, `saved` `brut-success` easing back to grey after ~800ms); failures and
confirmations surface as a toast instead of the panel text; dirty means a field differs from the loaded
value or an image is picked and not yet uploaded, and Reset/upload/save return to clean. The hidden live
region keeps announcements for screen readers -> 0088 (prototype) and 0089 (implement). The earlier
0086/0087 pair (`0086` the listen band) is recorded above.

## Review round 17 (2026-11-19)

`s2l7wjkl2s9c6zl`: the editor should read as a closed panel - a right separator closing the content
column, and both vertical rules (the rail's line and the new right line) running down until they meet
the footer's top line rather than stopping at the content's height. The page sheds its bottom padding
in the editor state and the editor/row stretch so the columns reach the footer; the cards keep their
padding -> 0091 (prototype) and 0092 (implement).

## Review round 18 (2026-11-19)

Four comments after 0092. `kfap2snmcpkytd7` (the right rule needs the same inset as the left one) and
`hgzgqzaiemx28wo` (halve the rail) are layout; `lhuxvq0b17bjk3k` says the saved state should not carry
a green toast - the button alone confirms - and `9xa5mazj35memet` makes the inline error red text
without a border, fading on the button's 800ms clock. One pair -> 0093 (prototype) and 0094 (implement).
Note: the palette's red (#DC2626) as text on the panel measures ~4.3:1, just under AA for small text;
the rate is recorded in 0094's Outcome because the developer asked for red text and it is the only red
token.

## Review round 19 (2026-11-19)

`f3bqwut47iph0it` (on `manage-section-hero`): the 0093 right inset stopped the groups' top rules 40px
short of the new right rule, so the left corner closes at the rail's line while the right one stays
open. The rules must reach both vertical rules (the fields and the panel keep their inset) -> 0095
(prototype); 0094 applies it too, so the wired ticket carries the final class layout.

## Outcome

Done (2026-11-20). All 40 tickets behind this plan are in `SPEC/archive/`: 15 prototype (0056, 0064,
0069, 0071, 0072, 0074, 0076, 0079, 0082, 0083, 0086, 0088, 0091, 0093, 0095) and 25 implement (0057-0063,
0065-0068, 0070, 0073, 0075, 0077, 0078, 0080, 0081, 0084, 0085, 0087, 0089, 0090, 0092, 0094), across 19
review rounds.

Delivered: the `editors` auth collection and the `page_content` store with the typed registry in
`crates/shared`; editor sign-in with an opaque HttpOnly cookie and a first-run setup card while the
collection is empty (ADR 0008); the content write API with validation, reset, uploads and
`/content/media/...`; the home page reading content during SSR and hydrating from the embedded JSON,
with every static fallback intact; `/manage` as a CMS-style editor (body breadcrumb, collapsible page
rail, four collapsible registry groups, a closing save panel whose button carries clean/dirty/saved,
red fading error text, no status sentence, no save toast); Inspect editing in the preview build; and
the review shell's own work asked for along the way (prototype state chips in the yellow bar, the
section-header pick, the cursor following Inspect, controls staying usable while picking).

Verified: `./scripts/commit-gate.sh --full` exit 0 (fmt, clippy `-D warnings`, both test sets,
toolchain + skills, `npm run lint`, `npm run check` 12/12 and 34/34) after rebuilding the preview;
`npm run content-editing` green on all 23 records, including the 0091/0093/0095 geometry (rail 112/64,
rules 208..1183 against the form's 208..1184, 41px insets) and the save states. The run's `r002`
comments are retired: six validated (`s2l7wjkl2s9c6zl`, `kfap2snmcpkytd7`, `hgzgqzaiemx28wo`,
`lhuxvq0b17bjk3k`, `9xa5mazj35memet`, `f3bqwut47iph0it`) and archived with the rest of the run, and
`REVIEW_RUNS` gains `r003`, so the next feature starts on a clean slate.
