# DESIGN.md

Rules for look and feel, and the contract between prototype and implementation.
Section 2 is the project default; a new project reconciles its own brief here during `init-app`.
Later changes go through a review loop, never silently.

## 1. Project identity

- Product name: **Soultek** (`shared::PRODUCT_NAME`; `shared::AUTHOR_NAME` is the artist)
- Page title: **ImMoRtALMemORIES**, exactly as the artist writes it, and the only `h1`
- One-line purpose: the official home of Soultek — the music, the tarot world around *Le voyage de
  Soulcito*, and the ways to listen and book.
- Audience: listeners and bookers, on phones and desktops; they arrive from social links.
- Surfaces: the home page and `/manage` (the editor's login and content form). `/manage` has no
  link on the public page; the next run adds more pages, not more surfaces.

## 2. Visual tokens and theme

Category: **Tarot editorial** — black stage, warm sepia imagery, one ornamental display face. The
site's own colours and fonts are the source; the landing-page design (`designs/Soultek-Landing-Page.svg`)
supplies the accent colours and the composition.

### Colour

| Token | Hex | Tailwind class | Use |
| --- | --- | --- | --- |
| Canvas | `#0A0A0A` | `brut-canvas` | page background |
| Surface | `#141414` | `brut-surface` | raised blocks, modal |
| Border | `#2A2A2A` | `brut-border` | rules and dividers |
| Text | `#F5F5F5` | `brut-text` | body copy and headings |
| Text muted | `#9CA3AF` | `brut-muted` | metadata, captions, footer |
| Accent (tan) | `#CB997E` | `brut-primary` | card frame, hover, focus ring, links |
| Accent (deep red) | `#780000` | `brut-danger` | rare emphasis: the card's roman numeral plate, form errors |
| Success | `#16A34A` | `brut-success` | subscribe success |

Rules: the page is black at rest; the sepia artwork is the only large colour. Tan is an interaction
signal and the card's frame; deep red appears at most once per screen. No off-palette colours.

### Typography

- Display: **Cinzel Decorative** (700) — the hero title, the card's label, section headings. It is
  the face soultek.art uses for its headings.
- Body: **Libre Baskerville** (400) — paragraphs, links, footer; the face the site uses for copy.
- Labels/metadata: **JetBrains Mono** uppercase, `tracking-widest`, for overlines and the roman
  numeral.
- Scale: hero `text-[clamp(1.5rem,7.2vw,4rem)]` (Cinzel Decorative) so the long word fits 320px
  without shrinking below legibility; body `text-base` (Libre Baskerville); metadata `text-xs`/`text-sm`.
- Both display and body come from Google Fonts; no other family is introduced.

### Spacing and grid

- Spacing scale 4/8/12/16/24/32 (Tailwind `1/2/3/4/6/8`). No ad-hoc offsets.
- One section per screen: the hero fills the first viewport at 1440×900; the card sits centred
  under the title. Sections `py-16 md:py-24`.
- Content column: `main#main-content`, `max-w-6xl mx-auto px-4 md:px-8`.
- The card is a fixed-ratio block (2:3.55, the artwork's 827×1470); it never crops the figure.

### Shape and elevation

- Square edges on chrome (buttons, inputs, the modal frame). The card keeps its own painted,
  irregular border — the image's, not a CSS radius.
- No soft shadows on content; the modal may dim the page behind it (overlay only).

### Motion and interaction signal

- 150–250ms `ease-out`. Tan is the interaction signal: link hover, focus-visible ring
  (`outline-4 outline-offset-2 outline-brut-primary`), card hover (slight lift and a tan glow).
- The card opens a video in a modal; the modal traps focus, closes on Escape and on the backdrop,
  and the video stops when it closes.
- Explicit hover, focus-visible, active and disabled states.

### Voice

- Spoken, not advertised. Short lines. "Soultek" as the title, "Le voyage de Soulcito" as the
  subtitle, then the work. No marketing filler, no exclamation marks.

### Anti-patterns

- No gradients as decoration, no glassmorphism, no rounded cards, no drop shadows on text.
- No stock-looking "band template" grid of three features; the page is title, card, listening links.
- Never autoplay audio or video before the visitor asks (the card click is the ask).

## 3. Components

Each component has: a prototype anchor id, a `data-proto` value, a Rust location.
Keep this table up to date; it is how an Inspect comment finds the code.

| Prototype id | `data-proto` | Rust location |
| --- | --- | --- |
| `app-header` | `layout.header` | `crates/web/src/layout.rs` |
| `site-nav` | `layout.nav` | `crates/web/src/layout.rs` |
| `main-content` | `layout.main` | `crates/web/src/layout.rs` |
| `site-footer` | `layout.footer` | `crates/web/src/layout.rs` |
| `home-hero` | `home.hero` | `crates/web/src/pages/home.rs` |
| `hero-title` | (inside `home.hero`) | `crates/web/src/pages/home.rs` |
| `tarot-card` | `home.card` | `crates/web/src/pages/home.rs` |
| `card-video` | `home.card-video` | `crates/web/src/pages/home.rs` |
| `listen-links` | `home.listen` | `crates/web/src/layout.rs` |
| `subscribe-form` | `footer.subscribe` | `crates/web/src/subscribe.rs` |
| `subscribe-success` | `footer.subscribe-success` | `crates/web/src/subscribe.rs` |
| `subscribe-error` | `footer.subscribe-error` | `crates/web/src/subscribe.rs` |
| `subscribe-unavailable` | `footer.subscribe-unavailable` | `crates/web/src/subscribe.rs` |
| `manage-page` | `manage.page` | `crates/web/src/pages/manage.rs` |
| `manage-title` | (inside `manage.page`) | `crates/web/src/pages/manage.rs` |
| `manage-intro` | (inside `manage.page`, editor state only) | `crates/web/src/pages/manage.rs` |
| `manage-login` | `manage.login` | `crates/web/src/pages/manage.rs` |
| `manage-email`, `manage-password`, `manage-signin`, `manage-error` | (inside `manage.login`) | `crates/web/src/pages/manage.rs` |
| `manage-editor` | `manage.editor` | `crates/web/src/pages/manage.rs` |
| `manage-form`, `manage-save`, `manage-signout`, `manage-status` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-field-hero-title`, `manage-field-card-image`, `manage-field-card-alt`, `manage-field-card-label`, `manage-field-card-video-id`, `manage-field-listen-spotify`, `manage-field-listen-youtube-music`, `manage-field-listen-apple-music`, `manage-field-listen-instagram`, `manage-field-contact-email`, `manage-field-newsletter-body` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-reset-hero-title`, `manage-reset-card-image`, `manage-reset-card-alt`, `manage-reset-card-label`, `manage-reset-card-video-id`, `manage-reset-listen-spotify`, `manage-reset-listen-youtube-music`, `manage-reset-listen-apple-music`, `manage-reset-listen-instagram`, `manage-reset-contact-email`, `manage-reset-newsletter-body` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |

Component rules:
- Buttons: square, 2px border; primary action is tan fill with canvas text; secondary is outlined.
- The hero is one line of copy: `ImMoRtAL MemORIES` (Cinzel Decorative), with a 0.3em word gap
  between the two words (ticket 0050). It wraps between the words on narrow screens, never inside
  one. There is no subtitle; the card carries the rest. The clamp is `clamp(1.5rem, 7.2vw, 4rem)`
  so the gap keeps the title on one line at tablet widths; desktop stays at 4rem.
- The title sits one spacing step under the header rule (24px desktop, 16-24px mobile) and the card
  fills the rest of the first screen, leaving 24-35px above the fold. This supersedes the earlier
  "title centred in the gap" rule (ticket 0047): the title is close to the header and the artwork
  takes the space.
- The card is a `button`: its accessible name is "Play the video for The Dancer", it shows the
  artwork with no play badge, and it is height-bounded from the viewport (`calc(100vh - 15rem)`),
  so its width follows the 827:1470 ratio and never overflows. Hover scales it to 1.02 over 300ms
  (`transform` only, `will-change: transform`) and fades in a static, blurred `brut-gold-light` glow
  behind it (opacity 0 → 0.25), so no shadow or filter is repainted (ticket 0052).
  `prefers-reduced-motion` keeps the glow and drops the scale.
- Activating the card runs one transition in four states (`data-state` on the hero; `data-dir` says
  which way it runs): **rest** -> **flipped** (one Y-axis turn to the black back; the turn is held,
  never reversed) -> **faded** (the front image is gone, the back stays black) -> **open**. In
  `open` the card is hidden and `#card-expander` — the black back with its gold border and gradient
  edge — grows from the card's rectangle to the 16:9 frame (`#card-video`) at the header's content
  width (the same edges as the wordmark and "Get in touch"), and stays as the frame's field and its
  one visible edge. The frame draws no border or field of its own; the embed is created when the
  expansion lands, never inside the motion (ticket 0054).
- The expansion is one centred width/height animation from the card's box to the frame's box; the
  frame's content — the 16:9 video and its Close control, no title — fades in above the back,
  inset 6px (4px gradient + 2px inner border), at final size (never scaled), and stays at opacity 0
  until the expansion lands. The embed is created at that point. Nothing rotates after the turn.
- The title never moves during the transition.
- Closing (the Close control or Escape) walks back without a flip: the frame's content disappears,
  the back collapses into the card's rectangle (200ms) and the card appears face up in one step;
  there is no `flipped` stop and no turn back. The video unmounts (playback stops), and focus
  returns to the card.
- `prefers-reduced-motion`: the states are reached instantly, with no 3D turn and no expansion; the
  back is already at the frame's box and the content is visible at once.
- Listening links are a labelled list (`Spotify`, `YouTube Music`, `Apple Music`, `Instagram`), each
  an external link with `rel="noreferrer"`, stacked directly under the "Listen" heading and
  left-aligned with it. Each item stacks its brand mark above its label, and the mark renders white
  on the black canvas (`brightness-0 invert` over the source PNG) — one asset per brand, no
  recolouring of the files.
- The subscribe section keeps the template's three states and ids; it is the one backend affordance
  on the page. The app renders one state at a time; the prototype shows all three under
  `#subscribe-states-heading`, carrying the state ids but no `data-proto`, so the marker order stays
  identical between app and prototype.
- `/manage` is a working surface in the same system (black canvas, gold rules, mono labels): one
  view, two states. Logged out it shows only the email + password form (`#manage-login`); logged in
  it shows the Home content form (`#manage-editor`) with a reset per field and Sign out. The public
  page never links to it.
- Content fields (`ADR 0006`) render the typed registry in `shared`: text, multiline, url, email and
  image, each with its static fallback. A saved value replaces the fallback; reset removes it. The
  page's ids and `data-proto` markers stay the same whichever value renders.

## 4. Prototype rules

- One file per view: `SPEC/html/index.html` (home). Other routes are tickets.
- Standalone: Google Fonts and the stylesheet at `/static/tailwind.css`, the Tailwind v4 build of
  `crates/web/tailwind.css` (`npm run css`). No htmx, no browser CDN.
- Shared files are served at `/static/*`; the folder on disk is `SPEC/assets/` and Soultek imagery
  lives in `SPEC/assets/soultek/`. Dioxus owns `/assets` (its wasm bundle).
- Imagery comes from the design and the artist's site, extracted into `SPEC/assets/soultek/` and
  downscaled; nothing is hotlinked. `designs/Soultek-Landing-Page.svg` is reference only (24 MB).
- Every commentable element has a stable `id` from section 3. kebab-case, never reused, renamed
  only with this table.
- Same classes in prototype and Dioxus - copy the class string. The `brut-*` tokens live once, in
  `crates/web/tailwind.css` under `@theme`.

## 5. Accessibility and responsiveness

- Landmarks (`header`, `nav`, `main`, `footer`), one `h1` (the title), keyboard-reachable card and
  links. The card is reachable by keyboard and opens with Enter or Space.
- The modal moves focus into itself, returns focus to the card on close, and has the accessible
  name "Video" (it carries no visible title, ticket 0051).
- Contrast: `#F5F5F5` on `#0A0A0A` passes AA; tan `#CB997E` on black passes for text and borders;
  deep red is used as a fill under light text only.
- Mobile first: verify at 375, 768 and 1280. The title wraps rather than shrinks; the card keeps its
  ratio and never causes horizontal scroll.

## 6. Interaction rules

- Navigation is Dioxus routing; no htmx, no fragment-versus-full-page branch.
- The card opens the video modal. The embed is loaded only on open (`youtube-nocookie.com`) and
  after the expansion lands, so the page ships no third-party script until the visitor asks for it.
- The subscribe form calls a Dioxus server function and keeps its entered address on error.
- `/manage` signs in through PocketBase's editor account (ADR 0007): the session cookie is
  HttpOnly and scoped to `/manage`, and every write is refused without it.
- Saving a content field is live on the next request and invalidates the read cache; reset returns
  the field to its static fallback. Uploads are png/jpeg/webp up to 5 MB, served by the app at
  `/content/media/...`, never hotlinked.
- If PocketBase is unavailable the public page renders every static fallback and `/manage` reports
  the outage without losing the entered values.
- Loading and error states are part of the prototype.

## 7. Initialisation decisions

| Question | Decision |
| --- | --- |
| Palette | Black canvas and white text from soultek.art; tan `#CB997E` and deep red `#780000` from the landing design as accents. |
| Typography | Cinzel Decorative (display) and Libre Baskerville (body), both used by soultek.art; JetBrains Mono for labels. |
| Imagery | Extracted from `designs/Soultek-Landing-Page.svg` and the artist's site into `SPEC/assets/soultek/`, downscaled, never hotlinked. |
| Scope | Home page only, with the newsletter form in the footer. `/manage` and content editing are the next run. |
| Video | The tarot card flips and opens `https://www.youtube.com/watch?v=L0pX3p9YzhU` in a 16:9 frame, loaded on click; close returns the card. |
| Subscribe | Kept from the template: the footer form writes to PocketBase. |
| PWA | Manifest, icons and service worker stay; theme colour follows the canvas. |
| Reference | `designs/Soultek-Landing-Page.svg` (reference only) and `https://soultek.art` (content, fonts, colours). |

## 8. Accepted deviations from design-taste-frontend

The skill's checker (`scripts/consistency.mjs`) runs on every visual change. Its structural rules
describe its own page template, which this project does not use; the rules below are knowingly not
met, each for a reason recorded here rather than silently.

| Check | Why it is not met |
| --- | --- |
| `container-edges`, `row-lines`, `one-heading`, `one-section`, `section-height`, `section-air` | These require its `.wrap` container, `header.nav`/`footer.closing` landmarks and whole-screen sections of 3-6 screens. Soultek is a one-screen artist page with a footer band; the border lines and the short footer are the design. |
| `cta` | The card is the hero's button. Its visible "Play" badge was removed on review (`22oat0lbg0d6oti`); the affordance is the hover magnify and the pointer cursor, and the accessible name says what it does. |
| `copy-headline`, `copy-fact` | The `h1` is the work's title, not a product claim, and the page has no price, date or place to state. The facts it does have (release platforms) are the Listen links. |
| `moment-none` | The card flip is the page's moment; the checker does not model a click-triggered 3D transition as a moment. |
| `no-visual` | The hero is type plus the card on black by design; enlarging the artwork to satisfy a 25% area threshold would break "title and card match the viewport". |
| `off-grid`, `empty-area`, `tap-size` (residual) | Minor rhythm in the footer form and the small print. `tap-size` was fixed for nav and listen links; the consent checkbox keeps its 16px box with a 44px label row. |
| `flush` (WARN) | The card ends 30px above the footer rule: the hero is exactly one screen tall and the footer band starts at the fold, which is the design. |
| `placeholder` | The subscribe section shows its three result states as sample data (`name@example.com`); no address or number is published. The copy is illustrative until the content run. |
| `text-contrast` | The error line uses `brut-danger` `#dc2626` on the canvas (4.1:1). The palette's deep red `#780000` is a fill, not text; the token and its text use are settled with the footer/content run, not silently here. |
| `container-edges`, `hero-screen`, `one-heading`, `one-section`, `section-height`, `text-only`, `copy-headline` on `/manage` | `/manage` is an admin form, not a marketing page: a short intro (the `Manage` h1), one form and a thin copyright footer. It has no hero, picture, moment or several screens; its inner content shares the header's edges, and "Manage" is the page's name, not a claim. |
| `empty-area` (FAIL/WARN) on `/manage` | The logged-out page is only the centred sign-in card; the air around it is the design (comment `78ppt30mttrsj7y`), not a missing section. |
| `forms` on `/manage` | The prototype's forms are static by contract: the login form names the real route, but the prototype prevents the submit so a reviewer cannot leave the page; the app posts to `/manage/sign-in`. |
| `form-fields` (WARN) on `/manage` | The login identifier is an email address but the field is the account name, so it carries `autocomplete="username"` (the password-manager pair) rather than `email`. |
| `tap-size` (WARN) on `/manage` | The four prototype-only state buttons are a review aid, not app UI; every app control is 44px. |

Everything else the checker reports as PASS stays required: focus rings, alt text, one `h1`,
landmark order, reduced motion, no autoplay, equal left/right edges of the content column.
