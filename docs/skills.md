# The AI skills

Each skill is a folder in `.claude/skills/`, its `SKILL.md` read by the
agent when its job comes up. Call one by name (`/review`) or let the agent
pick it. Every folder has its row here (`tests/one_job.rs`).

## Building

| Skill | When | What |
|---|---|---|
| `loco` | Writing or debugging anything Loco: controllers, models, workers, tasks, mailers, `cargo loco` | Loco's doctrine, its public API and recipes, so nothing is guessed |
| `migration` | A new or changed table or column | The migration, the SQLx cache, the queries, the tests and the docs |
| `e2e` | Running, reading or fixing the browser and app tests | `e2e/run.sh`, its lanes, the Simulators and emulators |

## Reviews and audits

Findings, nothing edited until a go; a finished task's review fixes its
own.

| Skill | When | What |
|---|---|---|
| `review` | A task is done, before its commit; or asked | A pass over the branch's diff: bugs, one-job drift, security, performance |
| `test-coverage` | What the tests cover or miss | Every part by test level, each gap a test to write or a reason it needs none |
| `security-audit` | Asked: a security audit, a white-hat check | The code, configs and deploy docs read from the attacker's side |
| `seo-audit` | Before and after a go-live or a big template change | How search engines and AI search find and read the site |
| `ux-audit` | How the site and the apps feel to use | The journeys against Nielsen's heuristics, Apple's and Material's guidance, WCAG 2.2 AA |
| `native-audit` | Before a store submission | Whether the apps are native enough for Apple's 4.2 and Google Play |

## Dependencies

Read-only: what reaches the code, and what to do about it.

| Skill | When | What |
|---|---|---|
| `deps-check` | Before a release, or asked | Every dependency's upstream bugs and advisories, through the stack skills below |
| `deps-upgrades` | Monthly | Every dependency's new releases, which are safe to take now and which wait |
| `deps-align` | After a change to a `Cargo.toml` | Crates built in two versions where our code could use one |
| `loco-deps-check` | With `deps-check` | Loco and its stack: Sea-ORM, sqlx, axum, tower, tokio, lettre |
| `leptos-deps-check` | With `deps-check` | Leptos, cargo-leptos, wasm-bindgen |
| `tauri-deps-check` | With `deps-check` | Tauri, wry, tao, its plugins and the phones' toolchain |
| `htmx-deps-check` | With `deps-check` | The vendored htmx and its extensions |
| `alpine-deps-check` | With `deps-check` | The vendored Alpine CSP build and its plugins |

## The maintainer's own

Written for the maintainer's Macs and projects; kept as examples.

| Skill | When | What |
|---|---|---|
| `tools` | Asked | Every build and test tool on the Macs and the servers against its latest release |
| `offsites` | `/offsites <project>` | This repo's deploys, backups and monitoring beside another project's |
| `utilities` | `/utilities <project>` | This repo's tests, guards and scripts beside another project's |
