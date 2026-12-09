# OxIsle

**Rust, with a few islands.** A full-stack starter made for coding agents.

[![License: MIT or Apache-2.0](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue)](#license)
[![Rust 1.100+](https://img.shields.io/badge/rust-1.100%2B-orange)](docs/prerequisites.md)
[![Platforms: web, iOS, Android, Windows, macOS, Linux](https://img.shields.io/badge/platforms-web%20%7C%20iOS%20%7C%20Android%20%7C%20Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)](docs/development.md#the-app)

## About OxIsle

OxIsle is a starter for web apps written in Rust from the database to the
browser, and the same site as an app for iPhone, iPad, Android, Windows,
macOS and Linux. It is a hypermedia-driven application (HDA), a boosted
MPA: the server draws every page whole, htmx moves between them and swaps
their region in place, so the site has the feel of an SPA; Alpine keeps
small state in the browser, and Leptos islands do only what neither can.

- [Loco](https://loco.rs), Rails for Rust: routing, accounts, mail, jobs and migrations.
- [Leptos](https://leptos.dev) pages rendered on the server, a few islands in WASM.
- [htmx](https://htmx.org) and [Alpine's CSP build](https://alpinejs.dev) as attributes: no script to write.
- SQLite queries checked against the schema at compile time ([SQLx](https://github.com/launchbadge/sqlx)).
- [Security](docs/security.md): a CSP with a nonce per page, cross-site posts refused, rate limits.
- [The apps](docs/development.md#the-app) on six platforms, with [Tauri 2](https://tauri.app).
- [Tests](docs/testing.md) at every level, the browser's on the oldest supported versions up to the betas.
- [Deploys](docs/production.md): one binary behind Caddy and Cloudflare.

## Why OxIsle

An agent writes fast but guesses. Rust's compiler answers every guess
before anything runs: the queries against the schema, the server, the
pages and the islands, one compiler from the database to the browser and
the app. The tests and the rules check what it can't. As little
JavaScript as possible, and none in the business logic, so nothing slips
past that loop: htmx and Alpine's CSP build as attributes, and two small
helpers typed with JSDoc and checked by TypeScript, under a CSP that runs
no other script. No Node in the build, only in the checks.

Agents read [CLAUDE.md](CLAUDE.md) first: its rules apply to every
change. [AGENTS.md](AGENTS.md) and `.claude/skills/` carry Loco's API and
the project's workflows. Built first in a larger app on the same stack,
with Claude Code, steered and committed by a person.

## Run it in five minutes

You need Rust (https://rustup.rs) and a C toolchain
([prerequisites](docs/prerequisites.md)). Then, in the project folder,
let Rust compile for the browser:

```sh
rustup target add wasm32-unknown-unknown
```

Install the build tool:

```sh
cargo install --locked cargo-leptos --version 0.3.12
```

Build and run on http://localhost:5150:

```sh
cargo leptos watch --split -- start
```

**Sign-up and reset mails go to localhost:1025.** Run Mailpit there, or
set `stub: true` under `mailer:` in `config/development.yaml`.

## Learning OxIsle

| Read | For |
|---|---|
| [prerequisites.md](docs/prerequisites.md) | Every tool, required and optional |
| [development.md](docs/development.md) | Commands, where things are, the apps |
| [architecture.md](docs/architecture.md) | Why it's built this way |
| [one-job.md](docs/one-job.md) | Every job's one component, constant or helper: read before adding one |
| [security.md](docs/security.md) | The CSP, cross-site posts, rate limits, sessions |
| [testing.md](docs/testing.md) | The tests and how to run them |
| [production.md](docs/production.md) | Deploying. Before you go live: the firewall and the origin key |
| [decisions.md](docs/decisions.md), [tried-and-dropped.md](docs/tried-and-dropped.md) | Every choice, dated, with its reason; and what failed |
| [skills.md](docs/skills.md) | The AI skills, and when each is used |

## Security Vulnerabilities

Report them privately, as [SECURITY.md](SECURITY.md) says.

## License

MIT or Apache-2.0, your choice: `LICENSE-MIT`, `LICENSE-APACHE`.
