---
name: offsites
description: Use when the maintainer asks for /offsites (around a deploy, or monthly), or /offsites <project> in another project's session. What is outside the code and gets the product out and keeps it safe - the servers and the stores - the deploys, the database file, the backups, the certificates, the origin key, monitoring and logs, the nightly restart, the box's disk and updates, the app store builds and their signing - each check sourced from the project's own deploy docs, handed to the maintainer as one && line with the line that proves it worked, and read back from the pasted output. With a project's name, this repo's offsites compared with that project's docs. Read-only. The repo's and the machines' checks are /utilities'.
---

# Offsites

The words (the maintainer's naming, 2026-12-02): process units are the modules, shared standards the shared crates, utilities what every module draws on while it is built and tested (`/utilities`), **offsites what is outside the code: it gets the product out and keeps it safe.**

Read-only: nothing edited, nothing changed on a server or in a store. **The maintainer runs every server command** (the maintainer's call, 2026-12-02): the skill hands one `&&` line a check, with the line that proves it worked, then reads back what is pasted. Findings become tasks in the project's `docs/epics.md` on the maintainer's go, never before; a server change is the maintainer's, handed as the deploy docs say.

## The two calls

| Call | Does |
|---|---|
| `/offsites` | this repo's checks: the lines handed, the pasted output read, one table |
| `/offsites <project>` | this repo's deploy docs against that project's, a row a check: here, there, the gap |

The name is matched as `/utilities` matches it (the folders beside this repo, whole name, then a part; copies of a repo never).

## The project's list first

Read `.claude/offsites.md` in the repo's root: the box (its address in the maintainer's `CLAUDE.local.md`, never in git), each environment's unit, port, database file and host, which is live, the stores the app ships to, and each dated call that sets a check aside. No list: say so, take what the docs give, and propose one at the end.

## Where the checks come from

Rule no. 1: each check's command is the project's own, from its docs, never written here: `docs/production.md`, `docs/staging.md`, `docs/dev-server.md`, `docs/prerequisites.md`, and the app's docs the list names (`docs/development.md`, The app; `docs/decisions.md`), each check cited by file and section. A kind below that the docs have no line for is a finding of its own ("none in docs"), its read proposed in the report, the maintainer's to add to the docs on the go. What another skill already reads is its row, never read twice: the box's OS, its updates and a reboot waiting, and the machines' signing certificates and profiles are `/tools'`, shown here from its last run.

| No | Kind | What proves it |
|---|---|---|
| 0 | The deploy docs | the three environments' docs with the same sections in the same order (the maintainer's rules, Changing files); a section one has and another lacks named, unless the list sets it aside |
| 1 | The box | SSH strangers' tries; `atd` disabled; the firewall (the OS and glibc: `/tools`) |
| 2 | The units | each environment's unit active; its hardening score as the docs pin it |
| 3 | The deploy | which build is live, as the docs read it; its `.prev` kept for the rollback where the environment's doc keeps one; the smoke test's lines all 200 |
| 4 | The database file | its path, owner and mode as the docs pin them; `PRAGMA integrity_check` `ok`, as the service user; its size and the WAL's |
| 5 | Backups | one made on the schedule the docs give, its age under a day, off the box, encrypted, kept as many as the docs say, a restore tried once and dated; none set up on a live site is 🔴 |
| 6 | Certificates | Caddy's renewals with no error; each host's certificate's end date, over 30 days |
| 7 | The origin key | without it `000`, with it `200`, the key on stdin, never on the command line or printed; its file's mode; never in the log |
| 8 | Caddy | the admin socket closed to the network; its hardening score; each site through Caddy |
| 9 | The app's ports | on loopback alone: `root 200, nobody 000` |
| 10 | Logs and monitoring | the journal's oldest line and its size inside the docs' limits; an uptime monitor and its alerts, where the docs name one |
| 11 | The nightly restart | last night's journal lines (scheduled, stopping, started again) |
| 12 | The box's disk | `df -h` with room (its updates and a reboot waiting: `/tools`) |
| 13 | The App Store | the newest TestFlight build's age (a build lasts 90 days); the APNs key, where the app has push (the signing certificates' and profiles' end dates: `/tools`) |
| 14 | Google Play | the newest internal testing build and its pre-launch report; the upload key's end date; Play App Signing's SHA-256 in the settings of the environments the docs name |
| 15 | Firebase | where the app uses it: the send-only service account's key, its age; Crashlytics receiving both apps' crashes |

- **Live first:** a check on an environment that is not live yet (a domain not pointed, a store not set up) is one line, "not live", never a finding.
- **The stores** have no read from the command line in the docs yet: until one is added, their rows are the maintainer's look in App Store Connect and the Play Console, each a line saying where to look and what to paste.

## Handing the lines

- A box's checks in one block, read-only, no leading `cd`: each check its own `&&` line, the checks joined by `;` (a passing `grep -c` prints 0 and exits 1, which would stop a `&&` chain), each output headed by its number (`echo "== 7"`); the hint above the block lists each number's passing value.
- **Secrets:** a line never prints a secret; it masks it (`sed`) or counts it (`grep -c`), and a key goes on stdin (`-H @-`), never on the command line. A doc's line that breaks this is a finding, and the line handed is the safe one.
- **The site's own host from outside** is behind Cloudflare: a check of the app reads it on the box at `127.0.0.1:<port>`.
- The pasted output is read against each line's passing value; a line not pasted is "not run", never green.

## /offsites <project>: two projects' docs

Read only, both trees: each kind above, a row, with the command each project's docs give (or "none in docs"), and the parallel docs' sections (a section one environment's doc has and another's lacks: Rollback, the origin key, the ports on loopback, the database). A gap's row says which side needs it. What the other project needs is handed to its session as one message; each session edits only its own repo.

## Report

Short: tables, no essays.

| No | Check | Stage | Source | Result | Mark | Next |
|---|---|---|---|---|---|---|

- **Stage:** Waiting (the line handed, the paste not back), Analysing (reading it), Planning (findings, waiting for the go), Merged (passed, nothing to do).
- **Source:** the doc and section the line came from, or "none in docs".
- **Mark:** 🔴 a live site at risk (no backup, a certificate under 7 days, the key printed or not checked, a unit down, a store build past its date); 🟡 a check with no line in the docs, a date under 30 days, an older shape than the docs say, deploy docs not parallel; 🟢 passed.

Then the lines to paste, a block a box.

**Verdict,** one line, with the count of each mark: 🟢 **all in line** (nothing until the next deploy or month), 🟡 **when convenient**, 🔴 **act now**. Then one question: "go all", "go 1, 3" or "skip".

## The list's shape

`.claude/offsites.md`, in the project's git, short: `## Box` (its environments: unit, port, database file, host, live or not; the address in `CLAUDE.local.md`), `## Stores` (each store and the app's id, live or not), `## Set aside` (each dated call that skips a check, with its reason).
