---
name: deps-upgrades
description: Use when the maintainer asks to check the dependencies for upgrades (/deps-upgrades), monthly or on the word: every dependency the project builds on, of every kind (the Rust crates, the vendored JS, the npm packages, the Swift packages, the Gradle libraries and plugins, the CocoaPods), its available major, mid and minor releases, and which are safe to take now and which are not, with the reason. Read-only: two tables, a dependency a row, what to take now (security first, then the safe ones two weeks old) and what is coming with the day it qualifies, nothing updated. Bugs and advisories upstream are /deps-check's, crates twice in a lock /deps-align's, the machines' tools /tools'.
---

# Check every dependency for upgrades

Read-only. No `cargo update`, `npm update`, `pod update`, no edit of a manifest or a lock, no vendored file replaced: the report hands the maintainer the plan, and the session that edits the repo makes the changes on the maintainer's go.

Beside it: `/deps-check` asks whether something upstream hurts the project (advisories, bugs, the stacks' `*-deps-check` skills), and its "upgrade" verdicts come here for their plan; `/tools` checks what the machines and servers build with (toolchains, Xcode, Node itself, the global npm tools). A framework's own upgrade (Loco, Leptos, Tauri, Sea-ORM, htmx, Alpine) is named here and judged in its `*-deps-check`.

## The levels

The maintainer's words beside semver's:

| Level | Semver's | What changes |
|---|---|---|
| **major** | `1.x` → `2.0`, and for `0.x` a new minor, `0.9` → `0.10` | may break: code changes expected |
| **mid** | `1.4` → `1.5` | new features, compatible by semver's promise |
| **minor** | `1.4.2` → `1.4.3` | fixes only |

A pre-release (`-alpha`, `-beta`, `-rc`, `-RC`, `-dev`, `-SNAPSHOT`) is never a candidate: the newest stable is.

## The kinds

The map first, from the tree, every run: each kind below where the project has it, and **a manifest or a vendored folder no kind takes is the report's first finding** (the skill fell behind the project), with the kind proposed for it. Skipped everywhere: `target/`, `build/`, `node_modules/`, `.build/`, `.gradle/`, `.tauri/` (Tauri's own copy).

| Kind | Where (an islands app on this stack, the day this was written) | Current from | Latest and its date from |
|---|---|---|---|
| Rust crates | each `Cargo.toml` with a `[workspace]`: the root, `src-tauri/`, `e2e/` (`migration/` a member) | its `Cargo.lock` | crates.io |
| Vendored crates | `vendor/` (a crate copied with a fix of the project's, patched in by `[patch.crates-io]` with a path: `leptos`, `leptos_macro`) | the copy's `Cargo.toml` | crates.io; always 📌 held until the release that carries the fix, then copied again from it (its upstream issue or PR named) |
| Vendored JS | `public/vendor/` (htmx, its extensions, Alpine's CSP build) and the browser tests' `e2e/vendor/` (axe-core), the version in each file's name | the name | npm, the package the file was copied from (`htmx.org`, `@alpinejs/csp`, `axe-core`) |
| npm | `package.json` (dev tools: ESLint, TypeScript, Prettier…) | `package-lock.json` | npm |
| Swift packages | each `Package.swift`'s `.package(url:…)` (the app's plugins: Firebase) | its `Package.resolved` | the package's GitHub releases |
| Gradle | `src-tauri/gen/android/`: `build.gradle.kts`'s `classpath(…)` (AGP, Kotlin, Google Services, Crashlytics), `app/build.gradle.kts`'s `implementation(…)` (androidx, Material, Firebase), `buildSrc/`, the wrapper's `gradle-wrapper.properties` | the line itself | Google's Maven, Maven Central, Gradle's own feed |
| CocoaPods | each `Podfile`'s `pod` lines | its `Podfile.lock` | the pod's trunk spec |

A kind with nothing in it (a `Podfile` with no pod) is one line, "none".

## Sources

- **The rules:** the project's `docs/prerequisites.md`, Updates (in an islands app on this stack: monthly; a release at least two weeks old; security fixes at once; one major upgrade at a time, each its own commit; the versions within a major together), and its CLAUDE.md (there: every crate carries its three-number version, the one `Cargo.lock` holds, so an update edits both, never `cargo update` alone; `sqlx` stays at the version Sea-ORM depends on; a vendored file's upgrade is a new file with the version in its name and its constant in `paths::assets`). The project's list (`.claude/deps.md`) for its pins, workarounds and accepted advisories.
- **A testing period:** if the maintainer has called one, every verdict is "wait".
- **Release notes,** opened before quoted, for each candidate: "breaking", a removed feature, a raised minimum (Rust's MSRV, Node's `engines`, a Swift tools version, Android's `minSdk` or `compileSdk`, a Gradle or AGP floor) in a mid or minor.

## Reading

### Rust crates

```bash
cargo outdated --workspace --root-deps-only --format json --manifest-path <workspace>/Cargo.toml
```

`cargo outdated` resolves in a copy of its own and leaves the lock alone. `Compat` is the newest release the written requirement allows (a mid or minor), `Latest` the newest of all. Where cargo itself holds the two weeks (`[registry] global-min-publish-age` in `.cargo/config.toml`), `Compat` hides what is younger: read the dates from crates.io. Each candidate from crates.io (`https://crates.io/api/v1/crates/<name>/versions`, a `User-Agent` of the skill's name): its date, whether it is yanked, its `rust_version` against `rustc -V`. What holds one back: `cargo tree -i <crate>@<version> --manifest-path <workspace>/Cargo.toml`. A crate in a lock twice is `/deps-align`'s. Advisories: `cargo audit --file <workspace>/Cargo.lock`.

### Vendored JS

The version from the file's name, then:

```bash
npm view <package> version time --json
```

The newest stable and each newer release's date. Its notes from the project's GitHub releases (`gh release view v<version> -R <owner>/<repo>`), each newer one read, and matched to what the project loads (an extension, a plugin, an attribute: `grep` the views for it), so the report says whether the change reaches the page.

### npm

```bash
npm outdated --json
```

Run in the project's root, read-only. `current` is the lock's, `wanted` the newest the range allows, `latest` the newest of all. Each candidate's date: `npm view <package> time --json`. Advisories: `npm audit --json`.

### Swift packages

Each direct package (a `.package(url:…)` line, its requirement `exact:` or `from:`), its pin in `Package.resolved`, then its newest stable:

```bash
gh api repos/<owner>/<repo>/releases --jq '[.[] | select(.prerelease|not)][0:5][] | "\(.tag_name) \(.published_at[0:10])"'
```

The other pins in `Package.resolved` come with a direct package (Firebase brings abseil, app-check, GoogleUtilities…): moved by it, not named alone. Each plugin's `Package.resolved` holding the same package at different pins is a finding, as a crate twice in a lock.

### Gradle

Each `group:artifact:version`, its newest stable from the repository that serves it (`<group>` with its dots as slashes):

```bash
curl -s https://dl.google.com/android/maven2/<group>/<artifact>/maven-metadata.xml
```

for Google's (`androidx.*`, `com.google.android.*`, `com.google.firebase.*`, `com.google.gms`, `com.android.tools.build`), and

```bash
curl -s https://repo1.maven.org/maven2/<group>/<artifact>/maven-metadata.xml
```

for Maven Central (`org.jetbrains.kotlin.*`). The metadata's `<release>` and `<latest>` may be a pre-release: read `<versions>` and take the newest stable. Its date, the pom's:

```bash
curl -sI <repository>/<group>/<artifact>/<version>/<artifact>-<version>.pom | grep -i last-modified
```

The wrapper's Gradle: `curl -s https://services.gradle.org/versions/current`. An androidx library's notes: `https://developer.android.com/jetpack/androidx/releases/<library>`.

### CocoaPods

Each `pod` line against `Podfile.lock`, the newest from `pod trunk info <pod>` or its GitHub releases; no `pod outdated` (it fetches the specs repo and writes outside the project).

## Verdicts

| Mark | Meaning |
|---|---|
| ✅ safe | a minor or mid, at least two weeks old, not yanked, its minimums met, its notes with no breaking change |
| 🔒 now | an advisory's fix: take it outside the month |
| ⏳ wait | under two weeks old, or a testing period is on |
| ⚠️ major | a major: its own commit, its own plan, one at a time; the notes' breaking changes listed |
| 📌 held | pinned by the project's rule or by another dependency (sqlx by Sea-ORM; a framework's crate by the framework; a library by the Firebase BoM it pairs with), with what holds it |
| ❌ not now | a mid or minor whose notes say breaking, a raised minimum the project lacks, or one that resolves only with a held one moved |
| 🚧 blocked | it fails the fit check below: something of ours or of a plugin's cannot take it yet, named |

**The fit check, before any ✅** (2026-12-08, an islands app on this stack: three of ten mobile upgrades failed on fit, not age):
- **A Gradle library:** its Java target and its `minSdk` against the app's (`compileOptions`, `jvmTarget`, `minSdk` in `app/build.gradle.kts`).
- **What our plugins pin:** each Tauri plugin's own `Package.swift` range and Gradle file, read in its source in `~/.cargo/registry` at the lock's version; a candidate outside a plugin's range is 🚧, the plugin named.
- **Kotlin, AGP, Gradle:** a quick build of the Android project with the new version in a scratch copy (`git worktree`), never in the repo; a failure is 🚧 with its first error.

Those that move together are judged together:
- **Rust:** a framework's family (`leptos`, `leptos_axum`, `leptos_meta`; `tauri`, `tauri-build`, `tauri-plugin-*`; `sea-orm`, `sea-orm-migration`), a crate and its `-macros` or `-derive`.
- **Vendored JS:** htmx and its extensions, one release.
- **npm:** `eslint` and `@eslint/*`.
- **Gradle:** the Kotlin plugin and Compose's compiler plugin, one version; AGP and the wrapper's Gradle, AGP's notes naming the Gradle it needs; the Firebase libraries at the versions their BoM pairs.
- **Swift:** the same package in every plugin's `Package.swift`, one version.

## Report

Two tables, nothing else (the maintainer's call, 2026-12-01). One dependency a row, never grouped: a family's crates each a row of their own, "moves with X" in Why; a dependency in several locks one row, its locks named in Edit. A manifest no kind took (the map) is one line above the tables, only when there is one.

**1. Take now:** every 🔒 first, whatever its age (an advisory's fix, a yanked release in a lock), then every ✅ safe, two weeks old or more.

| No | Dependency | Kind | Now → To | Released | Why | Edit |
|---|---|---|---|---|---|---|

- **Why:** 🔒 with the advisory's id and whether it reaches the code, or ✅ with the level (minor, mid).
- **Edit:** what the editing session does, by kind:
  - a crate: the line in `Cargo.toml` (and `migration/Cargo.toml`) with its new three-number version, then `cargo update -p <crate> --precise <version>` in each named workspace; a 🔒 younger than the project's publish age (`.cargo/config.toml`, `global-min-publish-age`) with `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE=0` on that one command;
  - vendored JS: the new file from the package, the old one's `git rm` handed to the maintainer, its constant in `paths::assets`, its notice beside it;
  - npm: `package.json`'s range and `npm install --save-dev <package>@^<version>`; a dependency's dependency through `overrides`;
  - Swift: each `Package.swift`'s requirement and its `Package.resolved`;
  - Gradle: the line's version, the wrapper's `distributionUrl`.
- Under the table, one line: the checks the project's CLAUDE.md names for what changed, the minors and mids of one kind in one commit.

**2. Coming:** every ⏳, under two weeks old, and every ⚠️ major, 📌 held, ❌ not now and 🚧 blocked, each with when it can come.

| No | Dependency | Kind | Now → To | Released | Qualifies on | Waits for |
|---|---|---|---|---|---|---|

- **Qualifies on:** the day it turns two weeks old; a major or a held one the day its blocker could clear, or "none known".
- **Waits for:** ⏳ its two weeks; ⚠️ a plan of its own (the `*-deps-check` skill before a framework's); 📌 what holds it (Sea-ORM's sqlx, a framework's release, a BoM); ❌ the fix its notes or minimums need; 🚧 "blocked by" what failed the fit check (the plugin, the Java target, the build's first error).

Nothing newer anywhere: one line, "all in line".
