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

- **The name** is matched against the folders beside this repo, whole name first, then a part of one (`ox` is `oxisle`). One match is used; several, or none, is one question. A copy of a repo is never a match (a checkout or worktree of the same repo: `<project>-ci`, a run's own checkout, a folder whose `.git` is a file).
- **No name:** one question, which project.

## The lists first

Read `.claude/utilities.md` in both repos: the kinds that do not apply, with the reason, and each difference that is the maintainer's call (dated), never reported as a gap. A repo with no list: say so, compare anyway, and propose one at the end (a new project copies the starter's).

## Each project's parts first

Before any row, what each project is, read from its tree, a small table of the two side by side:

| Part | Found by |
|---|---|
| Rust code | a `Cargo.toml` |
| Web pages | views or templates a browser opens (`src/views/`) |
| A public site | a deploy doc with a live host (`docs/production.md`, `staging.md`) |
| A sign-in | an account's or a session's routes |
| Hand-written JS | `package.json`, a `.js` outside `vendor/` |
| An iPhone app, an Android app | `src-tauri/gen/apple/`, `src-tauri/gen/android/` |
| A test machine | its repo or results log named in `CLAUDE.md` or `CLAUDE.local.md` |

## What is compared

A row a kind, each read from both trees, the files, scripts, docs and logs alone. **A kind is compared only where both projects have its part**; where one lacks it, its row is one line, "not compared: <project> has no <part>", never a suggestion either way.

| Kind | Part it needs | Read from |
|---|---|---|
| The skill lists | — | `.claude/*.md` (`deps`, `review`, `security`, `seo`, `native`, `ux`, `coverage`, `tools`, `utilities`, `offsites`), the project's own skills in `.claude/skills/`; a list whose skill's subject the other lacks (`native` without an app, `seo` without a public site) not compared |
| The browser tests | web pages | `e2e/`: the lane script, its bars and lanes (its `case`), the full run's script, `vendor/`; the apps' lanes only where both have that app |
| The scan | web pages | `security/`: the script, ZAP's plan or rules, Nuclei's config, run against a throwaway site of its own, never a server; signed in only where both have a sign-in |
| The guards | Rust code | the guard file (`tests/one_job.rs`), its test count; the other guard files (`templates.rs` with web pages, `scripts.rs`, `skills.rs`, `tests/js/` with hand-written JS) |
| The test docs | — | `docs/testing.md`'s headings: the results log, advisories, CI, the manual checks; the scan's and the browser tests' headings by their parts |
| The tools' docs | — | `docs/prerequisites.md`'s headings: Update; browsers and devices with web pages, the scan's tools with web pages |
| CI | a test machine | the test machine's repo (`Developer/<project>-ci`), the results log, the advisories' line |
| The checks' commands | Rust code; hand-written JS | `.config/nextest.toml`; `package.json`'s scripts (`lint`, `test`, `format:check`) |
| The work's record | — | `docs/epics.md` |

- **A gap:** for a part both have, something one side does and the other does not, or does in an older shape (ZAP's baseline beside a signed-in plan, a bar named `all` beside `high`). Its row says which side needs it and why, one line.
- **Not a gap:** a kind whose part one side lacks; a difference either list records as the maintainer's call, said so in the row.
- **Who acts:** what this repo needs becomes its tasks on the go. What the other needs is handed to its session as one message (`SendMessage` where it runs, else a line for the maintainer to paste there): each session edits only its own repo.

## Report

Short: tables, no essays. First the parts table (`Part | here | there`), then the rows, those not compared last.

| No | Kind | Stage | Here | There | Gap | Who needs it |
|---|---|---|---|---|---|---|

- **Stage**, the maintainer's stages: Analysing (reading), Planning (a gap, waiting for the go to become a task), Merged (no gap).

**Verdict,** one line, with the count of gaps each side: 🟢 **in line** (no gap), 🟡 **gaps to plan**, 🔴 **act now** (a gap that leaves this repo's shipped code untested or unscanned where the other's is). Then one question: "go all", "go 1, 3" or "skip".

## The list's shape

`.claude/utilities.md`, in the project's git, short: `## Not here` (a kind that does not apply, with its reason), `## Decided differences` (each dated call that sets this project apart from another).
