# 0065 - /manage renders one header and no public footer

Status: review
Phase: implement
Blocked by: 0064
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`
Comments: `704ambu1f7h1ixh` (app-header), `sqlwpaog0tht99e` (listen-links), `kh5ex45p3c9zr0w` (site-footer)

## Scope

Three comments, one defect: `/manage` renders the **public** layout nested inside the manage one.
Measured in the frame: `#app-header` twice, and `#site-footer` with `#listen-links`, `#newsletter`
and `#subscribe-form` present. Cause: the route enum stacks `#[layout(Shell)]` and
`#[layout(ManageShell)]`, so both layouts render (two headers; the public footer plus the thin one).

- Make the chrome per route with **one** layout: `Shell` reads the current route and renders the
  public footer for home, and the manage chrome for `/manage` (one header, the thin copyright
  footer, no listen/newsletter). Remove `ManageShell` (or keep it only if the layout can select it
  without nesting).
- Apply 0064's login layout (card only, centred) in the app, matching the prototype's classes/ids.
- The home page is unchanged: one header, the full footer, every id and `data-proto`.

## Acceptance tests

- `/manage?__preview_frame=1` contains exactly one `#app-header`; `#listen-links`, `#newsletter` and
  `#subscribe-form` are absent; the thin copyright footer is present.
- The login state matches 0064 (card only, centred, `#manage-title` the h1); the editor shows the
  intro and the 11 fields.
- `/` is unchanged: one header, the full footer, `npm run check` 12/12 + 28/28, `card-video` ok,
  and a render test pins the manage chrome (one header, no listen/newsletter).

## Outcome

One layout: `#[layout(Shell)]` now covers both routes and `Shell` picks the chrome from the active
route (`use_route::<Route>()`), so `ManageShell` is gone. `PageChrome { manage }` renders one
`#app-header`, the page in `#main-content`, then either the public `Footer` (home) or the new
`ManageFooter` (thin copyright, no listen/newsletter). `/manage` applies 0064: the login state is
only the centred sign-in card (`#manage-page` gains `flex-1 justify-center`, the card `mx-auto
max-w-md`), its "Sign in" is the page's one `h1` with `#manage-title`; the intro (`#manage-intro`)
renders in the editor state only, with the `Manage` h1, then the 11 fields.

Evidence: `cargo test -p web --all-features` 42 passed (new `the_manage_chrome_is_one_header_and_the_thin_footer`,
`the_public_chrome_keeps_the_listen_and_newsletter_footer`, `the_login_state_is_only_the_centred_card`);
prod `cargo test -p web --no-default-features --features server` 36 passed; clippy `-D warnings` and
`cargo fmt --check` clean. Live `/manage?__preview_frame=1`: `#app-header` 1, `#site-footer` 0,
`#listen-links`/`#newsletter`/`#subscribe-form` 0, `#manage-title` 1 (the card's h1). `npm run check`
12/12 + 28/28, `npm run content-editing` ok. Screenshots `e2e/screenshots/app-manage-login-{375,768,1280}.png`
beside `proto-manage-login-*` (prototype: same card, plus its state bar).
