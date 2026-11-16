# Open template items

Reviewed 2026-11-02, after the template/demo split.

1. **The starting example is a slice, not a site.** Home is the hero plus the subscribe form and
   `/about` is the second page (ticket 0025). A new project writes its own views, starting from
   `SPEC/DESIGN.md` and its mockup; there is no demo catalogue left to delete.
2. **Auth token expiry.** `POCKETBASE_ADMIN_TOKEN` is captured when the preview container starts and
   expires on its own; run `./scripts/dev-stack.sh` again to refresh it.
3. **Re-measured elements.** When a project changes a measured id, edit `e2e/checks.json`; the
   checks fail loudly when a selector matches nothing.
4. **Skills are read, not invoked.** The session runner loads only its own skills; every skill is
   `cat .agents/skills/<name>/SKILL.md` (see `AGENTS.md`).

- Prototype served as a standalone page: `GET /__preview/prototype/<view>` returns the raw
  `SPEC/html/<view>.html` (relative `/assets/...` references work because the app serves them), and
  the preview bar's **Prototype** button toggles the view to it (pressed while showing).
- Mockup: a new project puts its own design in `SPEC/mockups/`; 0025 removed the demo's, which stays
  in git history and in `SPEC/demo/DESIGN.md`.

## Resolved 2026-11-02

- Setup docs (checklist item `docs`): there was no `README.md` and no licence file, and
  install/run/test steps sat in `INIT.md`, `HANDOVER.md`, `SPEC/WORKFLOW.md` and `e2e/README.md`.
  Now `README.md` is the single home for them and `LICENSE` (MIT) exists; `HANDOVER.md`,
  `SPEC/WORKFLOW.md` and `e2e/README.md` point to the README.
- `INIT.md` (original request): it duplicated the purpose text of `README.md`/`CONTEXT.md`. Decision:
  kept unedited, flagged as historical in the README "Where things live" and `CONTEXT.md`.
- Setup-phase documents (`INIT.md`, the stack blueprint): both root files were artefacts of the
  project's setup, not live specs, so they now live in `SPEC/setup/` unedited (blueprint renamed
  `rust-htmx-pocketbase-blueprint.md`). Every reference - README, `CONTEXT.md`, `HANDOVER.md`,
  `scripts/check-toolchain.sh` - points at the new paths.
- Prototype directory: one home, `SPEC/html`; `SPEC_HTML_DIR` may list several folders with `:` and
  the first one holding the view wins. Pinned by
  `routes::tests::prototypes_default_to_the_projects_own_home_not_the_demo` and
  `routes::preview::tests::the_first_directory_with_the_prototype_wins`.
- Prototype assets: `SPEC/assets/`, served by the app at `/assets` for prod and preview.
- Demo plans renamed to `demo-0001-…`, `demo-0002-…` so the demo-prefix check passes.

- Template home completeness: `SPEC/templates/design/questionnaire.md` restored (it had been emptied
  during the split), so `init-app` step 2 resolves.
- Fresh-project preview: compose no longer pins the demo dir (`${SPEC_HTML_DIR:-/app/SPEC/html}`),
  both prototype dirs are mounted, the image creates `/app/SPEC/html`, and `dev-stack.sh` recreates
  the preview container when it cannot see the chosen folder (read-only mounts keep stale bindings).
  `e2e/lib.mjs` builds from the prototype dir actually served. Proven with `SPEC/demo/` moved aside
  and again after restoring it.
