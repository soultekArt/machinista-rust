# Domain docs

How the vendored engineering skills (`mattpocock/*`) find this repo's domain language and decisions.
Paths differ from upstream's defaults; read this file instead of looking for `GLOSSARY.md`.

## Before exploring, read these

- **`CONTEXT.md`** at the repo root - the shared vocabulary in prose: prototype, review shell, frame,
  ticket, run, scope, promotion, validation runbook. The template's own starting point is
  `SPEC/DESIGN.md` (sections 2 and 7) and it is the design contract, not a glossary.
- **`SPEC/adr/`** - hard-to-reverse decisions, one short record each (index in `SPEC/adr/README.md`).
- **`SPEC/WORKFLOW.md`** - the enforceable process the vendored skills must not contradict.

A separate `GLOSSARY.md` is created lazily, by `domain-modeling`, only if `CONTEXT.md` stops being the
right home for a term; until then, add terms to `CONTEXT.md`. `GLOSSARY-MAP.md` and per-context
files are not used: this is a single-context repo.

## Upstream skill names are file reads here

The vendored skills call each other by name (`Call the Skill tool with "domain-modeling"`, "run
`/grill-with-docs`"). This session runner loads only its own built-in skills, so a named skill means
`cat .agents/skills/mattpocock/<name>/SKILL.md` and then follow it. Names not in the AGENTS.md table
(`grilling`, `grill-me`, `handoff`, `to-questionnaire`, `wait-what`, `writing-for-agents`) were not
vendored: do that step by hand against `CONTEXT.md` and `SPEC/adr/`.

## Use the project's vocabulary

Name concepts as `CONTEXT.md` does (prototype, shell, frame, `data-proto` id, run, validation
runbook), not upstream's synonyms. If the concept is missing, that is a gap for `domain-modeling`, not licence to invent terms.

## Flag ADR conflicts

When a vendored skill proposes something that contradicts `SPEC/adr/` or `SPEC/WORKFLOW.md`, surface
it explicitly, as the upstream `domain.md` asks.
