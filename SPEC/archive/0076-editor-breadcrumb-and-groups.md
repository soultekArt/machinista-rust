# 0076 - Editor: breadcrumb, no rail, collapsible groups, plain type

Status: done
Phase: prototype
Blocked by: none
Blocks: 0077
Plan: `SPEC/plans/0055-content-editing.md`
Applies: review round 12, comments `sfjgwdqfk8pgdl8` (breadcrumb), `ugksoqsiyr0jc98` (standard CMS
editing / collapsible groups), `hwbjkidgn1vyb06` (no display lettering), `5ly91rzaj0h5uxf` (header
"Get in touch" -> sign out)

## Scope

The signed-in `/manage` editor is reshaped. 0072/0073's rail and heading block are replaced; the
field groups survive as collapsible sections.

- **Breadcrumb, under the logo.** A breadcrumb directly below the site logo names where the editor is
  (`Soultek / Manage / Home` or equivalent), showing which page is being edited. It replaces **both**
  the page heading block (`#manage-intro`: eyebrow, "Manage" h1, intro paragraph) and the editor
  heading block ("Home page content" h2, its sentence, "Signed in as ...").
- **No rail.** `#manage-pages` / `#manage-page-home` and the `manage.pages` marker disappear from the
  editor state; the breadcrumb is the only page indicator. A future second page grows the breadcrumb,
  not a sidebar.
- **Collapsible groups.** The four groups stay (Hero, Tarot card, Listening, Contact and newsletter),
  rendered as collapsible sections with their registry ids unchanged (`#manage-section-*`): a
  heading/summary acts as the toggle, one group is open by default (choose and record which, e.g. the
  first), the rest closed. Native disclosure is preferred (no JS dependency); all fields are present
  in the DOM whether open or closed.
- **Plain type.** Every display-font use on `/manage` becomes the sans body face: the "Manage" h1 on
  the cards, the group headings and any card titles. The home page keeps its display type.
- **Header action.** While the editor is signed in, the site header's "Get in touch" link is replaced
  by the sign-out control (it is the same action as `#manage-signout`; the prototype shows the state,
  0077 wires it). The login and setup cards keep "Get in touch" and no sign-out.
- `#manage-actions` (status + Save) stays in flow below the groups; the save/status ids and the
  `#manage-field-*` ids are unchanged.
- Remove the `manage.pages` entry from `SPEC/DESIGN.md` section 3 if it lists it, and record the new
  chrome (breadcrumb) there; `[data-proto]` sequences stay non-empty and match 0077.

## Acceptance tests

- At 375/768/1280: a breadcrumb sits under the logo naming the page; no rail and no `manage.pages`
  marker anywhere in the editor state; the heading block is gone.
- The four groups render in registry order, collapsible, with every field present; expanding and
  collapsing does not lose a value or move the save panel out of flow.
- No display font remains on `/manage` (h1, group headings, card titles use the sans face); the home
  page is unchanged.
- Signed in: the header shows sign out instead of "Get in touch". Signed out: the cards keep
  "Get in touch" and show no sign-out.
- Screenshots at 375/768/1280 (open and closed groups) in the Outcome; `data-proto` ids unchanged
  except the removed rail, and DESIGN.md section 3 updated.

## Outcome

Done (2026-11-18). `SPEC/html/manage.html` is reshaped:
- a breadcrumb (`#manage-breadcrumb`) directly below the logo — `Soultek / Manage / Home`, its page
  being the state's one `h1` — replaces `#manage-intro` and the editor's heading block;
- the rail (`#manage-pages`, `manage.pages`) is gone; DESIGN section 3 no longer lists it;
- the four groups are native `<details>` (`#manage-section-*`: Hero open, the rest closed) with a
  mono label, a one-line hint and a chevron that turns when open; every field stays in the DOM;
- no display type on `/manage` (0 elements compute a Cinzel family); the card h1s use the body face;
- the header's "Get in touch" becomes the sign-out action (`#manage-signout`) while signed in; the
  cards keep the public link.
- Prototype-only convenience: `?state=login|login-error|setup|setup-error|editor|editor-saved` opens
  a state directly (the design checker uses it).

Measurements at 375/768/1280: breadcrumb top 76px under the header, four groups holding 1/4/4/2
fields with only Hero open, `h1` = "Home", sign-out visible and "Get in touch" hidden, no display
fonts, no horizontal scroll; a closed group opens on click (`open` false -> true). Checks:
`npm run prototype` 28/28, `npm run shots` 12/12, `npm run css:check` 0.

`consistency.mjs --page software` on the login state and `?state=editor`: every accessibility leg
passes (focus-visible, tap-size after fixing the state chips and the breadcrumb, text-contrast,
heading-order, focus-hidden, skip-link, field-label, img-alt). The remaining FAILs are the
marketing-site rubric on an admin surface — section-height / one-section / hero-screen / text-only
(one centred card per state is the design, 0064), container-edges (the centred card, plus the same
`max-w-6xl` header and footer as home), action-repeat (one Reset per field is the registry
contract), copy-headline (the h1 is the breadcrumb's page name) and forms (the prototype has no
backend, by this skill's rule). WARNs kept, with reasons: heading-scale (plain type is this
ticket's brief), copy-length, fold-cut, stranded-action, moment-none (marketing), form-fields (the
login identifier uses `autocomplete="username"`, the correct token; its error is `role="alert"`),
hover on the header link (verified rgb(156,163,175) -> rgb(221,97,76); the checker read it
mid-transition). The one remaining tap-size WARN is the site logo link, shared with the home page.
Screenshots: `/tmp/opencode/p12-editor-{375,768,1280}.png`, `p12-editor-open-card-1024.png`.

