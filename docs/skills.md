# The AI skills

Each skill is a folder in `.claude/skills/`, its `SKILL.md` read by the
agent when its job comes up. Call one by name (`/review`) or let the agent
pick it. Every folder has its row here (`tests/one_job.rs`). The list
column names the project's own list the skill reads first
(`.claude/<list>.md`), a new project's to rewrite; — for none.

## Keeping the copies in step

Most skills here are copies of the maintainer's own, made generic.

- **A change to the maintainer's skill** is copied in here, made generic,
  in the next skills pass.
- **A gain made in a copy** that any project could use is sent back to the
  maintainer's skill, never kept here alone.
- **What is this project's own** stays in its list, never in the skill.

## Building

| Skill | When | What | List |
|---|---|---|---|
| `loco` | Writing or debugging anything Loco: controllers, models, workers, tasks, mailers, `cargo loco` | Loco's doctrine, its public API and recipes, so nothing is guessed | — |
| `migration` | A new or changed table or column | The migration, the SQLx cache, the queries, the tests and the docs | — |
| `e2e` | Running, reading or fixing the browser and app tests | A lane run by hash, `e2e/run.sh`, its lanes, the Simulators and emulators | — |

## Reviews and audits

Findings, nothing edited until a go; a finished task's review fixes its
own.

| Skill | When | What | List |
|---|---|---|---|
| `review` | A task is done, before its commit; or asked | A pass over the branch's diff: bugs, one-job drift, security, performance | `review.md` |
| `test-coverage` | What the tests cover or miss | Every part by test level, each gap a test to write or a reason it needs none | `coverage.md` |
| `security-audit` | Asked: a security audit, a white-hat check | The code, configs and deploy docs read from the attacker's side | `security.md` |
| `seo-audit` | Before and after a go-live or a big template change | How search engines and AI search find and read the site | `seo.md` |
| `ux-audit` | How the site and the apps feel to use | The journeys against Nielsen's heuristics, Apple's and Material's guidance, WCAG 2.2 AA | `ux.md` |
| `native-audit` | Before a store submission | Whether the apps are native enough for Apple's 4.2 and Google Play | `native.md` |

## Dependencies

Read-only: what reaches the code, and what to do about it.

| Skill | When | What | List |
|---|---|---|---|
| `deps-check` | Before a release, or asked | Every dependency's upstream bugs and advisories, through the stack skills below | `deps.md` |
| `deps-upgrades` | Monthly | Every dependency's new releases, which are safe to take now and which wait | `deps.md` |
| `deps-align` | After a change to a `Cargo.toml` | Crates built in two versions where our code could use one | — |
| `loco-deps-check` | With `deps-check` | Loco and its stack: Sea-ORM, sqlx, axum, tower, tokio, lettre | `deps.md` |
| `leptos-deps-check` | With `deps-check` | Leptos, cargo-leptos, wasm-bindgen | `deps.md` |
| `tauri-deps-check` | With `deps-check` | Tauri, wry, tao, its plugins and the phones' toolchain | `deps.md` |
| `htmx-deps-check` | With `deps-check` | The vendored htmx and its extensions | `deps.md` |
| `alpine-deps-check` | With `deps-check` | The vendored Alpine CSP build and its plugins | `deps.md` |

## The maintainer's own

Written for the maintainer's Macs and projects; kept as examples. The two
marked "not copied" stay the maintainer's alone, no folder here.

| Skill | When | What | List |
|---|---|---|---|
| `tools` | Asked | Every build and test tool on the Macs and the servers against its latest release | `tools.md` |
| `offsites` | `/offsites <project>` | This repo's deploys, backups and monitoring beside another project's | `offsites.md` |
| `utilities` | `/utilities <project>` | This repo's tests, guards and scripts beside another project's | `utilities.md` |
| `disk` | Asked | Every project's build folders and the Macs' caches, measured, and one line that frees them | not copied |
| `alignment` | `/alignment [area]` | The maintainer's projects compared at once, item by item, each gap a task for its project | not copied |
