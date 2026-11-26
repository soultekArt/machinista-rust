# Browser checks

Playwright drives headless Chromium against the running app and its prototypes. Two scripts:

- `e2e/shots.mjs` - screenshots of every page at 375, 768 and 1280 px, plus measured-token checks
  (background, fonts, heading sizes, overflow) compared with the prototype when preview is up.
- `e2e/prototype.mjs` - the review bar in the live preview: the **Prototype** button swaps the view for
  the raw `SPEC/html` file inside the shell's frame, leaving the wrapper (bar, sidebar, frame box)
  untouched, and the screen presets resize only the frame. The toggle is checked by computed style and painted
  state (open, close, reopen, close again), never by an attribute alone. Asserts the prototype and the app expose the same components in the same order. Assets
  resolve identically because the app serves `/static` from `SPEC/assets` in production and in preview.
- `e2e/content-editing.mjs` - the content feature (tickets 0060-0063): creates a temporary editor,
  signs in at `/manage`, saves a title the home page then shows, resets it, and proves an
  unauthenticated write is refused; it removes its rows and the editor.
- `e2e/card-video.mjs` - the card's transition (tickets 0034/0048/0049/0051/0053/0054): keyboard and
  click open, one turn only, the frame takes the header's content width with no title and one edge
  (the expander), the content inset 6px and never scaled, the embed mounted and requested only after
  the expansion lands, closing never turns the card back, the title stays put, focus moves in and
  back, and no YouTube request happens before the click. It needs the running stack and the review
  build.

Both start the server themselves when nothing answers (prod feature set; preview tooling when
`--features preview` builds), so they run standalone. Screenshots land in `e2e/screenshots/` (gitignored).

## First run

Setup and the check commands are in the root `README.md` (quick start, tests). With the app on
:3001, `npm run check` runs the first two scripts; `npm run shots`, `npm run prototype`,
`npm run subscribe-states`, `npm run card-video` and `npm run content-editing` run one each.

`init-app` runs `./scripts/check-toolchain.sh` at project start and only proceeds when it exits 0.

## Environment

| Variable | Default | Meaning |
| --- | --- | --- |
| `APP_URL` | `http://127.0.0.1:3001` | the app under test |
| `PROTO_URL` | `APP_URL` + `/__preview/prototype/index` | where the home prototype is served |
| `SKIP_SPAWN` | unset | fail instead of starting a server |
| `SPEC_HTML_DIR` | `SPEC/html` | folder served at `/__preview/prototype/<view>` |
| `ALLOW_SKIP_PROTOTYPE` | unset | `1` drops the prototype leg (prod-only smoke run); prints a note and lowers the expected count |

`npm run check` fails on: a page with no styles, horizontal scroll at any width, a measured element
missing, a prototype that cannot be reached, or a component-order mismatch.

Both scripts always build and spawn the **preview** binary. There is no fallback to a prod build,
so the prototype leg cannot silently disappear.

## Which elements are measured

`e2e/checks.json` holds the ids (from `SPEC/DESIGN.md` section 3) and which keys must match:

```json
{ "home": { "path": "/", "prototype": "index",
            "selectors": { "h1": "#hero-name", "header": "#app-header" },
            "compare": ["background", "font", "h1", "header", "overflowX"] } }
```

Keys named `h1`-`h6` are measured as font sizes, any other key as a box. The file is validated
before a browser starts: an invalid file or a missing element fails the run instead of comparing
`null` with `null`.
