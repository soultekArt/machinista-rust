# DESIGN.md

Rules for look and feel, and the contract between prototype and implementation.
Section 2 is the project default; a new project reconciles its own brief here during `init-app`.
Later changes go through a review loop, never silently.

## 1. Project identity

- Product name: **Soultek** (`shared::PRODUCT_NAME`; `shared::AUTHOR_NAME` is the artist)
- One-line purpose: the official home of Soultek — the music, the tarot world around *Le voyage de
  Soulcito*, and the ways to listen and book.
- Audience: listeners and bookers, on phones and desktops; they arrive from social links.
- Surfaces now: the home page only. `/manage` (content administration) is the next run, not this one.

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
- Scale: hero `text-5xl md:text-7xl` (Cinzel); subtitle `text-lg md:text-xl` (Libre Baskerville
  italic); body `text-base`; metadata `text-xs`/`text-sm`.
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
| `hero-subtitle` | (inside `home.hero`) | `crates/web/src/pages/home.rs` |
| `tarot-card` | `home.card` | `crates/web/src/pages/home.rs` |
| `card-video` | `home.card-video` | `crates/web/src/pages/home.rs` |
| `listen-links` | `home.listen` | `crates/web/src/pages/home.rs` |
| `subscribe-form` | `footer.subscribe` | `crates/web/src/subscribe.rs` |
| `subscribe-success` | `footer.subscribe-success` | `crates/web/src/subscribe.rs` |
| `subscribe-error` | `footer.subscribe-error` | `crates/web/src/subscribe.rs` |
| `subscribe-unavailable` | `footer.subscribe-unavailable` | `crates/web/src/subscribe.rs` |

Component rules:
- Buttons: square, 2px border; primary action is tan fill with canvas text; secondary is outlined.
- The card is a `button`: its accessible name is "Play the video for The Dancer", it shows the
  artwork, and it opens the modal. Hover lifts it 2px and draws a tan ring.
- The modal (`#card-video`) is a `dialog`-like overlay with the YouTube embed in a 16:9 frame, a
  close button, and no autoplay until the click that opened it.
- Listening links are a labelled list (`Spotify`, `YouTube Music`, `Apple Music`, `Instagram`), each
  an external link with `rel="noreferrer"`.
- The subscribe section keeps the template's three states and ids; it is the one backend affordance
  on the page.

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
- The modal moves focus into itself, returns focus to the card on close, and announces its title.
- Contrast: `#F5F5F5` on `#0A0A0A` passes AA; tan `#CB997E` on black passes for text and borders;
  deep red is used as a fill under light text only.
- Mobile first: verify at 375, 768 and 1280. The title wraps rather than shrinks; the card keeps its
  ratio and never causes horizontal scroll.

## 6. Interaction rules

- Navigation is Dioxus routing; no htmx, no fragment-versus-full-page branch.
- The card opens the video modal. The embed is loaded only on open (`youtube-nocookie.com`), so the
  page ships no third-party script until the visitor asks for it.
- The subscribe form calls a Dioxus server function and keeps its entered address on error.
- Loading and error states are part of the prototype.

## 7. Initialisation decisions

| Question | Decision |
| --- | --- |
| Palette | Black canvas and white text from soultek.art; tan `#CB997E` and deep red `#780000` from the landing design as accents. |
| Typography | Cinzel Decorative (display) and Libre Baskerville (body), both used by soultek.art; JetBrains Mono for labels. |
| Imagery | Extracted from `designs/Soultek-Landing-Page.svg` and the artist's site into `SPEC/assets/soultek/`, downscaled, never hotlinked. |
| Scope | Home page only, with the newsletter form in the footer. `/manage` and content editing are the next run. |
| Video | The tarot card opens `https://www.youtube.com/watch?v=L0pX3p9YzhU` in a modal, loaded on click. |
| Subscribe | Kept from the template: the footer form writes to PocketBase. |
| PWA | Manifest, icons and service worker stay; theme colour follows the canvas. |
| Reference | `designs/Soultek-Landing-Page.svg` (reference only) and `https://soultek.art` (content, fonts, colours). |
