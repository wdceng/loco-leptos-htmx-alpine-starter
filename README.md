# Loco Leptos htmx Alpine Starter

**Loco, Rails for Rust, on the back end. Leptos, htmx and Alpine on the front.**

[![License: MIT or Apache-2.0](https://img.shields.io/badge/license-MIT%20or%20Apache--2.0-blue)](#license)
[![Rust 1.94+](https://img.shields.io/badge/rust-1.94%2B-orange)](docs/prerequisites.md)
[![Loco 1.3](https://img.shields.io/badge/loco-1.3-green)](https://loco.rs)
[![Leptos 0.9 islands](https://img.shields.io/badge/leptos-0.9%20islands-red)](https://leptos.dev)
[![htmx 4](https://img.shields.io/badge/htmx-4-blue)](https://htmx.org)
[![Alpine 3 CSP](https://img.shields.io/badge/alpine-3%20CSP-teal)](https://alpinejs.dev)
[![Tailwind v4](https://img.shields.io/badge/tailwind-v4-38bdf8)](https://tailwindcss.com)
[![Tauri 2](https://img.shields.io/badge/tauri-2-ffc131)](https://tauri.app)
[![Platforms: web, iOS, Android, Windows, macOS, Linux](https://img.shields.io/badge/platforms-web%20%7C%20iOS%20%7C%20Android%20%7C%20Windows%20%7C%20macOS%20%7C%20Linux-lightgrey)](#platforms)

## Introduction

A hypermedia-driven application (HDA), a boosted MPA: the server draws
every page whole, htmx moves between them and swaps parts of them in
place, so the site feels like one app; Alpine keeps small state in the
browser, and Leptos islands do only what neither can (the maintainer's
call, 2026-12-07). Also as an app for iPhone, iPad, Android, Windows,
macOS and Linux. Made to be built with AI.

Leptos in place of Loco's templates: pages rendered on the server, islands
in WASM, htmx and Alpine on top as attributes in the Leptos views: no
template files, no script files to write, the two that ship are plumbing.
Every page works without htmx, and a page loads only the islands it uses.

AI agents: read `CLAUDE.md` first; its rules apply to every change.

## Motivation

An agent writes fast but guesses; the Rust compiler answers every guess
before anything runs: the queries against the schema, the server, the
pages and the islands, one compiler from the database to the browser and
the app. What the compiler can't check, the
tests and the rules in `CLAUDE.md` do. As little JavaScript as possible,
and none in the business logic, so nothing slips past that loop. No Node
in the build.
Built first in a larger app on the same stack, with Claude Code, steered
and committed by a person.

## Platforms

| Platform | What you get |
|---|---|
| Web | The site; tested in Chrome, Edge, Firefox and Safari, and in Chrome 114 and Firefox 128 |
| iPhone, iPad | The Simulator; a real device; the App Store build |
| Android | The emulator or a phone on USB; the Play Store bundle |
| Windows | An `.exe`, built from the Mac |
| macOS | A `.app`, nothing to install |
| Linux | An AppImage, built from the Mac in Docker; Ubuntu 22.04, Debian 12 and newer |

The apps are Tauri 2. Native features come as Tauri plugins.

On an iPhone or iPad Simulator:

```sh
cargo tauri ios dev
```

On the Android emulator, or a phone on USB:

```sh
cargo tauri android dev
```

The Windows `.exe`, built from the Mac:

```sh
export PATH="/opt/homebrew/opt/llvm/bin:$PATH" && cargo tauri build --no-bundle --runner cargo-xwin --target x86_64-pc-windows-msvc
```

The Mac's `.app`:

```sh
cargo tauri build --bundles app
```

The Linux AppImage, in Docker:

```sh
src-tauri/linux.sh
```

## Built from

| Part | From | Version |
|---|---|---|
| Server, database, accounts, e-mail, jobs | Loco's Rest API starter | Loco 1.3.1 (SQLite only), Sea-ORM 2.0.4 |
| Pages, rendered on the server | Leptos in islands mode | 0.9.0-rc1, its release candidate |
| Moves between pages, without a reload | htmx 4 | 4.0.2, its preload and alpine-compat extensions 4.0.2 |
| Small page state, like a menu | Alpine, its CSP build | 3.17.5 |
| Styling | Tailwind v4, its default look | v4, the one cargo-leptos downloads, unpinned |
| The app's own queries | SQLx `query!`, checked at compile time | 0.9.1 |
| The app on desktops and phones | Tauri 2 | 2.12.7 |
| The build | cargo-leptos | 0.3.12 or newer |
| The language | Rust | 1.94 or newer |

## What the template adds

- **Security:** headers, a CSP with a nonce per page, cross-site posts
  refused, rate limits, `security.txt` ([docs/security.md](docs/security.md)).
- **Accounts:** sign-in pages on cookie sessions, sign-up, a forgotten
  password, email verification; Loco's JWT API left unmounted.
- **Pages:** favicons, web manifest, 404, 429 and error pages,
  `robots.txt`, `llms.txt`.
- **Phones:** edge to edge, 44px tap targets, Reduce Motion.
- **Mail:** the HTML part in Leptos, compile-checked.
- **The app:** Tauri 2 on six platforms (`src-tauri/`).
- **Environments:** development, test, dev-server, staging, production.
- **Deploys:** a bare binary behind Caddy and Cloudflare, hardened units,
  three servers' docs ([docs/production.md](docs/production.md)).
- **Checks:** SQL, pages, mail and file links at compile time; config
  tests; browser tests.
- **One rule for the front:** htmx for what needs the server, Alpine for
  small page state, an island only for what neither can;
  `tests/one_job.rs` guards it.

## Where things are

| To change | Look in |
|---|---|
| A page | `src/views/` |
| Something interactive (an island) | `src/islands.rs` |
| A URL | `src/controllers/` |
| The database | `migration/`, then refresh the query cache (`docs/development.md`) |
| A query | `sqlx::query!` on `sql::pool(&ctx)` (`src/sql.rs`) |
| Loco's users model | `src/models/` |
| The e-mails | HTML: `src/views/mail.rs`. Subject and text: `src/mailers/auth.rs` |
| Styling | Tailwind classes in the views; app-wide in `style/tailwind.css` |
| A static file | `public/` |
| Settings per environment | `config/*.yaml` |
| The app on desktops and phones | `src-tauri/` |

Adding a page or an island: `docs/development.md`, "Add a page or an
island".

## Run it in five minutes

You need Rust (https://rustup.rs). Then, in the project folder, three
steps.

Let Rust compile for the browser:

```sh
rustup target add wasm32-unknown-unknown
```

Install the build tool:

```sh
cargo install --locked cargo-leptos --version 0.3.12
```

Build the server, the WASM and Tailwind, and run on http://localhost:5150:

```sh
cargo leptos watch --split -- start
```

## Tests

Once, the Node packages the Alpine test reads (Node 24+,
`docs/prerequisites.md`):

```sh
npm ci
```

All, the usual way: faster than `cargo test`, the same tests:

```sh
time cargo nextest run
```

Those whose name holds a word:

```sh
cargo nextest run reset
```

All, the plain way:

```sh
cargo test
```

All, with each file's coverage:

```sh
cargo llvm-cov nextest --summary-only
```

The known advisories, in the three Rust locks and npm's:

```sh
cargo audit -q && cargo audit -q --file src-tauri/Cargo.lock && cargo audit -q --file e2e/Cargo.lock && npm audit
```

A security scan of a throwaway site: ZAP signed in and attacking, Nuclei
and our own forged cross-site posts, in Docker, about 45 minutes ([security/README.md](security/README.md)):

```sh
security/scan.sh
```

The browser tests: four desktop browsers, three Simulators, two emulators:

```sh
e2e/run.sh high
```

The same on the oldest versions supported, the low bar:

```sh
e2e/run.sh low
```

The same on the browsers' next releases:

```sh
e2e/run.sh beta
```

Pictures of the app on each phone, tablet and this Mac, against the dev loop:

```sh
src-tauri/screens.sh
```

What each covers, and what the browser tests need:
[docs/testing.md](docs/testing.md).

## Before you deploy

- **Keep the [firewall](docs/production.md#firewall-once-per-server) and
  the [origin key](docs/production.md#the-origin-key-once-per-server).**
  The rate limiter trusts Cloudflare's `CF-Connecting-IP`: without them,
  anyone can pick their own bucket.
- **No Cloudflare?** [Switch the limiter to `X-Forwarded-For`](docs/production.md#without-cloudflare).

## Fixed upstream

Bugs upstream that this works around, and the workaround used here until
the fix is released. `tools/upstream.sh` asks GitHub whether it is; how
to undo each workaround is under "Way back" in `docs/decisions.md`. Fixed
and gone with Leptos 0.9 and cargo-leptos 0.3.12: the split build's stale
names (cargo-leptos #690, wasm-split #79), islands kept after htmx swapped
them out (Leptos #4952), and the islands loader waiting for idle time
forever (Leptos #4959).

| Problem | Reported | Upstream fix | Here | Goes when |
|---|---|---|---|---|
| Leptos 0.9: a timer helper's callback kept by the root owner, which lives as long as the tab in islands mode | Not reported yet | None | No island calls Leptos's timer helpers: a job makes its callback once (`Job`, `src/islands.rs`), a test refuses the helpers | A Leptos release that frees such a callback |
| Leptos 0.9: a lazy island whose chunk fails to load hangs the islands script, every island after it asleep | [#5024](https://github.com/leptos-rs/leptos/issues/5024) | Open | `leptos` and `leptos_macro` patched from `vendor/` (`Cargo.toml`, `[patch.crates-io]`) | A Leptos release with the fix |
| htmx: Chrome 150 to 156 drops the comments Leptos hydrates by | [#4147](https://github.com/bigskysoftware/htmx/issues/4147) | Chrome 157 | `public/js/htmx-islands.js` removes `parseHTMLUnsafe`, so htmx parses with DOMParser | **Stays** while Chrome 150 to 156 are above the low bar |
| htmx 4.0.1: every swap fails in Chrome 124 to 145, from its own fix for the row above ([#4150](https://github.com/bigskysoftware/htmx/pull/4150)) | [#4182](https://github.com/bigskysoftware/htmx/issues/4182) | htmx 4.0.2, taken 2026-12-01 | The same line: with `parseHTMLUnsafe` gone, htmx never makes the call | Goes with the row above, once Chrome 156 is below the low bar |
| htmx 4: an extension loaded with `defer` can miss the first page, so its links don't preload (seen in Chrome 114) | [#4170](https://github.com/bigskysoftware/htmx/issues/4170) | Closed: `defer` is outside htmx's documented way | htmx and its extensions as plain tags, as its docs show | Stays: it's the documented way |

## Docs

| Read | For |
|---|---|
| [development.md](docs/development.md) | Commands, environments, builds, gotchas |
| [testing.md](docs/testing.md) | What the tests cover, security checks by hand |
| [dev-server.md](docs/dev-server.md), [staging.md](docs/staging.md), [production.md](docs/production.md) | Deploying to a Linux server. Read production.md first: Caddy, Cloudflare, firewall, mail |
| [architecture.md](docs/architecture.md) | Why it's built this way |
| [security.md](docs/security.md) | What it defends against, the reviews, the accepted risks |
| [decisions.md](docs/decisions.md) | Every choice, dated, with its reason |
| [prerequisites.md](docs/prerequisites.md) | Every tool |
| [push.md](docs/push.md) | Adding web push later, and the mistakes to skip |
| [CLAUDE.md](CLAUDE.md), [AGENTS.md](AGENTS.md), `.claude/skills/loco/` | For AI coding agents |

## License

MIT or Apache-2.0, your choice: `LICENSE-MIT`, `LICENSE-APACHE`.
