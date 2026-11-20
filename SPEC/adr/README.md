# Decision records

Hard-to-reverse decisions, one file per decision, `NNNN-<slug>.md` with Context, Decision and
Consequences. Plans in `SPEC/plans/` hold the reasoning for one change; an ADR here records a
choice the project will live with, and `CONTEXT.md` keeps the running vocabulary.

| Id | Decision |
| --- | --- |
| 0001 | Preview mode is a compile-time cargo feature |
| 0002 | PocketBase select keys carry no dashes, labels live in Rust |
| 0003 | One prototype home (`SPEC/html`), translated into Rust |
| 0004 | Dioxus fullstack replaces Axum + Maud + htmx (rust-ui components) |
| 0005 | One agent-neutral skill folder, `.agents/skills` |
| 0006 | Editable content is key/value in PocketBase with a typed Rust registry |
| 0007 | `/manage` authenticates a dedicated editor account, server-side |
| 0008 | First-run setup claims the empty `editors` collection |
