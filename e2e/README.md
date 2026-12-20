# Browser checks

Playwright drives headless Chromium against the running app and its prototypes. Two scripts:

- `e2e/shots.mjs` - screenshots of every page at 375, 768 and 1280 px, plus measured-token checks
  (background, fonts, heading sizes, overflow) compared with the prototype when preview is up.
- `e2e/navigation.mjs` - the shared top menu on all four preview pages, link round-trips,
  active state and the live fixture Library through the proxy (`npm run navigation`).
- `e2e/prototype.mjs` - the review bar in the live preview: the **Prototype** button swaps the view for
  the raw `SPEC/html` file inside the shell's frame, leaving the wrapper (bar, sidebar, frame box)
  untouched, and the screen presets resize only the frame. The toggle is checked by computed style and painted
  state (open, close, reopen, close again), never by an attribute alone. Asserts the prototype and the app expose the same components in the same order. Assets
  resolve identically because the app serves `/static` from `SPEC/assets` in production and in preview.
Both start the server themselves when nothing answers (the preview build), so they run standalone.
Screenshots land in `e2e/screenshots/` (gitignored).

## First run

Setup and the check commands are in the root `README.md` (quick start, tests). With the app on
:3001, `npm run check` runs both scripts; `npm run shots` and `npm run prototype` run one each.

`init-app` runs `./scripts/check-toolchain.sh` at project start and only proceeds when it exits 0.

## Environment

| Variable | Default | Meaning |
| --- | --- | --- |
| `APP_URL` | `http://127.0.0.1:3001` | the app under test |
| `PROTO_URL` | `APP_URL` + `/__preview/prototype/home` | where the home prototype is served |
| `LIBRARY_URL` | `http://127.0.0.1:8081` | native library server the navigation check reuses or starts |
| `LIBRARY_ROOT` | `fixtures/library` | fixture root for a self-started native library server |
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
