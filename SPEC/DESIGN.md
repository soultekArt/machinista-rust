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
  link on the public page; more pages are registered in the content registry and get their own
  prototype, not a second public surface.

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
| Accent (tan) | `#DD614C` | `brut-primary` | card frame, hover, focus ring, links |
| Accent (deep red) | `#DC2626` | `brut-danger` | rare emphasis: form errors, the dirty Save state |
| Success | `#16A34A` | `brut-success` | subscribe success |

Rules: the page is black at rest except the hero's desert ground (ticket 0110, below); the sepia
artwork and that ground are the only large colour. Tan is an interaction
signal and the card's frame; deep red appears at most once per screen. No off-palette colours. The
table matches `crates/web/tailwind.css` (the tan and the red were retuned during the Soultek run;
0088 records the corrected values).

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

- Square edges on chrome (buttons, inputs, the modal frame). The card's artwork keeps its painted,
  irregular border and the card alone carries a 12px playing-card radius on its frame, glow, face
  and back (`rounded-card`, ticket 0115); the video frame it opens into stays square.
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
- Exception (ticket 0110, comment `2j6or3fuxbolea6`): the hero's ground is the *Desert Sand*
  shader, requested by the developer. It is one deliberate animated ground - not licence for
  gradients or shadows elsewhere - and the title carries a dark outline so it stays legible over
  moving colour. There is no band or scrim behind the title (0116, comment `k8pwra654yroeor`).
- No stock-looking "band template" grid of three features; the page is title, card, listening links.
- Never autoplay audio or video before the visitor asks (the card click is the ask).

## 3. Components

Each component has: a prototype anchor id, a `data-proto` value, a Rust location.
Keep this table up to date; it is how an Inspect comment finds the code.

The editable fields and the application identity live in the application-owned `site` module
(ADR 0009); Inspect and `/manage` read that registry, so a new page is registered there rather than
by editing the review or editor machinery.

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
| `manage-breadcrumb` | (inside `manage.page`, body, editor state only) | `crates/web/src/pages/manage.rs` |
| `manage-pages` | `manage.pages` | `crates/web/src/pages/manage.rs` |
| `manage-page-home` | (inside `manage.pages`) | `crates/web/src/pages/manage.rs` |
| `manage-pages-toggle` | (inside `manage.pages`) | `crates/web/src/pages/manage.rs` |
| `manage-title` | (inside `manage.page`; the card's heading, or the breadcrumb's page while editing) | `crates/web/src/pages/manage.rs` |
| `manage-login` | `manage.login` | `crates/web/src/pages/manage.rs` |
| `manage-email`, `manage-password`, `manage-signin`, `manage-error` | (inside `manage.login`) | `crates/web/src/pages/manage.rs` |
| `manage-setup` | `manage.setup` | `crates/web/src/pages/manage.rs` |
| `manage-setup-email`, `manage-setup-password`, `manage-setup-confirm`, `manage-setup-submit`, `manage-setup-error` | (inside `manage.setup`) | `crates/web/src/pages/manage.rs` |
| `manage-editor` | `manage.editor` | `crates/web/src/pages/manage.rs` |
| `manage-section-hero`, `manage-section-card`, `manage-section-listen`, `manage-section-site` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-actions` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-toast` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-error-line` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-form`, `manage-save` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-status` | (inside `manage.editor`; visually hidden live region) | `crates/web/src/pages/manage.rs` |
| `manage-signout` | (inside `layout.nav`, editor state only) | `crates/web/src/pages/manage.rs` |
| `manage-field-hero-title`, `manage-field-card-image`, `manage-field-card-alt`, `manage-field-card-label`, `manage-field-card-video-id`, `manage-field-listen-spotify`, `manage-field-listen-youtube-music`, `manage-field-listen-apple-music`, `manage-field-listen-instagram`, `manage-field-contact-email`, `manage-field-newsletter-body` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |
| `manage-reset-hero-title`, `manage-reset-card-image`, `manage-reset-card-alt`, `manage-reset-card-label`, `manage-reset-card-video-id`, `manage-reset-listen-spotify`, `manage-reset-listen-youtube-music`, `manage-reset-listen-apple-music`, `manage-reset-listen-instagram`, `manage-reset-contact-email`, `manage-reset-newsletter-body` | (inside `manage.editor`) | `crates/web/src/pages/manage.rs` |

Component rules:
- Buttons: square, 2px border; primary action is tan fill with canvas text; secondary is outlined.
- The hero is one line of copy: `ImMoRtAL MemORIES` (Cinzel Decorative), with a 0.3em word gap
  between the two words (ticket 0050). It wraps between the words on narrow screens, never inside
  one. There is no subtitle; the card carries the rest. The clamp is `clamp(1.5rem, 7.2vw, 4rem)`
  so the gap keeps the title on one line at tablet widths; desktop stays at 4rem.
- The hero's ground (ticket 0110) is full-bleed: `.hero-ground` sits behind the section from the
  header rule to the fold, breaking out to `100vw` while the content keeps `main`'s column. It is a
  self-hosted WebGL2 canvas (`SPEC/assets/shaders.js`, GLSL in `SPEC/assets/shaders/`) drawing the
  shader named by `data-shader`; `#hero-title` carries `.text-outline` only (no scrim, ticket 0116):
  a canvas-coloured text stroke painted behind the fill (3px phones, 6px from 768, with
  `paint-order: stroke fill`) plus one soft shadow, so the outline is anti-aliased and the counters
  stay open (ticket 0117). The canvas is blurred 2px and scaled 1.03 so its edge never shows, sits
  under a 15% canvas dim (0118) so the card's tan hover glow reads, and the camera runs at 0.3x real
  time. Reduced motion draws one still frame; no WebGL leaves `brut-canvas`. Ticket 0113 makes the
  ground a content field (`hero.background`, default `shader:sand`).
- A background is content (0113): the `Background` field kind stores `none`, `color:<token>`,
  `shader:<key>` or `image`; an `image` uses the row's upload, served at `/content/media/...`.
  `/manage` and Inspect both offer the registry's options (the palette grounds and `SHADERS`), and
  an uploaded image becomes `image` in one save. An `image` with no upload falls back to the
  field's default. A software WebGL renderer (SwiftShader/llvmpipe) draws the still frame rather
  than a loop, and the full-screen CSS blur is dropped while the card's sequence runs so the turn
  keeps its frame pacing (0119/0120).
- The title sits one spacing step under the header rule (24px desktop, 16-24px mobile) and the card
  fills the rest of the first screen, leaving 24-35px above the fold. This supersedes the earlier
  "title centred in the gap" rule (ticket 0047): the title is close to the header and the artwork
  takes the space.
- The card is a `button`: its accessible name is "Play the video for The Dancer", it shows the
  artwork with no play badge, and it is height-bounded from the viewport (`calc(100vh - 15rem)`),
  so its width follows the 827:1470 ratio and never overflows. Its frame, glow, face and back carry
  the 12px `rounded-card` radius (0115); the video frame stays square. Hover scales it to 1.02 over
  300ms (`transform` only, `will-change: transform`) and fades in a static, blurred
  `brut-gold-light` glow behind it (opacity 0 → 0.25), so no shadow or filter is repainted (ticket
  0052). `prefers-reduced-motion` keeps the glow and drops the scale.
- Activating the card runs one transition in four states (`data-state` on the hero; `data-dir` says
  which way it runs): **rest** -> **flipped** (one Y-axis turn to the black back; the turn is held,
  never reversed) -> **faded** (the back's gold contour goes to the canvas and the whole card fades
  out) -> **open**. The frame (`#card-video`) is present under the card from `flipped`, but nothing
  in it is visible or focusable until `open` (0119). In `open` the card is gone and
  `#card-expander` — the black back with its gold border and gradient edge — grows from the card's
  rectangle to the 16:9 frame at the header's content width (the same edges as the wordmark and
  "Get in touch"), and stays as the frame's field and its one visible edge. The frame draws no
  border or field of its own; the embed is created when the expansion lands, never inside the
  motion (ticket 0054).
- The opening runs in four beats (0119, superseding 0079's overlapping move): the turn at 0-300ms;
  the card darkens and fades at 300-500ms, its gold borders and gradient edge reaching the canvas
  before it becomes transparent; the expansion at 500-780ms from the card's rectangle to the frame;
  and at 780-900ms the frame's content — the 16:9 video and its Close control, no title — fades in
  above the back, inset 6px (4px gradient + 2px inner border), at final size (never scaled).
  Nothing in the frame is visible or focusable before it lands, and nothing rotates after the turn.
  The title never moves during the transition.
- Closing (the Close control or Escape) walks back without a flip: the frame's content disappears,
  the back collapses into the card's rectangle (200ms) and the card appears face up in one step;
  there is no `flipped` stop and no turn back. The video unmounts (playback stops), and focus
  returns to the card.
- `prefers-reduced-motion`: the states are reached instantly, with no 3D turn and no expansion; the
  back is already at the frame's box and the content is visible at once.
- Listening links are a labelled list (`Spotify`, `YouTube Music`, `Apple Music`, `Instagram`), each
  an external link with `rel="noreferrer"`, centred under a centred "Listen" heading and sitting
  tight under the card's screen (0086). Each item stacks its brand mark above its label, and the mark renders white
  on the black canvas (`brightness-0 invert` over the source PNG) — one asset per brand, no
  recolouring of the files.
- The subscribe section keeps the template's three states and ids; it is the one backend affordance
  on the page. The app renders one state at a time; the prototype shows all three under
  `#subscribe-states-heading`, carrying the state ids but no `data-proto`, so the marker order stays
  identical between app and prototype.
- `/manage` is a working surface in the same system (black canvas, gold rules, mono labels): one
  view, three states. On a site with no editor yet it shows the setup card (`#manage-setup`, ADR
  0008); logged out it shows only the email + password form (`#manage-login`); logged in it shows
  the Home content groups (`#manage-editor`) with a reset per field and Sign out. Both the setup and
  login cards are only themselves: no subtitle, no intro. The public page never links to it.
- Both cards reserve their error line in a fixed-height slot (min-height sized to the copy at the
  narrowest screen), so a failed sign-in or setup never resizes the card or moves the submit; the
  paragraph itself stays `hidden` until its error state. The message is plain text, not a box: a
  mono `Error` label in tan leads the sentence (0074).
- Signed in, the page is a small CMS. A **breadcrumb** in the body, directly below the header
  (`#manage-breadcrumb`, the page being edited as its one `h1`; the trail grows with sub-pages only),
  is not header content. Beside the content sits a **slim page rail**
  (`#manage-pages`, `manage.pages`, the registered pages as rows with `aria-current="page"`),
  a 112px column at ≥768 (half of the earlier 224px, ticket 0093) and a row above the content below
  it; its `#manage-pages-toggle`
  (`aria-expanded`, `aria-controls`) folds it to a strip (desktop) or to its header row (phones),
  and the rail expands to a page's sub-pages when it has any. The fields sit in the registry's four
  groups (Hero, Tarot card, Listening, Contact and newsletter) as **collapsible** sections
  (`#manage-section-*`, native disclosure, the first open), each labelled by its mono name only.
  The content column starts on the rail's line, so each section's top rule runs the full column width
  and meets the vertical rule on both sides — the left at the rail's line, the right at the content's
  right rule (0091, 0095) — while the content inside a group and the closing panel keep one spacing
  step from each rule (0093); the editor is a closed panel: both vertical rules run down to the
  footer's top line (the editor state sheds its bottom padding) (0091).
  One closing panel (`#manage-actions`) sits in flow below the form (not fixed: a sticky bar
  covered keyboard-focused fields, checker `focus-hidden`). The panel is only the Save button
  (`#manage-save`), whose `data-state` carries the state on the tokens: `clean` grey with the canvas
  surface, `dirty` `brut-danger` with white text, `saved` `brut-success` with canvas text, easing back
  to `clean` after ~800ms (0088). No sentence sits beside it. A successful save is confirmed by the
  button alone — no toast (0093) — while reset and upload, which have no other confirmation, show
  theirs in the toast (`#manage-toast`) at the top of the editor on `brut-success`; a failure is
  `brut-danger` there. `#manage-status` stays as a visually hidden `role="status"` region for screen
  readers. A failed save shows the reason in `#manage-error-line` in the panel as `brut-danger` text
  with no box and no padding (and no space at all when there is no error); the text fades out on the
  button's own ~800ms clock while the button stays `dirty` (0093). A
  signed-in editor also replaces the header's "Get in touch" link with the Sign out action
  (`#manage-signout`); the cards keep the public link. `/manage` uses no display type: its headings
  are the body and mono faces (0076, 0082).
- Content fields (`ADR 0006`) render the typed registry in `shared`: text, multiline, url, email and
  image, each with its static fallback. A saved value replaces the fallback; reset removes it. The
  registry also carries each field's prototype id suffix and whether it spans both columns, so the
  port's ids and widths are the prototype's rather than guessed from the kind (0094). The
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
- Shaders are static assets: `SPEC/assets/shaders/` holds the GLSL and `manifest.json`, served at
  `/static/shaders`; one renderer, `/static/shaders.js`, paints the canvas in prototype and app.

## 5. Accessibility and responsiveness

- Landmarks (`header`, `nav`, `main`, `footer`), one `h1` (the title), keyboard-reachable card and
  links. The card is reachable by keyboard and opens with Enter or Space.
- The modal moves focus into itself, returns focus to the card on close, and has the accessible
  name "Video" (it carries no visible title, ticket 0051).
- Contrast: `#F5F5F5` on `#0A0A0A` passes AA; tan `#DD614C` on black passes for text and borders;
  deep red `#DC2626` is a fill under light text, except the editor's error line, which uses it as
  text on the panel at 4.3:1 (recorded in section 8).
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
| Palette | Black canvas and white text from soultek.art; tan `#DD614C` and deep red `#DC2626` as accents. |
| Typography | Cinzel Decorative (display) and Libre Baskerville (body), both used by soultek.art; JetBrains Mono for labels. |
| Imagery | Extracted from `designs/Soultek-Landing-Page.svg` and the artist's site into `SPEC/assets/soultek/`, downscaled, never hotlinked. |
| Scope | Home page plus `/manage` (editor login and content form), with the newsletter form in the footer. More pages register in the content registry. |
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
| `flush` (FAIL) on `/manage` at 375 | The editor state sheds the page's bottom padding so the rail and the content reach the footer's rule at ≥768 (0091); on a phone the rail is a row, the closing panel is the last row, and the footer rule follows it directly — the developer's 0091 review asked for no bottom gap at 375. |
| `placeholder` | The subscribe section shows its three result states as sample data (`name@example.com`); no address or number is published. The copy is illustrative until the content run. |
| `text-contrast` | The editor's error line is `brut-danger` `#dc2626` text on the panel's `brut-surface` (4.3:1), just under AA for small text. It is the palette's only red token and the review asked for red text there (0093); deep red stays a fill. The prototype's subscribe error state is the same red on `brut-canvas` (4.1:1) until the content run replaces the sample copy. |
| `effects-fit` | Shader grounds are for tech pages by the skill's table; this is a `place` page. The hero's *Desert Sand* ground is the developer's explicit request (comment `2j6or3fuxbolea6`, tickets 0110/0113): one self-hosted WebGL2 context, reduced to a still frame under reduced motion and paused while the video frame is open or the tab is hidden. |
| `gl-fallback` | With the shader rejected (compile or link failure, or no WebGL2) the hero keeps its `brut-canvas` band and the title keeps its outline. The developer chose the black band over a poster asset on 2026-11-28 (ticket 0110), so no still picture replaces it. |
| `container-edges` on `.hero-ground` | The ground is deliberately full-bleed: the comment asked for the background to take the whole width of the screen. The section's content stays on the container lines; only the background layer leaves them. |
| `hover` (WARN) | The nav's "Get in touch" does answer the pointer: measured, it goes from `brut-muted` `rgb(156,163,175)` to `brut-primary` `rgb(221,97,76)` over its 150ms transition. The checker's pointer pass reads it before the transition lands; every other hover in the layer passes. |
| `container-edges`, `hero-screen`, `one-heading`, `one-section`, `section-height`, `text-only`, `copy-headline`, `no-visual`, `fold-action` on `/manage` | `/manage` is an admin form, not a marketing page: one centred state card (setup, sign-in or the editor form), one page `h1` and a thin copyright footer. It has no hero, picture, moment or several screens; its inner content shares the header's edges, and the headings name the state, not a claim. Save closes the long form instead of sitting in the first screen: a sticky duplicate was tried and rejected because it covered keyboard-focused fields (`focus-hidden`). |
| `row-lines`, `container-edges` on the editor form | The signed-in view is deliberately two columns: a Pages rail on the content edge and the form starting at the rail's right rule. A row's first item therefore starts at the form column, not the page margin; that split is the CMS layout. |
| `action-repeat` on `/manage` | Each field carries its own Reset; the editor's model is one value, one reset, so the action repeats down the form by design. |
| `body-size`, `hole`, `stranded-action`, `fold-cut`, `copy-headings`, `off-grid` (WARN) on the editor | The hints and labels are metadata at 14px. The rail is short with one page, so the space beside the long form is the rail's column (it grows with pages). Save's own closing panel reads as stranded because it is the form's only action. The page scrolls, so a hint can sit under a 1024 fold. "Listening" is the site's section noun (the footer's `Listen`). The URL inputs' 2px offset is their border against the label's text edge. |
| `empty-area` (FAIL/WARN) on `/manage` | The logged-out and first-run pages are only the centred sign-in or setup card; the air around it is the design (comment `78ppt30mttrsj7y`), not a missing section. |
| `forms` on `/manage` | The prototype's forms are static by contract: the login, setup, sign-out and content forms name the real routes, but the prototype prevents the submit so a reviewer cannot leave the page; the app posts to the same routes. |
| `form-fields` (WARN) on `/manage` | The login identifier is an email address but the field is the account name, so it carries `autocomplete="username"` (the password-manager pair) rather than `email`. The editor's fields are page copy, not identity or contact fields: an `autocomplete` there would offer the editor's own name or address as the page's content, so they carry none. The forms are server-rendered: a success is a redirect or reload and a failure re-renders the `role="alert"` line under the fields, so there is no separate `role="status"` line to announce (the content form's own `#manage-status` is a live line). |
| `tap-size` (WARN) on `/manage` | The four prototype-only state buttons are a review aid, not app UI; every app control is 44px. |

Everything else the checker reports as PASS stays required: focus rings, alt text, one `h1`,
landmark order, reduced motion, no autoplay, equal left/right edges of the content column.
