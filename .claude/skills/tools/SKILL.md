---
name: tools
description: Use when the maintainer asks to check the tools (/tools): every tool the maintainer's projects are built, tested, packaged, signed and shipped with, on the development Mac, the test machine and the servers, against its latest release and each project's docs/prerequisites.md update rules. Read-only: one table and the commands that bring each machine in line, nothing updated.
---

# Check the tools

Read-only. Nothing is installed, updated, upgraded or removed; the report hands the maintainer the commands, one `&&` pipeline a machine. The reads, the servers' included, are yours; every change stays the maintainer's.

The tools belong to the machines, not to a project: every project beside this one runs on the same development Mac and test machine, so one run covers them all.

## The project's list first

Read `.claude/tools.md` in the project's root: the machines by role and what each builds, tests or serves; where the drivers, the low bar's and the beta bar's browsers live; the pins. The machines' names, their ssh aliases and the servers' addresses are in the maintainer's own `CLAUDE.local.md`, never in git. No list: say so, run anyway, and propose one at the end (a new project copies the starter's).

## Sources

- **The projects:** every folder beside this one (its parent folder) with a `docs/prerequisites.md`, and any new one.
- **The tools:** each project's prerequisites.md, its Install, Optional and Browsers and devices sections: every install line there is a tool. Merged into one list, each tool with the projects that need it. This skill keeps no list of its own (Rule no. 1); a tool found in use but missing from every prerequisites.md is reported, not added.
- **Expected on both machines:** every install line is looked for on the development Mac and on the test machine, at the path it writes (a cache folder, an app, a binary), unless its prerequisites.md names one machine alone. The reads start from that list, never from what a folder happens to hold: an empty or missing folder is every tool it should hold missing (2026-11-21: the low bar's cache folder was empty on one machine, no low bar's Chrome or Firefox, and two runs read nothing there and reported nothing).
- **The rules:** each project's Updates section (the starter's: monthly, the first Monday; a release at least two weeks old; security fixes at once; the development Mac first, then one lane of what changed, then the test machine (Lane after an update, under Report); one major upgrade at a time; never in a testing period; the way back kept). Where two projects' rules differ, the stricter wins and the report says so.
- **Pins and pairs:** where a prerequisites.md states them, beside their tool (an emulator build, sqlx-cli, tauri-cli, the low bar's versions, Appium and its XCUITest driver). Two projects pinning one tool differently is a clash on a shared machine: ⚠️. A pin the machines show but no prerequisites.md states goes in the report's last line.
- **A project's dependencies are not tools:** its crates, vendored JS, npm, Swift, Gradle and CocoaPods packages are `/deps-upgrades`'s for the upgrades, the `*-deps-check` skills' for the upstream bugs.
- **A testing period:** if the maintainer has called one in any project (the maintainer's word, or that project's memory notes), everything is read but every "to do" is "wait".

## Reading

Each read runs on the development Mac, then on the test machine as `ssh <test machine> 'bash -lc "…"'` (the machines' login shell is bash, its `~/.bash_profile` holding Homebrew's, the Android SDK's and `JAVA_HOME`'s paths; the alias in `CLAUDE.local.md`). The test machine may be busy with a bar or another project's run: reads only, never a build, never an emulator started.

- **No read that installs:** `rustc +<toolchain>` or `cargo +<toolchain>` for a toolchain `rustup toolchain list` does not show makes rustup download it; read the list instead. An agent's claim that it changed a machine is checked on the machine before it is reported (2026-11-27: one said it had installed a toolchain the machine never had).
- **Each row's versions read again on both machines before the report** (a second read, inline): a machine can change while the run reads (2026-11-27: one updated by the maintainer between the reads and the report).

| Group | Reads |
|---|---|
| macOS, Homebrew | `sw_vers -productVersion`, `softwareupdate -l`, `brew --version`, `brew outdated --greedy --verbose` |
| Rust | `rustup check`, `rustc -V`, `rustup target list --installed`, `rustup component list --installed` |
| Cargo tools | `cargo install --list`, `cargo install-update -l` (the latest beside each); a tool installed from git against the rev its prerequisites.md names |
| cargo-leptos's downloads | each project's `wasm-bindgen` in its `Cargo.lock` against the wasm-bindgen-cli cargo-leptos fetched, with Tailwind's and wasm-opt's versions, in cargo-leptos's cache |
| Node | `node -v`, `npm -v`, `npm ls -g --depth=0`, `appium -v`, `appium driver list --installed` |
| Apple | `xcodebuild -version`, `xcodebuild -showsdks`, `mas outdated`, `xcrun simctl list runtimes`, WebDriverAgent's build in `~/Library/Developer/Xcode/DerivedData/WebDriverAgent-*` against the Xcode, `safaridriver --version` |
| Android | the SDK's `sdkmanager --list_installed` and `--list` (never `--update`), `emulator -version`, `avdmanager list avd`; an AVD's Chrome only if its emulator is already running |
| Browsers | each app's `CFBundleShortVersionString` (`defaults read "/Applications/<app>.app/Contents/Info.plist" CFBundleShortVersionString`): Chrome, Edge, Firefox, Safari, and the betas the projects use (Edge Beta, Firefox Developer Edition, Safari Technology Preview); and each browser a prerequisites.md downloads into a folder of its own, by `--version` at the path its install line writes (the list's paths: the low bar's and the beta bar's caches), against the version the line pins |
| Drivers | `--version` of each driver a project's prerequisites.md installs, at the path its install line writes (the list's paths), each beside its browser |
| Basics | git, gh, rsync, python3, jq, sqlite3, Zig, Mailpit, Docker, xcodegen, CocoaPods, the JDK (`/usr/libexec/java_home -V`), each where a project uses it |
| Expiry dates | the signing certificates (`security find-identity -v -p codesigning`, each one's date by `security find-certificate -c "<name>" -p \| openssl x509 -noout -enddate`) and the provisioning profiles (`security cms -D -i <file> \| plutil -extract ExpirationDate raw -`). Dates only, never a key or a secret; a file with no date (a push key, a service account) is "no expiry to read" |

The servers: from each project's deploy docs (`docs/staging.md`, `dev-server.md`, `production.md`, or its own), the box's units' prefixes and its nftables tables; its address from `CLAUDE.local.md`. You run the read yourself (the maintainer's call, 2026-11-27), never a change. Its shape:

```bash
ssh root@<box> "lsb_release -ds; uname -r; cat /var/run/reboot-required.pkgs 2>/dev/null; apt-get update -qq && apt list --upgradable 2>/dev/null | tail -n +2; caddy version; systemctl is-active unattended-upgrades; systemctl list-units --all --type=service --no-pager '<prefix>*' …; systemctl is-enabled <the running units>; nft list tables"
```

- `apt-get update -qq` refreshes the package lists alone, installs nothing: without it `apt list --upgradable` reads an old list and says nothing waits.
- The units are the box's own (`list-units`), never the docs' names given to `is-active`, which prints `inactive` for a unit that does not exist (2026-11-27). A unit the docs name and the box lacks, or one the box runs and no doc names, is a row of its own, for that project's session.
- A table a doc names (`table inet <project>_loopback`) and `nft list tables` lacks is a row too: that project's ports are open to every process on the box.
- Caddy against its GitHub releases, Debian's point release against debian.org's; a package waiting with a security fix (`-security` in its line) is 🔒.

## Latest

From each tool's own channel, with its release date: crates.io for the cargo tools, Homebrew's formula and cask pages, npm (`npm view <package> version time`), Google's Chrome for Testing feed (`last-known-good-versions.json`), Mozilla's, Microsoft's Edge release notes, Apple's (Xcode, the Simulators, Safari Technology Preview), Android's emulator release notes, the GitHub releases of the rest. A date not found is said so, never guessed.

## Verdicts

| Mark | Meaning |
|---|---|
| ✅ | up to date |
| ❌ | missing: an install line's tool not at its path on that machine |
| ⬆️ | update: a newer release at least two weeks old |
| ⏳ | wait: the newer release is under two weeks old, or a testing period is on |
| 🔒 | a security fix: update now, outside the month |
| 📌 | pinned, with its reason and the project that pins it |
| ⚠️ | a pair that must match does not (a driver and its browser, Xcode and the newest Simulator runtime, WebDriverAgent and Xcode, wasm-bindgen-cli and a project's crate), or two projects pin one tool differently |
| ↔️ | the development Mac and the test machine differ |
| 🔑 | expires within 30 days, or has expired |

## Report

- One table, grouped by stage (write, build, test, package, sign, ship, run, the system): `Tool | Used by | Development Mac | Test machine | Server | Latest (date) | To do`.
- The commands come last, under the install table (Last: what we install now): one `&&` pipeline a machine, each a block of its own with its check: the development Mac's first, then one Android lane of a project that has one (`e2e/run.sh android`), then the test machine's. Only the ❌, ⬆️, 🔒 and ⚠️ rows, a missing tool by its own install line from its prerequisites.md; never a pinned one.
- Then each box's change for the maintainer (`apt-get upgrade`, a reboot), each with its precondition in the command (the maintainer's rules, a server step that can take a site down): a reboot only `if` every running unit is enabled, else it prints which is not and changes nothing; the check after it (the kernel, no reboot waiting, every unit `active`, the tables loaded) you run yourself, about a minute later, "connection refused" meaning still booting.
- **Lane after an update:** the development Mac's update is proved by the lane that uses what changed, before the test machine's, never a lane that does not touch it: the JDK, the app's Android lane (Gradle builds the app; `e2e/run.sh android` is a browser on the emulator, no Java); the emulator or an AVD, one Android lane; a browser or its driver, one test on its lane; Xcode, a Simulator runtime, Appium or WebDriverAgent, the app's iOS lane; a tool no lane uses (gh, a cargo tool), none, the next suite. The lane runs on the maintainer's go, as every lane.
- Then one line: what no prerequisites.md states, and `/deps-upgrades` for the project's dependencies.
- What another project's session installed for a while is listed with that session's name and left alone.

## Outstanding and verdict

What is still open, then one verdict, then the last section below.

| Item | State | Waits for | Earliest date |
|---|---|---|---|
| a release under two weeks old | ⏳ | its two weeks | the day it turns two weeks old |
| a pinned tool | 📌 | what unblocks it (a stable major, a fixed emulator release) | the release that frees it, or none known |
| a major | ⚠️ | its own plan and commit | the maintainer's call |
| an expiry | 🔑 | renewal | its expiry date |
| a missing tool | ❌ | its install line above | now |
| a pair that does not match | ⚠️ | the command above | now |

Then the verdict, one line, with the count of each kind (safe now, waiting, pinned, majors, expiries):

- 🟢 **all in line:** nothing to do until the next first Monday.
- 🟡 **update when convenient:** updates safe now, none urgent.
- 🔴 **act now:** a security fix, an expiry within 30 days, a missing tool, or a pair that stops a build or a lane.

## Last: what we install now

Every report ends with this, after the verdict, nothing below it (the maintainer's call, 2026-11-27):

1. One table of what to install now, a row a tool: `# | Tool | Machine | From → to | Why`. Only what is due now (🔒, ⬆️, ⚠️, and ❌ for a project that is working now); what a project needs only when its lanes are called goes in Outstanding above, not here.
2. Under it, the commands for exactly those rows, one `&&` pipeline a machine, the development Mac's first, the lane of what changed (Lane after an update), then the test machine's, and one check a machine that prints each row's new version; a server's change and its check last.

## The list's shape

`.claude/tools.md`, in the project's git, short: `## Machines` (each by role, what it builds, tests or serves), `## Where things live` (the drivers, the low bar's and the beta bar's browsers, the caches), `## Pins` (each with its reason and where the project states it). No machine's name, alias or address: those stay in `CLAUDE.local.md`.
