# Handover — end of the validation run (2026-11-02)

What the original request asked for, what is proven, and what a next agent must adjust before the
template is finished. Workflow rules live in `SPEC/WORKFLOW.md`; open items in `SPEC/issues.md`.

## 0. Where it stands now (docs run, 2026-11-02)

Sections 1-4 below are the validation run's record. Since then the handover work has been:

- **README and licence.** `README.md` is the human entry point and the single home for install,
  configuration, run and test commands; `LICENSE` is MIT. Section 4 keeps only what was last run.
- **No second intro.** The original request (`SPEC/setup/INIT.md`) and the stack blueprint
  (`SPEC/setup/rust-htmx-pocketbase-blueprint.md`) are archived unedited in `SPEC/setup/`; the README and `CONTEXT.md` say so. Current description: README, `CONTEXT.md`, this file.
- **Docs point at the README.** `SPEC/WORKFLOW.md`, `e2e/README.md` and `AGENTS.md` no longer repeat
  commands; they describe behaviour and link to the README.
- **Checklist state.** `docs` (README/setup) is recorded `pass` in `.gg-checklist.json`, as is
  `agent-setup`; the other 22 items have never been run and are due. The file is local review state
  and is gitignored, so a fresh clone starts with an empty checklist and must not expect these results.

Checks at the end of this run, all green:

```text
cargo fmt --check                                    exit 0
cargo clippy --all-targets --all-features -- -D warnings   exit 0
cargo test -p server                                 13 + 2 + 3 passed
cargo test -p server --features preview              35 + 2 + 3 passed
./scripts/dev-stack.sh --build                       exit 0 (PocketBase :8090, preview :3001)
./scripts/check-skills.sh                            skills ready
./scripts/check-toolchain.sh                         toolchain ready
npm run check                                        12/12 (three widths) and 26/26 (preview shell)
```

**Next steps for new features**

1. Start with `cat .agents/skills/resume-run/SKILL.md`; for a new feature, `cat .agents/skills/add-feature/SKILL.md` (grill -> plan -> tickets -> prototype ->
   review -> implement -> close). Numbers come from `SPEC/NUMBERING.md`, never hard-coded.
2. Remove the demo content first if the project is new (section 3.1) and write
   `e2e/checks.json` from the new `DESIGN.md` section 3 ids - it is gitignored, so a fresh clone has
   none and the prototype leg degrades to one weak selector (section 3.2).
3. Reuse check commands from `README.md` (Tests) only; if a command genuinely changes, change it
   there and let the other docs keep pointing at it.

## 1. The workflow, as specified

1. A visual mockup (`jpeg` / Canva / PSD) is reconciled into `SPEC/DESIGN.md` by `init-app`.
2. The prototype is written as **standalone HTML** in `SPEC/html/<view>.html` and viewable on its own.
3. A human reviews it; review comments are elements of that page.
4. Rust views (`crates/server/src/views`, route modules) **translate** the prototype — same classes,
   same `data-proto` ids — and are promoted to prod as their tickets validate.
5. The app serves the implementation **and** the raw prototype, so the two can be compared at any
   time; `/assets` serves `SPEC/assets` in prod and in preview (`SPEC/assets/*` is referenced as
   `/assets/*` from the prototype and from Maud).
6. History: one plan, tracer-bullet tickets, archived with their outcome; `CONTEXT.md` changelog.

## 2. Checklist against the request

| Requirement | State | Evidence |
| --- | --- | --- |
| Mockup analysed, DESIGN.md reconciled | done | demo mockup (now in git history), `SPEC/demo/DESIGN.md`; template DESIGN.md sections 1-2, 7 |
| Standalone prototype | done | `SPEC/html/index.html` opens directly in a browser |
| Prototype served next to the implementation | done | review shell: bar + sidebar + one frame; **Prototype** swaps the frame to `GET /__preview/prototype/index`, the sidebar carries the width presets and the comment picking, and **Inspect** hovers over the frame without resizing it, pressed while open (ticket 0020) |
| Same assets in prototype and app | done | `npm run check`: `prototype loads its own images from /assets` |
| Prototype is the only visual source | done | no HTML copy under `crates/`; assets only in `SPEC/assets/` |
| `data-proto` ids join prototype ↔ Rust ↔ DESIGN.md | done | `npm run check` `components in the same order` |
| Rust implementation of the home view | done | `crates/server`, unit + integration tests in both feature sets |
| Review loop (comments → prototype → Rust) | done, used twice | PocketBase `prototype_comments`, tickets demo-0014/0015 |
| Prod build without review tooling | done, code level | `--features preview` off in prod image; image build not run here |
| Browser checks | done | `npm run check`: 12/12 (three widths) + 27/27 (preview shell) |
| PWA installed | done (0021) | manifest, icons and service worker in `SPEC/assets/`; prod pages register it, preview never does |
| Toolchain + skills gates | done | `./scripts/check-toolchain.sh`, `./scripts/check-skills.sh` exit 0 |

## 3. Adjustments the next agent must make

1. **The demo content is gone** (ticket 0025): no film catalogue, no poster assets, no stub
   dashboard. Home is the hero plus the subscribe form; a real project replaces these with its own
   views (prototype first).
2. **One prototype per view, no duplicate.** When a view is promoted, edit `SPEC/html/<view>.html`
   first; `crates/server/src/views` mirrors it class for class. `e2e/checks.json` lists the measured
   ids and must be updated with them (`npm run check` fails loudly on a missing id).
3. **Prototype, then measure.** Open the app in preview (`./scripts/dev-stack.sh`) - a shell with a
   bar, the Inspect sidebar and one frame. **Prototype** swaps the frame to the raw `SPEC/html` file
   (same `/assets`), **Desktop/Tablet/Mobile** resize that frame only, and the wrapper never moves.
   `npm run check` measures the app's clean document (`?__preview_frame=1`) against the prototype.
4. **Adding a view** follows the `add-feature` skill: plan/ticket numbers from `SPEC/NUMBERING.md`
   (highest + 1 across `SPEC/*` and `SPEC/demo/*`), prototype, review, implement, archive.
5. **Demo history stays in `SPEC/demo/`** (design + `demo-` prefixed plans/tickets/archive). Do not
   renumber it; `./scripts/check-skills.sh` enforces the prefix and rejects duplicates.
6. **Container images are built.** The prod image was rebuilt and checked by ticket 0022:
   `./scripts/prod-smoke.sh` builds it, asserts the review split (200s, 404s, no review chrome in
   responses or the binary, service worker free of review routes) and stops it.
   `./scripts/dev-stack.sh --prod` runs it on `PROD_PORT`. The deploy story (cwd, env vars, assets,
   PocketBase, reverse proxy) lives in `README.md` "Deploying".
7. **Review run keys**: comments carry `run` (`shared::REVIEW_RUNS`, currently `r001`). Starting a
   new pass means adding the next key and setting processed comments to `archived`.

## 4. Reproduce the checks

Install, run and test commands live in `README.md` (quick start, tests). What was last run:

```bash
./scripts/check-toolchain.sh          # tools; also runs ./scripts/check-skills.sh
./scripts/check-skills.sh             # skills, mirrors, AGENTS.md index, SPEC numbering
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test -p server                  # prod feature set
cargo test -p server --features preview
./scripts/dev-stack.sh                # PocketBase + preview app on :3001
npm run check                         # screenshots 375/768/1280 + prototype view (7 checks)
```

Last run of each: toolchain `toolchain ready`; skills `skills ready`; fmt clean; clippy clean;
server `13 + 2 + 3` passed; preview `35 + 2 + 3` passed; `npm run check` `12/12` and `26/26`.
