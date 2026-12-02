---
name: utilities
description: Use when the maintainer asks for /utilities (weekly, with the upgrades, on the maintainer's call), or /utilities <project> in another project's session. What every module draws on while it is built and tested, owned by none - the browser tests, the security layers and scan, the advisories and upgrades, CI and the results log, the tools, the disk - gathered from the skills that already check each (/security-audit, /test-coverage, /deps-check, /deps-upgrades, /deps-align, /tools, /disk) into one status table and one verdict line. With a project's name, this repo's utilities compared with that project's, a row a check, here, there, the gap and who needs it. Read-only. The servers and the stores are /offsites'.
---

# Utilities

The words, from oil and gas (the maintainer's naming, 2026-12-02):

| Word | Means | Whose |
|---|---|---|
| Process units | each module, the product a visitor sees | the project's own tasks |
| Shared standards | the shared crates every module is built from | neither skill |
| **Utilities** | what every module draws on while it is built and tested, owned by none | this skill |
| Offsites | what is outside the code, gets the product out and keeps it safe | `/offsites` |

Read-only: nothing in either repo edited, nothing installed or deleted; the one write is the run's lines in the list's utilities log (below). Findings become tasks in the project's `docs/epics.md` on the maintainer's go, never before.

## The two calls

| Call | Does |
|---|---|
| `/utilities` | this repo's checks, run by the skills that own them, one table |
| `/utilities <project>` | this repo against that project's, read from its files, one table |

- **The name** is matched against the folders beside this repo, whole name first, then a part of one (`starter` is `loco-leptos-islands-starter`). One match is used; several, or none, is one question. A copy of a repo is never a match (a checkout or worktree of the same repo: `<project>-ci`, a run's own checkout, a folder whose `.git` is a file).
- **This repo** is the session's own, the folder it was called from.

## The project's list first

Read `.claude/utilities.md` in the repo's root: which checks apply and which do not with the reason, where each result is kept (the results log, the scan's reports, the utilities log), and every difference from another project that is the maintainer's call (dated), never reported as a gap. No list: say so, run anyway, and propose one at the end (a new project copies the starter's).

## /utilities: this repo

One job, one implementation: each check is the skill that owns it, run as that skill says, its own rules kept (its limits on when it runs, its testing period, its machines). This skill never redoes their work; it runs them and gathers their verdicts.

| No | Check | Skill | Scope | Note |
|---|---|---|---|---|
| 1 | Advisories and upstream bugs | `/deps-check` | the repo | |
| 2 | Upgrades | `/deps-upgrades` | the repo | |
| 3 | Crates not aligned | `/deps-align` | the repo | seconds |
| 4 | Security | `/security-audit` | the repo | heavy |
| 5 | Test coverage | `/test-coverage` | the repo | heavy; this call is the maintainer's word for its default run; its own rows 5 and 6 (the lanes' run) wait outside a testing period, its row 13's floors' builds and row 15's mutants for a word of their own, as that skill says |
| 6 | Tools | `/tools` | the machines, every project | once a run, never once a project |
| 7 | Disk | `/disk` | the machines | once a run |
| 8 | The scan | read, not run | the repo | its last run from the list's results log: the date, the hash, its exit and High findings |
| 9 | The browser tests | read, not run | the repo | the last full bars from the results log: the date, the hash, the real failures and the flaky ones; a full bar runs only on the maintainer's call (the maintainer's rules, the checks by step) |
| 10 | The suite and its advisories | read, not run | the repo | the suite's line and the advisories' line for `main`: the newest commit in `git log main` with a line (a `--no-ff` merge has none of its own; its branch's last commit does), the commits after it changing only docs or the test scripts, which carry it over |

- **Order:** 3, 1, 2, then 6 and 7, then 4 and 5, the cheap first; 8 to 10 read meanwhile. With ultracode on, one flat workflow split by each skill's own parts, since a workflow's agent cannot start agents of its own: `/test-coverage` one agent a level, `/security-audit` one an area with its skeptics, `/deps-check` one a stack or tier, the cheap skills one agent each. With it off, one skill a turn, in that order, the table growing.
- **Cargo:** the skills' agents run no cargo command; the session runs the cargo steps each skill names (`cargo audit`, `cargo metadata`, `cargo outdated`, `cargo loco routes`).
- **Reading each verdict:** each skill's own report keeps its shape; the row takes its verdict line, or works one out where the skill has none:

  | Skill | 🔴 act now | 🟡 when convenient | 🟢 |
  |---|---|---|---|
  | `/deps-check` | an "act now" | an "avoid", "upgrade" or "unknown" | "wait" and "nothing" only |
  | `/deps-upgrades` | a 🔒, or a yanked release in a lock | a ✅ safe | no 🔒 and no ✅ (only ⏳, ⚠️, 📌, ❌), or "all in line" |
  | `/deps-align` | its 🔴 | its 🟡 | its 🟢 |
  | `/security-audit` | a High confirmed | a Medium, or a High plausible | Low and Info only |
  | `/test-coverage` | its 🔴 | its 🟡 | its 🟢 |
  | `/tools` | its 🔴 | its 🟡 | its 🟢 |
  | `/disk` | past 90% used, or the test machine under about 200 GB free | a ✅ delete over 10 GB | neither |
  | the scan | a High, or a run red | a Medium, or no run in two weeks | green, a run within two weeks |
  | the bars | a real failure not fixed | a flaky test not fixed, or no full run in two weeks | green |
  | the suite | red for `main` (row 10) | no line for `main` | green for `main` |
  | the advisories | red for `main` | no line for `main` | green for `main` |

- **Kept:** each run's rows in the list's own utilities log, never the results log (its lines are green or red alone): `<date time> <hash> <check> <mark> <verdict>`, so the next run shows each check's last date; a project with no such log names one in its list.

## /utilities <project>: two repos

The other repo is read only: its files, scripts, docs and logs. Nothing runs there, no skill, no build, no lane.

Compared, a row a kind, each read from both trees:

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
| The work's record | `docs/epics.md`, the parallel deploy docs (their set only; their sections are `/offsites'`) |

- **A gap:** a kind one side has and the other lacks, or has in an older shape (ZAP's baseline beside a signed-in plan, a bar named `all` beside `high`). Its row says which side needs it and why, one line.
- **Not a gap:** a difference either list records as the maintainer's call, or one the projects' own sizes explain (a project with no app has no app lanes), said so in the row.
- **Who acts:** what this repo needs becomes its tasks on the go. What the other needs is handed to its session as one message (`SendMessage` to it where it runs, else a line for the maintainer to paste there): each session edits only its own repo.

## Report

Short: tables, no essays.

**1. Status,** one row a check (or a kind, comparing):

| No | Check | Stage | Last run | Result | Mark | Next |
|---|---|---|---|---|---|---|

- **Stage**, the maintainer's stages: Analysing (running), Waiting (on a testing period, a busy machine, the maintainer's word), Planning (findings, waiting for the go to become tasks), Merged (nothing to do).
- **Result:** the skill's own verdict in its words and counts, one line; comparing, "here | there | gap".
- **Mark:** 🔴, 🟡 or 🟢, by the table above.
- **Next:** the task it would become, or the date it is due again.

**2. Each skill's own report** follows, as that skill writes it, only where its mark is not 🟢.

**Verdict,** one line, with the count of each mark:

- 🟢 **all in line:** nothing to do until next week.
- 🟡 **when convenient:** findings to plan, none urgent.
- 🔴 **act now:** any row 🔴.

Then one question: "go all", "go 1, 3" or "skip". Nothing is edited before the go; after it, each finding becomes a task in `docs/epics.md` on its own branch, as the project's rules say.

## The list's shape

`.claude/utilities.md`, in the project's git, short: `## Checks` (each check that applies, where its result is kept; one that does not, with its reason; the utilities log's path), `## Decided differences` (each dated call that sets this project apart from another). The last run is the utilities log's, never the list's.
