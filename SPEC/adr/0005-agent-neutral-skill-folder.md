# 0005 - One agent-neutral skill folder

Status: accepted (2026-11-16)

## Context

Project skills lived in `.claude/skills/` and were duplicated byte-for-byte into `.gg/skills/` for
runners that read that path. `scripts/check-skills.sh` existed only to keep the two copies equal. The
vendored upstream skills added a third bucket, `.claude/skills/mattpocock/`, mirrored the same way.
FEATURE.md asks that the workflow be reproducible with any agent.

## Decision

The single skill folder is `.agents/skills/`. Each skill is `.agents/skills/<name>/SKILL.md`. Runner
paths (`.claude/skills`, `.gg/skills`) point at it with symlinks, not copies. `AGENTS.md` indexes the
skills in one table.

## Consequences

- There is no mirror to keep equal; `check-skills.sh` checks the folder against the index and the
  id/prefix rules only.
- A runner that cannot follow symlinks reads `.agents/skills` directly; `AGENTS.md` names that path.
- Vendored upstream skills keep their upstream text; the README and the licence stay at the bucket
  level, as before.
