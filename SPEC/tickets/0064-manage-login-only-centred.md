# 0064 - /manage login: only the sign-in card, centred

Status: review
Phase: prototype
Blocked by: none
Blocks: 0065
Plan: `SPEC/plans/0055-content-editing.md`
Comments: `78ppt30mttrsj7y` (manage-page)

## Scope

Review comment: "Keep only the login page and center it."

- In `SPEC/html/manage.html`, the **login state** shows only the sign-in card: no "Soultek ·
  Content" overline, no "Manage" intro, no subtitle. The card is centred in the viewport (the
  content column remains the header's width; the card is `max-w-md`, horizontally and vertically
  centred in the space under the header).
- The login card's heading becomes the page's one `h1` (`#manage-title` moves onto "Sign in" in
  this state), so the landmark rule still holds. The editor state keeps its "Manage" heading and
  the intro.
- `#manage-login`, `#manage-email`, `#manage-password`, `#manage-error`, `#manage-signin` keep their
  ids; DESIGN.md section 3 records `manage-title` as a component inside `manage.page`.
- The prototype switch still shows both states; the editor is unchanged except for ids if needed.

## Acceptance tests

- The login state at 375/768/1280 shows the card and nothing else (no intro, no footer content
  beyond the thin copyright); it is centred horizontally and vertically under the header; no
  horizontal scroll.
- One `h1` per state; the login `h1` is `#manage-title`.
- The editor state still shows the intro and the form; every id in DESIGN.md section 3 exists.
- `npm run prototype` and `npm run shots` stay green; screenshots reviewed.

## Outcome

The login state is only the sign-in card, centred both ways under the header
(`#manage-page` is `flex-1 justify-center`, the card `mx-auto max-w-md`); the intro is hidden and
its overline/heading/subtitle do not render. The visible heading is the card's `Sign in`, carrying
`#manage-title`; in the editor state the id moves to the intro's `Manage` heading, so each state has
exactly one visible `h1` with `#manage-title`. The editor is otherwise unchanged (intro + 11 fields).
DESIGN.md section 3 records `manage-title` and `manage-intro`.

Evidence: the checker's `empty-area` now fails on the deliberately centred card and is recorded in
section 8 with the comment id; `npm run prototype` 28/28, `npm run shots` 12/12; no horizontal
scroll at 1280/375. Screenshots `e2e/screenshots/manage-login-{1280,375}.png` and
`manage-editor-1280.png`.
