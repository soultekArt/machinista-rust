#!/usr/bin/env bash
# Validate the project skills: every skill folder has SKILL.md, the mirror is identical, and
# AGENTS.md indexes exactly the skills that exist. Exit 1 on any problem, listing all of them.
#   ./scripts/check-skills.sh
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root
readonly canonical="$project_root/.claude/skills"
readonly mirror="$project_root/.gg/skills"
readonly agents_file="$project_root/AGENTS.md"
problems=()

folders() { find "$1" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort | xargs -n 1 basename 2>/dev/null || true; }

[[ -d "$canonical" ]] || problems+=("missing $canonical")

# 1. Every folder carries SKILL.md, and nothing else lives beside it.
for dir in "$canonical"/*/; do
  [[ -d "$dir" ]] || continue
  name=$(basename "$dir")
  [[ -f "$dir/SKILL.md" ]] || problems+=("$name: no SKILL.md")
  # Shell-quoted list so a stray file shows up as "foo.txt".
  extra=$(find "$dir" -mindepth 1 -maxdepth 1 ! -name SKILL.md -print -quit)
  [[ -z "$extra" ]] || problems+=("$name: unexpected ${extra#"$dir"}")
done

# 2. The mirror is the same tree, byte for byte.
canon_names=$(folders "$canonical")
mirror_names=$(folders "$mirror")
for name in $canon_names; do
  [[ -d "$mirror/$name" ]] || problems+=("$name: missing from .gg/skills")
done
for name in $mirror_names; do
  [[ -d "$canonical/$name" ]] || problems+=("$name: only in .gg/skills")
done
for name in $canon_names; do
  [[ -d "$mirror/$name" ]] || continue
  diff -r -q "$canonical/$name" "$mirror/$name" >/dev/null || problems+=("$name: .claude and .gg copies differ")
done

# 3. AGENTS.md indexes each skill exactly once, and nothing that does not exist.
if [[ ! -f "$agents_file" ]]; then
  problems+=("missing AGENTS.md")
else
  for name in $canon_names; do
    # shellcheck disable=SC2016
  count=$(grep -cF "| \`$name\` |" "$agents_file" || true)
    [[ "$count" == "1" ]] || problems+=("AGENTS.md: $name listed $count time(s), expected 1")
  done
  # Table rows look like: | `name` | use when... |; the backtick is a literal, not a command.
  # shellcheck disable=SC2016
  listed_skills=$(grep -oE '^\| `[a-z0-9-]+` \|' "$agents_file" | cut -d'`' -f2)
  for listed in $listed_skills; do
    [[ -d "$canonical/$listed" ]] || problems+=("AGENTS.md: lists $listed but .claude/skills/$listed is missing")
  done
fi

# 4. The single load instruction promised by AGENTS.md still works.
for name in $canon_names; do
  grep -qF "cat .claude/skills/$name/SKILL.md" "$agents_file" 2>/dev/null ||
    grep -qF 'cat .claude/skills/<name>/SKILL.md' "$agents_file" ||
    problems+=("AGENTS.md: no load instruction for $name")
done

if ((${#problems[@]} > 0)); then
  printf 'FAIL %s\n' "${problems[@]}" >&2
  exit 1
fi
echo "ok   skills: $(echo "$canon_names" | tr '\n' ' ')"
echo "skills ready"
