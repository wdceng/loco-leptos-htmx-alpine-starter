---
name: utilities
description: Use when the maintainer writes /utilities <project> in a project's session. Compares this repo's utilities with another project's - what every module draws on while it is built and tested, owned by none (the browser tests, the scan, the skill lists, the guards, the test and tools docs, CI and its logs, the checks' commands) - a row a kind, here, there, the gap and which side needs it. Comparing only: it runs no check in either repo. Read-only. The servers' and stores' docs are /offsites'.
---

# Utilities

The words, from oil and gas (the maintainer's naming, 2026-12-02):

| Word | Means | Whose |
|---|---|---|
| Process units | each module, the product a visitor sees | the project's own tasks |
| Shared standards | the shared crates every module is built from | neither skill |
| **Utilities** | what every module draws on while it is built and tested, owned by none | this skill |
| Offsites | what is outside the code, gets the product out and keeps it safe | `/offsites` |

**One job: compare two projects** (the maintainer's call, 2026-12-02). It runs no check, no skill, no build, no lane in either repo: the checks themselves are the other skills' (`/deps-check`, `/deps-upgrades`, `/deps-align`, `/security-audit`, `/test-coverage`, `/tools`, `/disk`), each called on its own.

Read-only: nothing in either repo edited. Findings become tasks in this repo's `docs/epics.md` on the maintainer's go, never before.

## The call

`/utilities <project>`: this repo, the session's own folder, against `<project>`.

- **The name** is matched against the folders beside this repo, whole name first, then a part of one (`starter` is `loco-leptos-islands-starter`). One match is used; several, or none, is one question. A copy of a repo is never a match (a checkout or worktree of the same repo: `<project>-ci`, a run's own checkout, a folder whose `.git` is a file).
- **No name:** one question, which project.

## The lists first

Read `.claude/utilities.md` in both repos: the kinds that do not apply, with the reason, and each difference that is the maintainer's call (dated), never reported as a gap. A repo with no list: say so, compare anyway, and propose one at the end (a new project copies the starter's).

## What is compared

A row a kind, each read from both trees, the files, scripts, docs and logs alone:

| Kind | Read from |
|---|---|
| The skill lists | `.claude/*.md` (`deps`, `review`, `security`, `seo`, `native`, `ux`, `coverage`, `tools`, `utilities`, `offsites`), the project's own skills in `.claude/skills/` |
| The browser tests | `e2e/`: the lane script, its bars and lanes (its `case`), the full run's script, `vendor/`, the apps' lanes |
| The scan | `security/`: the script, ZAP's plan or rules, Nuclei's config, signed in or not, attacking or passive |
| The guards | the guard file (`tests/one_job.rs`), its test count; the other guard files (`templates.rs`, `scripts.rs`, `skills.rs`, `tests/js/`) |
| The test docs | `docs/testing.md`'s headings: the results log, advisories, the scan, CI, the manual checks |
| The tools' docs | `docs/prerequisites.md`'s headings: browsers and devices, the scan, Update |
| CI | the test machine's repo (`Developer/<project>-ci`), the results log, the advisories' line, named in `CLAUDE.md` or `CLAUDE.local.md` |
| The checks' commands | `package.json`'s scripts (`lint`, `test`, `format:check`), `.config/nextest.toml` |
| The work's record | `docs/epics.md` |

- **A gap:** a kind one side has and the other lacks, or has in an older shape (ZAP's baseline beside a signed-in plan, a bar named `all` beside `high`). Its row says which side needs it and why, one line.
- **Not a gap:** a difference either list records as the maintainer's call, or one the projects' own sizes explain (a project with no app has no app lanes), said so in the row.
- **Who acts:** what this repo needs becomes its tasks on the go. What the other needs is handed to its session as one message (`SendMessage` where it runs, else a line for the maintainer to paste there): each session edits only its own repo.

## Report

Short: tables, no essays.

| No | Kind | Stage | Here | There | Gap | Who needs it |
|---|---|---|---|---|---|---|

- **Stage**, the maintainer's stages: Analysing (reading), Planning (a gap, waiting for the go to become a task), Merged (no gap).

**Verdict,** one line, with the count of gaps each side: 🟢 **in line** (no gap), 🟡 **gaps to plan**, 🔴 **act now** (a gap that leaves this repo's shipped code untested or unscanned where the other's is). Then one question: "go all", "go 1, 3" or "skip".

## The list's shape

`.claude/utilities.md`, in the project's git, short: `## Not here` (a kind that does not apply, with its reason), `## Decided differences` (each dated call that sets this project apart from another).
