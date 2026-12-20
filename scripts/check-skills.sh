#!/usr/bin/env bash
# Validate the agent skills and the SPEC numbering. Skills live in .agents/skills, one folder per
# skill. A project skill is a flat folder holding SKILL.md and nothing else. Two vendored sources
# keep their upstream files: `mattpocock/` (a bucket of skills, with the upstream README and LICENSE
# once at bucket level) and `design-taste-frontend/` (one vendored skill, companions allowed, MIT
# LICENSE beside it). .claude/skills and .gg/skills must be symlinks to that folder, not copies.
# AGENTS.md indexes every skill exactly once. Exit 1 on any problem, listing all of them.
#   ./scripts/check-skills.sh
set -euo pipefail

project_root=$(cd "$(dirname "$0")/.." && pwd)
readonly project_root
readonly canonical="$project_root/.agents/skills"
readonly agents_file="$project_root/AGENTS.md"
problems=()

folders() { find "$1" -mindepth 1 -maxdepth 1 -type d 2>/dev/null | sort | xargs -n 1 basename 2>/dev/null || true; }

# Vendored sources. The bucket's skills are listed as `mattpocock/<name>`; the single vendored skill
# keeps its own name.
readonly vendored_bucket="mattpocock"
readonly vendored_single="design-taste-frontend"
# sha256 of the upstream README.md body between its two marker lines (commit 5863806).
readonly upstream_readme_sha="32d9469dda4e6103d952909cb83e657b7bec01bc582b6be4cec3b493f66920fd"

is_vendored() { [[ "$1" == "$vendored_bucket" || "$1" == "$vendored_single" ]]; }

# Skill names as AGENTS.md must index them: project folders flat, bucket skills prefixed.
skill_names() {
  local name
  for name in $(folders "$canonical"); do
    [[ "$name" == "$vendored_bucket" ]] && continue
    echo "$name"
  done
  for name in $(folders "$canonical/$vendored_bucket"); do
    echo "$vendored_bucket/$name"
  done
}

[[ -d "$canonical" ]] || problems+=("missing $canonical")

# 1. Project skills: SKILL.md with a matching frontmatter name, nothing else beside it.
for dir in "$canonical"/*/; do
  [[ -d "$dir" ]] || continue
  name=$(basename "$dir")
  is_vendored "$name" && continue
  [[ -f "$dir/SKILL.md" ]] || problems+=("$name: no SKILL.md")
  grep -qxF "name: $name" "$dir/SKILL.md" 2>/dev/null || problems+=("$name: frontmatter name does not match the folder")
  extra=$(find "$dir" -mindepth 1 -maxdepth 1 ! -name SKILL.md -print -quit)
  [[ -z "$extra" ]] || problems+=("$name: unexpected ${extra#"$dir"}")
done

# 2. The mattpocock bucket: upstream README unmodified, LICENSE with its copyright, each skill has
#    SKILL.md with a frontmatter name. The README body is pinned by hash; two generated blocks mark
#    its ends, so an appended paragraph cannot slip through.
bucket="$canonical/$vendored_bucket"
if [[ -d "$bucket" ]]; then
  [[ -f "$bucket/LICENSE" ]] || problems+=("$vendored_bucket: needs its LICENSE")
  grep -qF 'Copyright (c) 2026 Matt Pocock' "$bucket/LICENSE" 2>/dev/null ||
    problems+=("$vendored_bucket: LICENSE lost its upstream copyright line")
  [[ -f "$bucket/README.md" ]] || problems+=("$vendored_bucket: needs the upstream README.md")
  if [[ -f "$bucket/README.md" ]]; then
    body=$(sed -n '/BEGIN-UPSTREAM-README/,/END-UPSTREAM-README/p' "$bucket/README.md" | sed '1d;$d')
    # Linux images often ship sha256sum without the perl-based shasum.
    if command -v shasum >/dev/null 2>&1; then
      digest=$(printf '%s\n' "$body" | shasum -a 256 | cut -d' ' -f1)
    elif command -v sha256sum >/dev/null 2>&1; then
      digest=$(printf '%s\n' "$body" | sha256sum | cut -d' ' -f1)
    else
      problems+=("$vendored_bucket: needs shasum or sha256sum")
      digest=""
    fi
    [[ -n "$body" && "$digest" == "$upstream_readme_sha" ]] ||
      problems+=("$vendored_bucket: README.md is not the upstream body unmodified")
  fi
  for vendored in "$bucket"/*/; do
    [[ -d "$vendored" ]] || continue
    vname=$(basename "$vendored")
    [[ -f "$vendored/SKILL.md" ]] || problems+=("$vendored_bucket/$vname: no SKILL.md")
    grep -qE '^name: [a-z0-9-]+$' "$vendored/SKILL.md" 2>/dev/null ||
      problems+=("$vendored_bucket/$vname: no frontmatter name")
  done
else
  problems+=("missing $vendored_bucket bucket")
fi

# 3. The single vendored skill: SKILL.md with a name, MIT licence beside it.
single="$canonical/$vendored_single"
if [[ -d "$single" ]]; then
  [[ -f "$single/SKILL.md" ]] || problems+=("$vendored_single: no SKILL.md")
  grep -qE '^name: [a-z0-9-]+$' "$single/SKILL.md" 2>/dev/null || problems+=("$vendored_single: no frontmatter name")
  grep -qF 'MIT License' "$single/LICENSE" 2>/dev/null || problems+=("$vendored_single: needs its MIT LICENSE")
else
  problems+=("missing $vendored_single")
fi

# 4. The runner paths are links to the one folder, never copies.
for link in .claude/skills .gg/skills; do
  path="$project_root/$link"
  if [[ ! -L "$path" ]]; then
    problems+=("$link: must be a symlink to ../.agents/skills")
  elif [[ "$(readlink "$path")" != "../.agents/skills" ]]; then
    problems+=("$link: points to $(readlink "$path"), expected ../.agents/skills")
  fi
done

# 5. AGENTS.md indexes each skill exactly once, and nothing that does not exist.
if [[ ! -f "$agents_file" ]]; then
  problems+=("missing AGENTS.md")
else
  canon_names=$(skill_names)
  for name in $canon_names; do
    # shellcheck disable=SC2016
    count=$(grep -cF "| \`$name\` |" "$agents_file" || true)
    [[ "$count" == "1" ]] || problems+=("AGENTS.md: $name listed $count time(s), expected 1")
  done
  # Table rows look like: | `name` | use when... |; the backtick is a literal, not a command.
  # shellcheck disable=SC2016
  listed_skills=$(grep -oE '^\| `[a-z0-9/-]+` \|' "$agents_file" | cut -d'`' -f2 || true)
  for listed in $listed_skills; do
    [[ -d "$canonical/$listed" ]] || problems+=("AGENTS.md: lists $listed but .agents/skills/$listed is missing")
  done
  grep -qF 'cat .agents/skills/<name>/SKILL.md' "$agents_file" ||
    problems+=("AGENTS.md: no load instruction cat .agents/skills/<name>/SKILL.md")
fi

# 6. Plan and ticket numbers: 4-digit ids, unique, and demo-run ids prefixed `demo-` so they can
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
echo "ok   skills: $(skill_names | tr '\n' ' ')"
echo "skills ready"
