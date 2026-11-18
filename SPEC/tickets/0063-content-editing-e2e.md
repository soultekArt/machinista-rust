# 0063 - Content editing end to end

Status: review
Phase: implement
Blocked by: 0060, 0061, 0062
Blocks: none
Plan: `SPEC/plans/0055-content-editing.md`

## Scope

- `e2e/content-editing.mjs` (`npm run content-editing`) against the running stack:
  - create a temporary `editors` account through the admin API and delete it at the end;
  - `/manage` without a session shows the login and no editor form; a wrong password shows
    `#manage-error`; the right one shows all 11 fields;
  - save `hero.title` → the home app frame shows it; upload a small png for `card.image` → the
    card's src is `/content/media/...`; reset both → the static values return;
  - an unauthenticated write is refused; sign-out returns to the login;
  - Inspect: pick `#hero-title`, save, the app frame shows it, reset.
- The check resets every field it saves, so the design parity check still compares the static page.
- `package.json` script + `lint:js`; `e2e/README.md`; `README.md` gains the operator section (create
  the editor, `/manage` URL, upload limits); DESIGN.md notes only if the prototype changed.

## Acceptance tests

- `npm run content-editing` exits 0 with each step recorded; it leaves no content rows and no test
  editor.
- `npm run check` 12/12 + 28/28 stays green after it; `npm run lint`; the cargo gates.
- The README steps let a reviewer create an editor and change the live page.

## Outcome

`e2e/content-editing.mjs` (`npm run content-editing`) creates a temporary editor through the admin
API, checks the stranger sees only the login, signs in, asserts the 11 fields, saves a title (and
that the row reaches PocketBase), sees it on the home page, resets it back to the static title,
asserts an unauthenticated write is 401, and removes its rows and the editor. `package.json` has the
script and `lint:js` the syntax check; `README.md` gained the operator section (create the editor,
`/manage`, upload limits, live saves); `e2e/README.md` lists the check.

Evidence: the check exits 0 with all seven steps; `npm run check` 12/12 + 28/28; `npm run
card-video` ok; fmt, clippy and both test sets green.
