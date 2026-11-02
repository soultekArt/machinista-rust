# DESIGN.md questionnaire

Used by `init-app` step 2 to reconcile the template default in `SPEC/DESIGN.md` with the material
the user brings. Ask one question at a time; write every decision that differs from the default into
DESIGN.md, with the reason.

## Identity

1. Product name and one-line purpose?
2. Who uses it, and on what device most?
3. What design material exists (jpeg, Canva export, PSD, links, "none")? Which views does it cover?
4. Is the template's visual category (bold/expressive brutalism) kept, adjusted, or replaced?

## Colour and type

5. Do the mockup's colours match the default tokens? If not, list the tokens that change (hex) and
   what each is for.
6. Is the default type family kept, or replaced per role (display, body, mono)?
7. Does the mockup's heading scale match the default scale, or does it replace it?
8. Light and dark, or one only?

## Structure

9. Which views exist on day one, and which are later tickets?
10. Which components repeat across views (nav, cards, forms, footer)?
11. For each commentable region: what stable id will it get, and does it come from the mockup?
12. Which elements do the browser checks measure (`e2e/checks.json`: h1, h2, header, hero …)?

## Behaviour and content

13. Which states must be prototyped: empty, loading, error, success, disabled?
14. Backend needs per view (read / write / auth) and the PocketBase collections behind them?
15. Real content available now, or realistic sample data until later?

## Constraints

16. Accessibility needs beyond WCAG AA (contrast notes, keyboard paths, reduced motion)?
17. Responsive breakpoints to verify (default: 375 / 768 / 1280)?
18. Deploy target and any hosting constraints?

## Output

- `SPEC/DESIGN.md` sections 1-3 filled, deviations from the default recorded in section 7.
- `SPEC/plans/NNNN-<slug>.md` with the view list, and one ticket per view.
- `e2e/checks.json` for the measured elements (see step 5 of `init-app`).
