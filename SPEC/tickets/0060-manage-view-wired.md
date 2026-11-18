# 0060 - /manage wired to the session and the content API

Status: review
Phase: implement
Blocked by: 0056, 0058, 0059
Blocks: 0063
Plan: `SPEC/plans/0055-content-editing.md`

## Scope

- Add the `/manage` route (Dioxus) rendering the 0056 prototype's classes and ids. Server-side it
  reads the session: none → the login state; valid → the editor state with the page's current
  content, each field marked as saved or default. The view uses a manage layout: header, main, and
  the prototype's thin copyright footer (not the public listen/newsletter footer).
- Login posts to `/manage/sign-in` as a plain form (it works before hydration); `?error=` renders
  `#manage-error`.
- Hydrated editor: Save sends only the changed fields, keeps the inputs on failure and reports in
  `#manage-status`; Reset per field; image upload with the current preview and a disabled state
  while the request runs; Sign out posts to `/manage/sign-out`.
- Keyboard order, focus handling after save and error, 44px targets, the password is never echoed,
  and the PocketBase token never reaches the page.
- Tests: SSR of both states (the 11 field ids, values and defaults), unauthorized actions, status
  text. The browser proof is 0063.

## Acceptance tests

- `/manage` without a session shows only the login; a wrong password shows `#manage-error`; the
  right one shows the editor with all 11 fields.
- Save updates the status and keeps the values on a rejected input; Reset returns a field to its
  fallback; Sign out returns to the login.
- `npm run check` stays green; the markup matches the prototype's classes and ids.

## Progress

The route, the manage layout and both states are in place. Sign-in and sign-out keep the review
frame query through a hidden `next` field, so the frame no longer nests the shell. After hydration
the page fetches `GET /manage/state` (an Axum route reading the session cookie) and shows the editor;
Save posts only the changed fields to `/manage/content`, Reset to `/manage/content/reset`, and both
show a status then reload so the Default/Saved tags match. Verified in the shell: sign in, all 11
field groups, Save -> "Saved", Reset -> "Reset", no console errors; only the changed key is written
and the table is empty after reset.

Remaining for this ticket: the image file input has no upload handler (the `/manage/media` route
works; it needs a FormData/fetch wiring), and the form is still uncontrolled outside the reload.

## Outcome

The view is wired: `/manage` renders from the Dioxus route with the manage layout and the
prototype's ids; unauthenticated shows only `#manage-login`, authenticated (client check on
`GET /manage/state`) shows `#manage-editor` with the 11 fields and Default/Saved tags. Save sends
only changed fields to `/manage/content`, Reset to `/manage/content/reset`, the image input uploads
through `/manage/media` (FormData), and each action shows a status then reloads so the tags and
values match. Sign-in/out preserve the review frame query via a hidden `next` field.

Verified in the shell (Playwright): sign in, all 11 field groups, text save, reset, a PNG upload
(status "Artwork uploaded", preview `/content/media/home/card.image?v=<asset>`, media 200
`image/png`), no console errors. The media URL is versioned by the asset filename (PocketBase does
not return `updated` in this collection's list), so a replacement is never served from cache.
