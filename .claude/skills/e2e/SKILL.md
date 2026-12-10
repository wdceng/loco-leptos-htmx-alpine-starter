---
name: e2e
description: Use when running, reading or fixing this starter's browser tests (e2e/run.sh, the eighteen browser lanes and the three app lanes, the Simulators, emulators and Appium). They run only when the maintainer asks; while developing they are written and compiled, never run.
---

# Browser tests

What each test covers, the lanes and their ports: [docs/testing.md](../../../docs/testing.md), "Browser tests" and "The Low Bar". The drivers, Simulators and emulators: [docs/prerequisites.md](../../../docs/prerequisites.md).

## When

- Only when the maintainer asks ("run e2e", "run the lanes"). A go on a change is not a go to run them.
- While developing: write the test and compile it, `cd e2e && cargo fmt --check && CARGO_TARGET_DIR=../target/claude-e2e cargo clippy --all-targets -- -D warnings`. A plan lists it as "written, not run".

## Where

- A full run over two Macs: `e2e/full.sh test` on the test machine and `e2e/full.sh dev` on the development Mac, each in a checkout of its own at the commit, three rounds (docs/testing.md, Browser tests).
- A Mac with 48 GB or more: `high` (`all` its old name) runs the eight top lanes at once; `run.sh` reads the chip and the memory by `sysctl`. Then `low` (two batches on every Mac) and `beta`, one after another, never two families at once.
- A smaller Mac: `main`, then `tablets`; never the nine at once (a 24 GB Mac ran out of memory, 2026-10-12).
- Never beside another project's run: the apps on this stack share the Simulators and the emulators. `pgrep -fl e2e/run.sh` first.
- `run.sh` refuses while Safari or Safari Technology Preview is open.
- The app lanes (`apps`: `app-android-17`, then `app-ios-27`, then `app-ipad-27`, each named by its system, `app_systems` in run.sh) run one at a time, never beside another family; `app-ios-27` and `app-ipad-27` never side by side (one build folder, a lock in `target/e2e`).
- A test machine of the maintainer's own, and how a commit reaches it, is in `CLAUDE.local.md` where there is one.

## Running a change's own tests, by hash

A commit's tests run by its hash in the run checkout (named in `CLAUDE.local.md`), never the working folder: `ci/run.sh`, launched from the hash's own copy, runs the suite, then the project's lane with the tests named ([docs/testing.md](../../../docs/testing.md), The runs at a hash).

- **A browser change names its tests** in the hash's note, right after the commit, so the run that picks the hash up runs them; without one the lane's line is red:

```bash
git notes --ref=ci-lane add -m '<part of a test's name>' <hash>
```

- **Or by hand,** `--lane` one word, a part of a test's name (`swaps::`), never an `-E` expression, which matches none; several parts a run each:

```bash
cd ~/Developer/<project>-ci && git fetch -q origin <branch> && git show <hash>:ci/run.sh > /tmp/<project>-run-<hash>.sh && bash /tmp/<project>-run-<hash>.sh <hash> <branch> --lane <part of a test's name>
```

- **The verdict is the lane's line** in the results log, written by `ci/lib.sh`'s `lane_lines` from its boot line and its `==` counts, never `run.sh`'s exit code: green is booted, `0 failed` and a test run, flaky reported beside it.

## Running by hand: a probe or a full bar

`e2e/run.sh` in a folder by hand only for a probe or a full bar the maintainer called for, started in the background (`run_in_background`), its output to a file, never waited on.

The three bars, one after another:

```bash
caffeinate -dimsu zsh -lc "e2e/run.sh high > /tmp/starter-e2e-high.log 2>&1; e2e/run.sh low > /tmp/starter-e2e-low.log 2>&1; e2e/run.sh beta > /tmp/starter-e2e-beta.log 2>&1"
```

One lane, one test file, the start gaps shrunk:

```bash
caffeinate -dimsu zsh -lc "E2E_DEVICE_GAPS=\"5 5 5 5 5\" E2E_STAGGER=1 e2e/run.sh android moves"
```

- **A rerun of one lane or one test shrinks the gaps** (`E2E_DEVICE_GAPS`, `E2E_STAGGER`), or minutes go to waiting.
- **Wait on the background task's notice,** never on a loop of `pgrep -f`: it matches the waiting command itself.

## Reading a run

- **`run.sh` exits 0 with failed tests:** its exit code is no verdict, each lane's line is.
- Each lane's line: `grep -hE "^== [a-z0-9-]+: " /tmp/starter-e2e-*.log` (passed, flaky, failed, skipped). Before it, "booted <lane> in N s" or "did not boot <lane>: why"; `engine:` under it, what the tests ran on; `BROKEN` for a lane whose driver stopped opening sessions or whose pages stopped answering, the tests it never ran in its `not-run.txt`.
- **Flaky is not passed:** report it with its lane; a second run of that lane alone says whether it's the test or the load.
- `target/e2e/<lane>/`: `run.txt`, `server.log`, `driver.log`, `skipped.txt` (each skip with its reason), `failures/` (`<test>.txt` with the address and what failed, `.png`, `.html`, `.server.log`); a Simulator that would not boot: `boot-why.txt`.
- I read the logs and report; the maintainer gets no `tail -f` or watch command.

## A failure

- **In one browser: probe first.** A small probe test that prints what the page saw (the events, the element on top, the address, the history state); run it, name the cause with evidence, then fix the harness or the site. A guess in the islands app on this stack (2026-10-10) broke three browsers that had passed.
- **In several browsers:** suspect the site first, then the harness.
- **A site bug is fixed,** not only reported, and named in the summary with its cause.
- **A departure from the islands app's code** (`public/js/`, the harness) is tested on its lanes before it counts: passing `parseHTMLUnsafe` options broke every swap in Chrome 145 (2026-10-29).
- After any harness change (`e2e/src/`, `run.sh`), rerun the lanes that passed before, not only the one that failed.

## Already handled, don't fix again

Chrome's slow first start (`DevToolsActivePort`, retried once, `e2e/src/session.rs`); a Simulator's lost runtime profile after a Mac restart (`code=401`, CoreSimulator restarted and the boot retried); a Simulator whose first session fails (restarted once, `boot-why.txt`); the emulators' Vulkan (off: MoltenVK crashed); Safari open on the Mac (refused, "Safari is open"); a crashed emulator (named in the summary with its report); a missing or outdated driver for Chrome, Edge, the betas or an emulator's Chrome (fetched by `run.sh`, named only where the fetch fails); the top bar's emulator Chrome updating mid-lane (the Play Store on at boot, then off for the run).

## Known on the devices

- iOS: after an Xcode update, `sudo xcodebuild -runFirstLaunch` first (docs/prerequisites.md). Xcode 27 has no Simulator app: its window is DeviceHub. For `app-ios-27` and `app-ipad-27`, WebDriverAgent built again too (docs/prerequisites.md, the iOS app's lanes).
- Android, the low bar: the emulators' Play Store is off and their Chrome the image's 124; `run.sh` stops a low lane whose Chrome is anything else ("the low bar's Chrome is …"). The fix is in docs/testing.md, The Low Bar, and the translate offer goes off again after it.
- Android: emulator 37.2.13 crashes every lane in its OpenGL layer; `run.sh` refuses it ("emulator 37.2.13… crashes"), 37.2.12 holds, the way back in docs/prerequisites.md. `E2E_EMULATOR_GPU=swiftshader_indirect` draws in software for a probe.
- Android: Chrome's "Translate page?" bubble eats the first tap outside it. A bubble in a failure's screenshot means that AVD has the offer on (Settings › Languages).
