# Plan and ticket numbering

Numbers are project-wide and never reused, so two agents can work in parallel without colliding.

- **Next id = highest 4-digit id + 1**, counted across every `.md` in `SPEC/plans/`,
  `SPEC/tickets/`, `SPEC/archive/`, and the demo home (`SPEC/demo/plans|tickets|archive/`, whose
  files carry a `demo-` prefix so they can never look like fresh template ids).
  There is no fixed next number to remember: compute it every time, and let
  `./scripts/check-skills.sh` prove it is free of duplicates.
- File name: `NNNN-<slug>.md` (plans and tickets share the sequence: a plan and its tickets get
  consecutive numbers from the same counter).
- Plans live in `SPEC/plans/`, tickets in `SPEC/tickets/`; a finished ticket moves to
  `SPEC/archive/` **keeping its number**.
- Ids are never edited, never reused after an archive, and never re-numbered.
- `./scripts/check-skills.sh` fails on a duplicate id, a non-4-digit id, or a demo file without
  the `demo-` prefix.

## Where the demo lives

The template ships with one worked example. Everything that belongs to it sits in `SPEC/demo/`:

```
SPEC/demo/
  DESIGN.md        reconciled design for the demo (template default is ../DESIGN.md)
  html/            prototypes
  assets/          mockup and placeholder images (served by the app as /assets)
  plans/ tickets/ archive/   demo-run history (demo- prefixed ids)
  e2e/checks.json  demo selectors for the browser checks
```

A new project from this template starts with an empty `SPEC/plans/`, `SPEC/tickets/`,
`SPEC/archive/`, `SPEC/html/` and its own `e2e/checks.json`; `init-app` creates them. Deleting
`SPEC/demo/` is safe once the template is no longer being validated with it.
