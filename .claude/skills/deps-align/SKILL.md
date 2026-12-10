---
name: deps-align
description: Use when the maintainer asks which crates are not aligned (/deps-align), "how many crates under different versions", "tower-http 0.6 and 0.7", or after a change of any Cargo.toml and before its merge. Only the crates the project's own code uses, in two tables - Ours (our own crates ask for different versions of one crate, within a workspace or across them) and Vendor (our code asks for one version, a dependency for another, both built) - each with the version to align to and the files. Duplicates between two dependencies alone are not reported. Read-only, local, no network. Upgrades are /deps-upgrades', bugs and advisories /deps-check's.
---

# Crates not aligned

Read-only and local: the locks, `cargo metadata` and `cargo tree`, no network, seconds. No edit of a `Cargo.toml` or a `Cargo.lock`: the report hands the maintainer the plan, and the session that edits the repo aligns on the go.

Only what the project's own code uses. A crate twice because two dependencies disagree, with our code using neither, is not reported: nothing to do but wait.

## Scope

- **Every lock:** each `Cargo.toml` with a `[workspace]`, or none above it, outside `target/` (the starter's: the root, `src-tauri/`, `e2e/`; `migration/` a member).
- **Our crates:** every workspace member of every lock (the root package, its `crates/` where it has them, `migration/`, the app and its plugins in `src-tauri/`, `e2e/`). `vendor/`'s patched copies are a dependency's code, not ours.

## Steps

1. **What our crates use,** each member's direct dependencies with their locked versions, every lock:

   ```bash
   cargo metadata --format-version 1 --manifest-path <workspace>/Cargo.toml | jq -r '. as $m | $m.workspace_members as $wm | $m.resolve.nodes[] | select(.id as $i | $wm | index($i)) | (.id|capture("(?<n>[^/#]+)#?(?<v>[0-9][^ ]*)$")) as $me | .deps[] | select(.pkg|startswith("path+")|not) | "\($me.n) \(.pkg|capture("#(?<n>[^@]+)@(?<v>.+)$")|"\(.n) \(.v)")"'
   ```

2. **Ours:** a crate two of our members use at different versions, in one workspace or across them (the root's `serde` against the app's).
3. **Vendor:** a crate our members use that is also in its lock at another version, a dependency asking for it:

   ```bash
   cargo tree --workspace --manifest-path <workspace>/Cargo.toml -i <crate>@<version> --target all -e normal,build --depth 1 --prefix none
   ```

   for each other version, its dependents named. A dev-only copy is said so; a lock entry no build reaches (an optional feature off) is not built, said so.
4. **What it brings.** Where our version pulls a tree of its own twice (an islands app on this stack, 2026-11-30: `p256` 0.14 brought 14 RustCrypto crates twice), the count in its row, never a row each.
5. **Does aligning remove it.** Where dependencies use both versions (`base64`: ours with Leptos and lettre at one version, axum and Loco at another), aligning ours removes nothing: said so in the row.
6. **Decided.** A crate the project records on purpose (its CLAUDE.md, `docs/decisions.md`, a comment on its line in `Cargo.toml`; the starter's: `tower-http` 0.7.1 beside Loco's 0.6) keeps its row, marked decided with the date, unless the reason no longer holds, said so.
7. **Raise theirs** (2026-12-08, an islands app on this stack: jsonwebtoken 12 moved to its RustCrypto line and the lock lost 18 packages at once): for each Vendor row, the dependency's newest release from crates.io, whether it already asks for our version (its `Cargo.toml` at that release, or `cargo info <crate>@<version>`), and the day it turns two weeks old; aligning by raising theirs is usually the better way, lowering ours the fallback.
8. **The fix:** the version to align to, its three-number version from the lock, and the files that call the crate (`grep` its path in the members' `src/`). An older version is checked with `cargo audit --no-fetch --file <lock>`: never one with an advisory.

## Report

Two tables, one crate a row, the lock a column, no files. Then a summary with the pros and cons of aligning. Nothing else; the files and the edits come in the plan after a go.

**1. Ours** (our crates against each other):

| # | Lock | Crate | Versions (which of our crates) | Align to |
|---|---|---|---|---|

**2. Vendor** (our code against a dependency):

| # | Lock | Crate | Ours (which of our crates) | Vendor's (which dependency) | Brings twice | Raise theirs | Align to |
|---|---|---|---|---|---|---|---|

- **Raise theirs:** the dependency's release that moves to our version and the day it qualifies, "none yet", or "ours is the older" (then raising ours is the fix).

- A table with no row is one line: "none".
- **Summary:** 2–3 lines, what aligning would remove.
- **Pros and cons** of aligning, a short table, and the other way (waiting for the dependency to move).

## Verdict

One line: 🟢 aligned (both tables "none"), 🟡 rows to align, 🔴 a crate the project's rules say is built once (`sqlx`, the version Sea-ORM uses) found twice. Then one question: "go all", "go 1, 3" or "skip". Nothing is edited before the go.
