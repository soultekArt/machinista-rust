#!/usr/bin/env bash
# Validate the project skills and the SPEC numbering: every skill folder has SKILL.md, the
# mirror is identical, AGENTS.md indexes exactly the skills that exist, and plan/ticket ids are
# unique (demo ids carry a `demo-` prefix). The vendored `mattpocock` subcategory is walked too,
# one level deeper, and listed as `mattpocock/<name>`; as vendored code it may carry companion
# files, which the project's own skills may not. Exit 1 on any problem, listing all of them.
#   ./scripts/check-skills.sh
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root
readonly canonical="$project_root/.claude/skills"
readonly mirror="$project_root/.gg/skills"
readonly agents_file="$project_root/AGENTS.md"
problems=()

folders() { find "$1" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort | xargs -n 1 basename 2>/dev/null || true; }

# The vendored skills ship with a README, LICENSE and per-skill companion files (docs, yaml,
# scripts); they are listed as `mattpocock/<name>` so they cannot collide with a project skill.
readonly vendored_subdir="mattpocock"
# sha256 of the upstream README.md body between its two marker lines (commit 5863806).
readonly upstream_readme_sha="32d9469dda4e6103d952909cb83e657b7bec01bc582b6be4cec3b493f66920fd"

# Skill names as AGENTS.md must index them: project folders flat, vendored folders prefixed.
skill_names() {
  local dir=$1 name
  for name in $(folders "$dir"); do
    [[ "$name" == "$vendored_subdir" ]] && continue
    echo "$name"
  done
  if [[ -d "$dir/$vendored_subdir" ]]; then
    for name in $(folders "$dir/$vendored_subdir"); do
      echo "$vendored_subdir/$name"
    done
  fi
}

[[ -d "$canonical" ]] || problems+=("missing $canonical")

# 1. Every skill folder carries SKILL.md, and a project skill has nothing else beside it.
#    Vendored skills may carry companions; their names land in the AGENTS.md index instead.
for dir in "$canonical"/*/; do
  [[ -d "$dir" ]] || continue
  name=$(basename "$dir")
  if [[ "$name" != "$vendored_subdir" ]]; then
    [[ -f "$dir/SKILL.md" ]] || problems+=("$name: no SKILL.md")
    # Shell-quoted list so a stray file shows up as "foo.txt".
    extra=$(find "$dir" -mindepth 1 -maxdepth 1 ! -name SKILL.md -print -quit)
    [[ -z "$extra" ]] || problems+=("$name: unexpected ${extra#"$dir"}")
    continue
  fi
  [[ -f "$dir/LICENSE" ]] || problems+=("$name: vendored skills need their LICENSE")
  # The upstream README is the attribution body a MIT vendoring owes; require it intact. A
  # fingerprint would let an appended paragraph through, so the whole body is pinned: two
  # generated blocks mark its ends and the middle is hashed (upstream commit 5863806).
  [[ -f "$dir/README.md" ]] || problems+=("$name: vendored skills need their upstream README.md")
  if [[ -f "$dir/README.md" ]]; then
    body=$(sed -n '/BEGIN-UPSTREAM-README/,/END-UPSTREAM-README/p' "$dir/README.md" | sed '1d;$d')
    digest=$(printf '%s\n' "$body" | shasum -a 256 | cut -d' ' -f1)
    [[ -n "$body" && "$digest" == "$upstream_readme_sha" ]] ||
      problems+=("$name: README.md is not the upstream body unmodified")
  fi
  grep -qF 'Copyright (c) 2026 Matt Pocock' "$dir/LICENSE" 2>/dev/null ||
    problems+=("$name: LICENSE lost its upstream copyright line")
  for vendored in "$dir"/*/; do
    [[ -d "$vendored" ]] || continue
    [[ -f "$vendored/SKILL.md" ]] || problems+=("$name/$(basename "$vendored"): no SKILL.md")
    grep -qE '^name: [a-z0-9-]+$' "$vendored/SKILL.md" || problems+=("$name/$(basename "$vendored"): no frontmatter name")
  done
done

# 2. The mirror is the same tree, byte for byte.
canon_names=$(skill_names "$canonical")
mirror_names=$(skill_names "$mirror")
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

# 3. AGENTS.md indexes each skill exactly once, and nothing that does not exist - in both
#    directions: a vendored `mattpocock/<name>` row for a deleted folder fails, and every vendored
#    folder must carry its own row (step 4's load instruction is the same, one level deeper).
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
  # The loop above reads `[a-z0-9-]+`, so a prefixed `mattpocock/<name>` row is invisible to it;
  # this is the vendored half, both ways round.
  # shellcheck disable=SC2016
  vendored_listed=$(grep -oE '^\| `mattpocock/[a-z0-9-]+` \|' "$agents_file" | cut -d'`' -f2 || true)
  for listed in $vendored_listed; do
    [[ -d "$canonical/$listed" ]] || problems+=("AGENTS.md: lists $listed but .claude/skills/$listed is missing")
  done
  for name in $canon_names; do
    [[ "$name" == "$vendored_subdir/"* ]] || continue
    # shellcheck disable=SC2016
    grep -qF "| \`$name\` |" "$agents_file" ||
      problems+=("AGENTS.md: $name has a folder but no table row")
  done
fi

# 4. The single load instruction promised by AGENTS.md still works.
for name in $canon_names; do
  grep -qF "cat .claude/skills/$name/SKILL.md" "$agents_file" 2>/dev/null ||
    grep -qF 'cat .claude/skills/<name>/SKILL.md' "$agents_file" ||
    problems+=("AGENTS.md: no load instruction for $name")
done

# 5. Plan and ticket numbers: 4-digit ids, unique, and demo-run ids prefixed `demo-` so they can
#    never look like a fresh template number (see AGENTS.md for the next-number rule).
check_ids() { # label dir
  local label=$1 dir=$2 file dup
  [[ -d "$dir" ]] || {
    problems+=("missing $dir")
    return
  }
  for file in "$dir"/*.md; do
    [[ -e "$file" ]] || continue
    basename "$file" | grep -qE '^[a-z-]*[0-9]{4}' || problems+=("$label/$(basename "$file"): no 4-digit id")
  done
  dup=$(basename -a "$dir"/*.md 2>/dev/null | grep -oE '^[a-z-]*[0-9]{4}' | sort | uniq -d || true)
  for file in $dup; do problems+=("$label: duplicate id $file"); done
}
check_ids "SPEC/plans" "$project_root/SPEC/plans"
check_ids "SPEC/tickets" "$project_root/SPEC/tickets"
check_ids "SPEC/archive" "$project_root/SPEC/archive"
check_ids "SPEC/demo/plans" "$project_root/SPEC/demo/plans"
check_ids "SPEC/demo/tickets" "$project_root/SPEC/demo/tickets"
check_ids "SPEC/demo/archive" "$project_root/SPEC/demo/archive"
for file in "$project_root"/SPEC/demo/tickets/*.md "$project_root"/SPEC/demo/archive/*.md; do
  [[ -e "$file" ]] || continue
  basename "$file" | grep -qE '^demo-[0-9]{4}' || problems+=("SPEC/demo: $(basename "$file") must start with demo-")
done

if ((${#problems[@]} > 0)); then
  printf 'FAIL %s\n' "${problems[@]}" >&2
  exit 1
fi
echo "ok   skills: $(echo "$canon_names" | tr '\n' ' ')"
echo "skills ready"
