---
name: offsites
description: Use when the maintainer writes /offsites <project> in a project's session. Compares this repo's offsites with another project's - what is outside the code and gets the product out and keeps it safe (the deploy docs and their parallel sections, the box's checks, the database file, backups, certificates, the origin key, Caddy, logs and monitoring, the nightly restart, the app stores, Firebase) - as each project's own docs give them, a row a kind, here, there, the gap and which side needs it. Comparing only: no server command run or handed. Read-only. What modules draw on while built and tested is /utilities'.
---

# Offsites

The words (the maintainer's naming, 2026-12-02): process units are the modules, shared standards the shared crates, utilities what every module draws on while it is built and tested (`/utilities`), **offsites what is outside the code: it gets the product out and keeps it safe.**

**One job: compare two projects** (the maintainer's call, 2026-12-02), from their docs alone. No server, store or console is read; the box's own reads are `/tools'`, a deploy's checks its deploy doc's.

Read-only: nothing in either repo edited. Findings become tasks in this repo's `docs/epics.md` on the maintainer's go, never before.

## The call

`/offsites <project>`: this repo, the session's own folder, against `<project>`. The name is matched as `/utilities` matches it (the folders beside this repo, whole name, then a part; a copy of a repo never). No name: one question, which project.

## The lists first

Read `.claude/offsites.md` in both repos: the box and its environments (unit, port, database file, host, live or not), the stores, and each dated call that sets a kind aside, never reported as a gap. A repo with no list: say so, take what its docs give, and propose one at the end.

## Each project's parts first

Before any row, what each project is, read from its tree and docs, a small table of the two side by side:

| Part | Found by |
|---|---|
| A server | deploy docs with a box, a unit and a port |
| Cloudflare in front | an origin key or Cloudflare named in the deploy docs |
| A database | `migration/`, a database file in the config or the deploy docs |
| Files kept on the server | uploads, photos, a folder the app writes outside its database |
| A nightly restart | its code or its unit's setting, named in the docs |
| An iPhone app, an Android app | `src-tauri/gen/apple/`, `src-tauri/gen/android/` |
| Push or crash reports | Firebase's config files, a push service in the code |

## What is compared

Each project's docs: `docs/production.md`, `docs/staging.md`, `docs/dev-server.md`, `docs/prerequisites.md`, and the app's docs its list names (`docs/development.md`, The app; `docs/decisions.md`). A row a kind, with what each side's docs give, by file and section, or "none in docs". **A kind is compared only where both projects have its part**; where one lacks it, its row is one line, "not compared: <project> has no <part>", never a suggestion either way.

| No | Kind | Part it needs | What the docs should give |
|---|---|---|---|
| 0 | The deploy docs | a server | the environments' docs, the same sections in the same order (the maintainer's rules, Changing files); a section one has and another lacks |
| 1 | The box | a server | SSH strangers' tries, `atd` disabled, the firewall, the OS and glibc against the build's floor |
| 2 | The units | a server | each unit's state; its hardening score pinned |
| 3 | The deploy | a server | which build is live and how to read it; a rollback copy (`.prev`) and its Rollback; the smoke test |
| 4 | The database file | a database | its path, owner and mode; `PRAGMA integrity_check` as the service user; its size and the WAL's |
| 5 | Backups | a database, or files kept on the server | a schedule, off the box, encrypted, how many kept, a restore tried and dated |
| 6 | Certificates | a server | the renewals' error check; each host's end date |
| 7 | The origin key | Cloudflare in front | without it `000`, with it `200`, the key on stdin, never on the command line or printed; its file's mode; never in the log |
| 8 | Caddy | a server | the admin socket closed to the network; its hardening score; each site through Caddy |
| 9 | The app's ports | a server | on loopback alone: `root 200, nobody 000` |
| 10 | Logs and monitoring | a server | the journal's limits and its check; an uptime monitor and its alerts |
| 11 | The nightly restart | a nightly restart | the journal lines that prove it ran |
| 12 | The box's disk and updates | a server | `df -h`; the updates and a reboot waiting |
| 13 | The App Store | an iPhone app | TestFlight's builds and their 90 days; the signing certificate and profile; the APNs key |
| 14 | Google Play | an Android app | internal testing, the pre-launch report; the upload key; Play App Signing's SHA-256 where the settings take it |
| 15 | Firebase | push or crash reports | the service account's key and its kind; Crashlytics |

- **A gap:** for a part both have, something one side's docs give and the other's lack, or give in a weaker shape (the origin key on the command line beside one on stdin, `sqlite3` as root beside as the service user, a copy of the live file beside `.backup`). Its row says which side needs it and why, one line.
- **Not a gap:** a kind whose part one side lacks; a kind either list sets aside; an environment not live yet, said so.
- **Secrets:** no doc's secret is quoted; a line that holds one is cited by file and line alone.
- **Who acts:** what this repo needs becomes its tasks on the go. What the other needs is handed to its session as one message; each session edits only its own repo.

## Report

Short: tables, no essays. First the parts table (`Part | here | there`), then the rows, those not compared last.

| No | Kind | Stage | Here | There | Gap | Who needs it |
|---|---|---|---|---|---|---|

- **Stage:** Analysing (reading), Planning (a gap, waiting for the go to become a task), Merged (no gap).

**Verdict,** one line, with the count of gaps each side: 🟢 **in line** (no gap), 🟡 **gaps to plan**, 🔴 **act now** (a live site of this repo's with no backup, no origin-key check, or a secret on a command line, where the other's docs have it). Then one question: "go all", "go 1, 3" or "skip".

## The list's shape

`.claude/offsites.md`, in the project's git, short: `## Box` (its environments: unit, port, database file, host, live or not; the address in `CLAUDE.local.md`, never in git), `## Stores` (each store and the app's id, live or not), `## Set aside` (each dated call that skips a kind, with its reason).
