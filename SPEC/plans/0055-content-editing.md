# Plan 0055 - Content editing: Inspect and /manage

Status: approved (2026-11-16)
Date: 2026-11-16
Source: `FEATURE.md` (the inspect, `/manage` and static-asset paragraphs) and the grill of 2026-11-16.
ADRs: 0006 (key/value store + typed registry), 0007 (editor account); 0001 (preview is compile-time)
and 0003 (prototype is the source) apply.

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
