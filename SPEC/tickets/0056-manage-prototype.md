# 0056 - /manage prototype: login and editor states

Status: review
Phase: prototype
Blocked by: none
Blocks: 0060
Plan: `SPEC/plans/0055-content-editing.md`

## Scope

One new view, `SPEC/html/manage.html`, for the route `/manage`, in the same system as the home page
(black canvas, gold rules, mono labels). It is one view with two states on `#manage-page`
(`data-state="login"` / `"editor"`); a small prototype-only switch in the page lets a reviewer see
both. The switch is not an app element and carries no id from DESIGN.md section 3.

- **Login state** (`#manage-login`, `data-proto="manage.login"`): heading, email (`#manage-email`),
  password (`#manage-password`), submit (`#manage-signin`), and `#manage-error` (`role="alert"`,
  shown in the error preview). Nothing else: a stranger never sees the form.
- **Editor state** (`#manage-editor`, `data-proto="manage.editor"`): heading "Home page"; the form
  `#manage-form` lists the 11 fields in registry order, each `#manage-field-<name>` bound to its
  label, with one `#manage-reset-<name>` beside it:
  hero title (text), card image (file input + current preview), card alt (textarea), card label,
  card video id, the four listen URLs, contact email, newsletter body (textarea).
  `#manage-status` (`role="status"`), `#manage-save` (primary) and `#manage-signout`.
- `#manage-page` carries `data-proto="manage.page"`. The field and reset ids are the contract in
  DESIGN.md section 3; fix the table there in the same commit if the prototype needs a different id.
- No public link: the footer and nav stay as they are.
- 375/768/1280: one column at 375, two columns of fields from 768; no horizontal scroll; 44px
  targets; visible focus rings; the image preview shows the real card artwork.

## Acceptance tests

- Every id in DESIGN.md section 3 exists exactly once; the `data-proto` sequence is `manage.page`
  then `manage.login` or `manage.editor`.
- Both states render at 375/768/1280 without horizontal scroll; every input has a label; the error
  and saved-status states are reviewable from the switch.
- The editor lists all 11 fields in the registry order, each with a reset control, and Save is the
  one primary action.
- `npm run prototype` stays green; the screenshots at the three widths are reviewed.

## Outcome

`SPEC/html/manage.html` holds the view: the site header, the `Manage` intro, the login state
(`#manage-login`: email, password, `#manage-error`, Sign in) and the editor state (`#manage-editor`:
the Home page heading, Sign out, the 11 field groups with their reset controls, status and Save),
over a thin copyright footer. A prototype-only bar at the top switches Sign in / Sign in · error /
Editor / Editor · saved; it carries no id or `data-proto`, and the state markers (`manage.login` /
`manage.editor`) are set only on the visible state, so the marker sequence is `manage.page` plus one
state, as the app will render it. The form's classes follow DESIGN.md section 3; the primary action
is tan, the fields use the surface token and the error is a red-bordered box with light text.

The shell maps `/manage` to this file (`preview/shell.rs`, review tooling only: the app route lands
in 0060). The checker's structural FAILs (`container-edges`, `hero-screen`, `one-heading`,
`one-section`, `section-height`, `text-only`, `copy-headline`, `forms`) and the
`form-fields`/`empty-area`/`tap-size` WARNs are recorded in `SPEC/DESIGN.md` section 8 for
`/manage`; it fixed the real ones it found (content edges now match the header, focus rings appear
without a fade).

Evidence: `npm run prototype` 28/28, `npm run shots` 12/12, `npm run css:check` and `npm run lint`
exit 0, no horizontal scroll at 375/768/1280 in any state. Screenshots
`e2e/screenshots/manage-{login,login-error,editor,editor-saved}-{1280,768,375}.png`.
