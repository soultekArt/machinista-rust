# 0139 - Repository split notes in the app

Status: done
Phase: implement
Blocked by: none
Blocks: none
Plan: `SPEC/plans/0138-mvp-audio-project.md`
Prototype: none
Comments: none

## Scope

Make the two-repository split explicit in the app-owned documents. This ticket changes no code and
no template-owned file.

- `CONTEXT.md`: name the app repository and the template repository, the `origin`/`template`
  remotes, the public/independent status, and the rule that application changes use the app's run
  branch/PR while template changes (skills, `AGENTS.md`, `SPEC/WORKFLOW.md`, `scripts/`, the
  `crates/web`/`crates/shared` harness) use a branch/PR in the template repository. Mention the
  template `init-app` task (PR #6) and the merged Milestone 0 PR #1 (`c1ae0fa`).
- `README.md`: same split in the human-facing quick start and "Where things live"; fix the clone
  command if it still names the template.
- Do not edit `AGENTS.md`, `SPEC/WORKFLOW.md`, `SPEC/NUMBERING.md`, `.agents/skills/` or the review
  harness in this run: those are template-owned and arrive through a template change.

## Acceptance tests

- `CONTEXT.md` and `README.md` name both URLs and state which kind of change goes to which
  repository.
- `git remote -v` in the app shows `origin` = `soultekArt/machinista-rust` and
  `template` = `BobProf-Coften/web-app-rust`.
- `git diff --name-only` for the ticket touches only app-owned docs.
- `./scripts/check-skills.sh` exits 0.

## Outcome

Updated `CONTEXT.md` and `README.md`: the app repository is `origin`
(`https://github.com/soultekArt/machinista-rust`), the template is the `template` remote
(`https://github.com/BobProf-Coften/web-app-rust`), application and template changes have separate
branches/PRs, and the template `init-app` task is PR #6 there. No template-owned file changed;
`./scripts/check-skills.sh` exits 0.
