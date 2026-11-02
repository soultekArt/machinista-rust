# Handover — end of the validation run (2026-11-02)

What the original request asked for, what is proven, and what a next agent must adjust before the
template is finished. Workflow rules live in `SPEC/WORKFLOW.md`; open items in `SPEC/issues.md`.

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
| Mockup analysed, DESIGN.md reconciled | done | `SPEC/mockups/julian-martinez.jpeg`, DESIGN.md sections 1-2, 7 |
| Standalone prototype | done | `SPEC/html/index.html` opens directly in a browser |
| Prototype served next to the implementation | done | review shell: bar + sidebar + one frame; **Prototype** swaps the frame to `GET /__preview/prototype/index`, the sidebar carries the width presets and the comment picking, and **Inspect** hovers over the frame without resizing it, pressed while open (ticket 0020) |
| Same assets in prototype and app | done | `npm run check`: `prototype and app load the same assets - 10 images, 10 in prototype` |
| Prototype is the only visual source | done | no HTML copy under `crates/`; assets only in `SPEC/assets/` |
| `data-proto` ids join prototype ↔ Rust ↔ DESIGN.md | done | 18 markers, `npm run check` `components in the same order` |
| Rust implementation of the home view | done | `crates/server`, 27 unit + 2 + 3 integration tests with `--features preview` |
| Review loop (comments → prototype → Rust) | done, used twice | PocketBase `prototype_comments`, tickets demo-0014/0015 |
| Prod build without review tooling | done, code level | `--features preview` off in prod image; image build not run here |
| Browser checks | done | `npm run check`: 12/12 (three widths) + 5/5 |
| Toolchain + skills gates | done | `./scripts/check-toolchain.sh`, `./scripts/check-skills.sh` exit 0 |

## 3. Adjustments the next agent must make

1. **Delete the demo content.** `crates/shared` still holds the demo's films, copy and nav, and the
   routes are named after them (`routes/home.rs`, `views/film_card.rs`, `section_heading.rs`).
   A real project replaces these with its own views; the preview only ever reads files, so no body
   of the Rust app depends on the demo HTML.
2. **One prototype per view, no duplicate.** When a view is promoted, edit `SPEC/html/<view>.html`
   first; `crates/server/src/views` mirrors it class for class. `e2e/checks.json` lists the measured
   ids and must be updated with them (`npm run check` fails loudly on a missing id).
3. **Prototype, then measure.** Open the app in preview (`./scripts/dev-stack.sh`) - a shell with a
   bar, the Inspect sidebar and one frame. **Prototype** swaps the frame to the raw `SPEC/html` file
   (same `/assets`), **Desktop/Tablet/Mobile** resize that frame only, and the wrapper never moves.
   `npm run check` measures the app's clean document (`?__preview_frame=1`) against the prototype.
4. **Adding a view** follows the `feature` skill: plan/ticket numbers from `SPEC/NUMBERING.md`
   (highest + 1 across `SPEC/*` and `SPEC/demo/*`), prototype, review, implement, archive.
5. **Demo history stays in `SPEC/demo/`** (design + `demo-` prefixed plans/tickets/archive). Do not
   renumber it; `./scripts/check-skills.sh` enforces the prefix and rejects duplicates.
6. **Container images were not built in the final state** except the preview image; the prod
   `Containerfile` was changed (it copies `SPEC/assets` and creates `/app/SPEC/html`), so run
   `podman-compose --profile prod build app` once before relying on prod.
7. **Review run keys**: comments carry `run` (`shared::REVIEW_RUNS`, currently `r001`). Starting a
   new pass means adding the next key and setting processed comments to `archived`.

## 4. Reproduce the checks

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
server `10 + 2 + 3` passed; preview `27 + 2 + 3` passed; `npm run check` `12/12` and `5/5`.
