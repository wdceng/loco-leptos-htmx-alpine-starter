# Utilities: the starter's own list

Read by `/utilities`.

## Checks

| Check | Applies | Result kept |
|---|---|---|
| `/deps-check` | yes, three locks (root, `src-tauri/`, `e2e/`) | `.claude/deps.md`, Last run |
| `/deps-upgrades` | yes, every kind the tree holds: crates, vendored JS, npm, Gradle; a `Podfile` with no pod | nothing |
| `/deps-align` | yes, three locks; `tower-http` 0.7.1 beside Loco's 0.6 decided (`docs/decisions.md`, 2026-12-01) | nothing |
| `/security-audit` | yes | `.claude/security.md` |
| `/test-coverage` | yes; its lanes' rows only in a testing period | `.claude/coverage.md` |
| `/tools` | yes, once for every project | nothing |
| `/disk` | yes, once for every project | nothing |
| The scan | `security/scan.sh`, by hash, on the development Mac | its line in the results log; reports in `target/security/` of the checkout it ran in (overwritten by the next) |
| The browser tests | `e2e/run.sh`; the full bars on the maintainer's call | each lane's line in the results log |
| The suite and advisories | every suite, by hash, on the development Mac | the suite's line and the advisories' line in the results log |

The results log: `~/Developer/loco-leptos-islands-starter-ci-results.log` on the test machine. The utilities log: `~/Developer/loco-leptos-islands-starter-utilities.log` on the development Mac.

## Decided differences

- Not the main project: its suite, its scan and its browser tests run on the development Mac, the browser tests in Chrome alone until the maintainer calls its full lanes (2026-11-20).
- A template: no box and no store of its own (`.claude/offsites.md`).
