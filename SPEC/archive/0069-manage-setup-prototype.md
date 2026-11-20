# 0069 - /manage first-run setup state and the login without its subtitle

Status: done
Phase: prototype
Blocked by: none
Blocks: 0070
Plan: `SPEC/plans/0055-content-editing.md`
Comments: `b189yyy9s3ew24u` (manage-login), `2nmvmyo42k6i8e7` (manage-page)

## Scope

Two review comments on `/manage`, one visual round:

- **`b189yyy9s3ew24u`:** the sign-in card keeps its heading, its Email/Password fields and its
  submit; the subtitle "The editor account, not the public site." is removed. `#manage-login`,
  `#manage-email`, `#manage-password`, `#manage-signin`, `#manage-error` keep their ids.
- **`2nmvmyo42k6i8e7`:** a new **Setup** state for the case where no editor account exists yet. It
  is a card with the same shape and centring as the login (`mx-auto max-w-md`), the one `h1` being
  "Create the editor account" carrying `#manage-title` (the id moves per state, as it already does
  between login and editor). Fields: Email, Password, Confirm password, one primary submit
  ("Create account"). No copy beyond the labels and at most one short line naming the one-account
  rule; no marketing copy. New ids: `#manage-setup`, `#manage-setup-email`,
  `#manage-setup-password`, `#manage-setup-confirm`, `#manage-setup-submit`, `#manage-setup-error`;
  the card carries `data-proto="manage.setup"` when shown.
- The prototype-only state switch gains **Setup** (`data-manage-preview="setup"`); its script shows
  the setup card only in that state, keeps login/editor/error/saved working, and keeps exactly one
  visible `h1` with `#manage-title` per state. The section stays `flex-1 justify-center` for login
  and setup, and the editor keeps the intro.
- The prototypes stay static: the setup form prevents submit, like the login form. No backend.
- DESIGN.md section 3 records `manage-setup` and its fields; section 7's `/manage` paragraph says
  three states (setup, login, editor) and where the setup state comes from.

## Acceptance tests

- The switch shows all five states; setup and login-error coexist without breaking each other.
- At 375/768/1280 the setup state shows only the centred card (no intro, no public footer content
  beyond the thin copyright), vertically centred under the header, with no horizontal scroll.
- Each state has one visible `h1` carrying `#manage-title`; every new id exists exactly once in the
  shown state.
- The login state contains no "The editor account, not the public site." text.
- `npm run prototype` and `npm run shots` stay green; `e2e/screenshots/` reviewed at the three
  widths. The design-taste-frontend checker runs on the change and its findings are recorded.

## Outcome

(pending)

## Outcome

`SPEC/html/manage.html` gains a **Setup** card between the login and the editor. It uses the same
centred card as the login (`mx-auto max-w-md`, `#manage-page` keeps `justify-center`), the one `h1`
"Create the editor account" carrying `#manage-title`, the one-account line "One account for the
site; it is created here once.", Email / Password / Confirm password and a tan **Create account**
submit; `#manage-setup-error` carries the failure. The login card keeps only its heading and form
(the "The editor account, not the public site." subtitle is gone). The state switch has six entries
(Sign in, Sign in · error, Setup, Setup · error, Editor, Editor · saved); the script shows one card,
moves `#manage-title` and the single `data-proto` marker (`manage.login` / `manage.setup` /
`manage.editor`) per state, and prevents every form's submit. DESIGN.md section 3 records
`manage-setup` and its five ids; section 7 says three states; section 8's `/manage` reasons now name
the setup card and the server-rendered form (no `role="status"` line; errors are `role="alert"`).

Evidence: all six states walked in the browser — one visible `#manage-title` per state, one
`data-proto` on the shown card, setup error toggled, no page errors, no horizontal scroll at
375/768/1280. `npm run prototype` 28/28 and `npm run shots` 12/12. The design-taste-frontend
checker ran on the login and on the setup state (`--page place`): every FAIL is one of the `/manage`
deviations recorded in DESIGN.md section 8 (`container-edges`, `hero-screen`, `one-section`,
`section-height`, `text-only`, `copy-headline`, `empty-area`, `forms`); the one new `form-fields`
WARN (no `role="status"` line on the setup form) is recorded there with its reason. Screenshots
`e2e/screenshots/proto-manage-{login,setup,setup-error}-{375,768,1280}.png`.
