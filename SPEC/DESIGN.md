# DESIGN.md

Rules for look and feel, and the contract between prototype and implementation.
Section 2 is the template default (Brutalism); the demo's mockup and its reconciliation are archived in `SPEC/demo/DESIGN.md`. A new project reconciles its own mockup here during `init-app`. Later changes go through a review loop, never silently.

## 1. Project identity

- Product name: **Robert Banziziki** (`shared::AUTHOR_NAME`; the starting example's identity, change it per project)
- One-line purpose: portfolio site for a documentary filmmaker - an identity block on the home page and a newsletter list.
- Audience: festival programmers, distributors, viewers; visitors on mobile and desktop.
- The starting example is the home hero plus the subscribe form; add the project's own sections as tickets.

## 2. Visual tokens and theme

Category: Bold & Expressive (Brutalism) - flat, square, unadorned, monochrome chrome so film stills carry all the colour.
Reconciliation with the mockup: dark canvas, single type family, moderate scale; mockup accent decisions recorded in section 7.

### Colour

| Token | Hex | Tailwind class | Use |
| --- | --- | --- | --- |
| Canvas | `#0A0A0A` | `brut-canvas` | page background |
| Surface | `#141414` | `brut-surface` | raised blocks, form fields |
| Border | `#2A2A2A` | `brut-border` | 1-2px rules and dividers |
| Text | `#F5F5F5` | `brut-text` | body copy and headings |
| Text muted | `#9CA3AF` | `brut-muted` | metadata, captions, footer |
| Primary | `#DD614C` | `brut-primary` | hover, focus-visible ring, links, active state only |
| Success | `#16A34A` | `brut-success` | form success |
| Warning | `#D97706` | `brut-warning` | cautions |
| Danger | `#DC2626` | `brut-danger` | form errors |

Rules: the page is monochrome at rest - primary is an interaction signal, never a resting fill for large areas. Film stills are the only saturated imagery. No off-palette colours when a token solves it.

### Typography

- Family: **Darker Grotesque** everywhere (primary + display); **JetBrains Mono** for labels, metadata and overlines, uppercase with `tracking-widest`. Both from Google Fonts.
- Weights in use: 500 (body), 700 (headings), 800 (hero). 900 reserved for the poster-title overlays.
- Moderate, mockup-like scale: hero name `text-4xl`, `md:text-5xl`; section headings `text-2xl md:text-3xl`; body `text-base`/`text-lg`; metadata `text-xs`/`text-sm`.
- Never flatten hierarchy with one size/weight everywhere.

### Spacing and grid

- Spacing scale 4/8/12/16/24/32 (Tailwind `1/2/3/4/6/8`). No ad-hoc offsets.
- Sections: `py-16 md:py-24`, rhythm consistent across the page.
- Content column: `main#main-content`, `max-w-6xl mx-auto px-4 md:px-8`.
- Film grids: 1 column below `sm`, 2 at `sm`, 3 at `md`; gap `gap-4`.

### Shape and elevation

- Sharp corners everywhere (`rounded-none`). No soft shadows; separation via border (`brut-border`) and whitespace.
- Hero image bleeds to the content edges, no card frame.

### Motion and interaction signal

- 150-250ms `ease-out`. Primary is the interaction signal: link hover and focus-visible ring (`outline-4 outline-offset-2 outline-brut-primary`), poster hover (slight scale or overlay at low opacity).
- Explicit hover, focus-visible, active, disabled and loading states.

### Voice

- Concise, confident, first person ("Follow Me."). UI labels literal ("Subscribe", "Screening Events"). No filler.

### Anti-patterns

- No off-palette colours, gradients, glassmorphism, soft rounded cards, or drop shadows.
- No flat type hierarchy, no decorative effects that hurt contrast.

## 3. Components

Each component has: a prototype anchor id, a `data-proto` value, a Rust location.
Keep this table up to date; it is how an Inspect comment finds the code.

| Prototype id | `data-proto` | Rust location |
| --- | --- | --- |
| `app-header` | `layout.header` | `crates/server/src/views/layout.rs` |
| `site-nav` | `layout.nav` | `crates/server/src/views/layout.rs` |
| `main-content` | `layout.main` | `crates/server/src/views/layout.rs` |
| `site-footer` | `layout.footer` | `crates/server/src/views/layout.rs` |
| `home-hero` | `home.hero` | `crates/server/src/routes/home.rs` |
| `hero-tagline` | (inside `home.hero`) | `crates/server/src/routes/home.rs` |
| `about-hero` | `about.hero` | `crates/server/src/routes/about.rs` |
| `follow-me` | `footer.follow-me` | `crates/server/src/views/layout.rs` |
| `subscribe-form` | `footer.subscribe` | `crates/server/src/views/subscribe_form.rs` |
| `subscribe-success` | `footer.subscribe-success` | `crates/server/src/views/subscribe_form.rs` |
| `subscribe-error` | `footer.subscribe-error` | `crates/server/src/views/subscribe_form.rs` |
| `subscribe-unavailable` | `footer.subscribe-unavailable` | `crates/server/src/views/subscribe_form.rs` |

Component rules:
- Buttons: primary action is text-colour fill with canvas text (inverse), square, 2px border; hover switches border/text to primary. Secondary actions are outlined in `brut-border`.
- Inputs: visible label (mono overline), 2px `brut-border`, `brut-surface` fill; focus-visible primary ring; error message in danger linked with `aria-describedby`.
- Cards/sections: square, no padding inside poster cards - the still fills the tile.
- Film poster title overlays are part of the still image in the prototype (not re-typeset in HTML) until real assets exist.
- The subscribe form's three states live under `subscribe-states-heading` in the prototype and swap
  the whole `#subscribe-form` section on POST; the state ids above are the join keys for comments.

## 4. Prototype rules

- One file per view: `SPEC/html/index.html` (home). Other routes are tickets.
- Standalone: fonts, HTMX and Tailwind from CDN (tokens via `@theme`), no build step, opens in a browser as-is.
- Every commentable element has a stable `id` from section 3. kebab-case, never reused, renamed only with this table.
- Same classes in prototype and Maud - copy the class string. Token classes (`brut-*`) must also exist in `tailwind.config.js` so both render identically.
- Poster and hero images: local placeholder files in `SPEC/assets/` referenced by relative path; no hotlinks.
- Content is realistic sample data.

## 5. Accessibility and responsiveness

- Landmarks (`header`, `nav`, `main`, `footer`), one `h1` (the hero name), keyboard-reachable nav and form.
- Contrast: `#F5F5F5` on `#0A0A0A` passes AA; muted `#9CA3AF` is for short metadata only; primary `#DD614C` on dark passes for text, never as a fill under small text without contrast check.
- Mobile first: verify at 360px, 768px and 1280px. No horizontal scroll at any width: the header stacks (brand, then nav) below `md` and the nav wraps rather than overflowing.

## 6. Interaction rules

- Navigation uses `hx-boost` with `hx-target="#main-content"`.
- Every HTMX request returns a fragment; full page only on first load.
- `POST /subscribe` returns success or error fragment, keeps the entered e-mail on error, disables the button while loading.
- Loading and error states are part of the prototype.

## 7. Initialisation decisions (template starting example)

What the template's default design inherits; a new project answers the questionnaire in
`SPEC/templates/design/questionnaire.md` and records its own answers here.

| Question | Decision |
| --- | --- |
| Palette | Dark canvas, monochrome at rest, primary only for hover/focus/links. |
| Typography | Darker Grotesque site-wide, JetBrains Mono for labels. |
| Scale | Moderate scale, not the maximal brutalist display scale. |
| Scope | Home hero + subscribe form; `/about` is the second page. Everything else is a ticket. |
| PWA | Manifest, icons and service worker in `SPEC/assets/`; theme colour `#0A0A0A`; the worker never caches HTML. |
| Footer legal line | "© 2025 by <author>" kept as sample text. |
| Demo | The filmmaker catalogue that validated the workflow (films, posters, coming-soon grid) lives in `SPEC/demo/` and `SPEC/archive/`, not in the template. |
