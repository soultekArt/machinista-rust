# Open template items

Reviewed 2026-11-02, after the template/demo split.

1. **Demo assets are still baked into the runtime.** `Containerfile` copies `SPEC/demo/assets`, the
   router serves `/assets` from it, and the home view renders demo films. Splitting the demo app
   out of `crates/*` is a separate change.
2. **Auth token expiry.** `POCKETBASE_ADMIN_TOKEN` is captured when the preview container starts and
   expires on its own; run `./scripts/dev-stack.sh` again to refresh it.
3. **Re-measured elements.** When a project changes a measured id, edit `e2e/checks.json` (or the
   demo's `SPEC/demo/e2e/checks.json`); the checks fail loudly when a selector matches nothing.
4. **Skills are read, not invoked.** The session runner loads only its own skills; every skill is
   `cat .claude/skills/<name>/SKILL.md` (see `AGENTS.md`).

## Resolved 2026-11-02

- Prototype directory: the server default is `SPEC/html`; the demo is opted into by `compose.yaml`,
  `dev-stack.sh` and `e2e/lib.mjs` (which fall back to `SPEC/demo/html` only while `SPEC/html` has
  no `.html` files). Pinned by `routes::tests::prototypes_default_to_the_projects_own_home_not_the_demo`.
- Demo plans renamed to `demo-0001-…`, `demo-0002-…` so the demo-prefix check passes.
