# Decision records

Hard-to-reverse decisions, one file per decision, `NNNN-<slug>.md` with Context, Decision and
Consequences. Plans in `SPEC/plans/` hold the reasoning for one change; an ADR here records a
choice the project will live with, and `CONTEXT.md` keeps the running vocabulary.

| Id | Decision | Status |
| --- | --- | --- |
| 0001 | Preview mode is a compile-time cargo feature | accepted; amended 2026-11-25 (crate paths) |
| 0002 | PocketBase select keys carry no dashes, labels live in Rust | accepted |
| 0003 | One prototype home (`SPEC/html`), translated into Rust | accepted; amended 2026-11-25 (paths and guard) |
| 0004 | Dioxus fullstack replaces Axum + Maud + htmx (rust-ui components) | accepted; amended 2026-11-25 (Axum routes) |
| 0005 | One agent-neutral skill folder, `.agents/skills` | accepted |
| 0006 | Editable content is key/value in PocketBase with a typed Rust registry | accepted; page scope implemented by plan 0097 |
| 0007 | `/manage` authenticates a dedicated editor account, server-side | accepted; amended by 0008 |
| 0008 | First-run setup claims the empty `editors` collection | accepted |
| 0009 | Template machinery and application code have one boundary | accepted (2026-11-25) |
| 0010 | The native product and the web review harness share one repository | accepted (2026-12-06); amended by 0012, 0014 |
| 0011 | The rewrite is GPLv3-or-later | accepted (2026-12-06) |
| 0012 | Opt-in loopback read-only library server in the native binary | accepted (2026-12-19); amends 0010 |
| 0013 | Port the MK2 controller core before the mixer, synth and effects | accepted (2026-12-20) |
| 0014 | The application repository owns its review harness and preview pages | accepted (2026-12-20); amends 0010 |
| 0015 | The full browser editor ports the original WebUI assets | accepted (2026-12-20) |
| 0016 | Golden-first audio validation against the original C++ engine | accepted (2026-12-20) |
| 0017 | Host-native dev preview, per-project Podman names and cached container builds | accepted (2026-12-20) |
