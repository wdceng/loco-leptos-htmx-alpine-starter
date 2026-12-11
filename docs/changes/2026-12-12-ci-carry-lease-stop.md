# The ci scripts: a carry's checks, the merge's delete, a stopped run

The whole project's review of 2026-12-11 found three gaps in the ci
scripts every copy shares. Fixed here first.

## Why

- **A carry trusted too much.** `--carried-from` checked only that the
  earlier hash was marked green. It could carry from a hash the commit
  does not come from, overwrite a red mark, and skipped the advisories
  audit, which docs/testing.md says runs afresh at every hash.
- **The merge deleted a branch blindly.** `ci/merge.sh` deleted the task's
  branch on the remote with a plain `--delete`: a commit pushed after the
  merged hash went with it. The run origin's delete already had a lease.
- **A TERM orphaned the run's step.** bash defers a trap until its
  foreground child ends, and with no trap it dies at once: the suite or
  the lane kept running while the lock was freed, so the next run started
  beside it.

## What changed

| File | Change |
|---|---|
| `ci/run.sh` | The carry refuses a hash marked red before the lock; after the checkout, refuses a carried hash that is not an ancestor (`git merge-base --is-ancestor`), writes the carried line, runs `advisories`, and marks `red: advisories, carried from …` where they are red, else as before |
| `ci/run.sh` | `in_step` runs each long step (npm ci, the suite, the lint, the app's tests, the lane) in the background and waits; `trap stopped INT TERM` stops the step, waits for it, exits 130, the hash unmarked; the app's tests in `app_tests`, `cd` then `exec cargo`, so the step's pid is the one a TERM reaches |
| `ci/merge.sh` | The remote's delete carries `--force-with-lease="refs/heads/$source:$full"`; a failed one is said (`left`) |
| `e2e/run.sh` | `trap 'exit 143' INT TERM` right after the lane's `trap stop EXIT`, so a TERM runs the cleanup |
| `docs/testing.md` | The carry's rules, the stop, the delete at the merged tip |
| `tests/scripts.rs` | The tests below; `ci_command`, `ci_launch` without `.output()` |

## Gotchas

- **The suite's env goes through `env`:** `in_step env TEST_DATABASE_URL=… cargo nextest …`, since an assignment before a function call is not reliably passed to the background job.
- **Wrap external commands alone:** `advisories` and `line` set the run's globals (`red`, `ci_said`); in a background subshell they would be lost.
- **A carry now needs the lock and a checkout,** and npm's and cargo's audits; its refusals before the checkout still write no line.
- **The lane's own trap matters:** a lane script without an INT/TERM trap dies on TERM without its EXIT cleanup.

## Tests

- `a_carried_line_comes_from_a_green_run_alone`: the advisories line after the carried one; refused from a non-ancestor, onto a red mark; red on a new advisory.
- `a_merge_keeps_a_commit_pushed_after_its_hash`: a post-receive hook pushes a commit the moment main moves; the branch stays.
- `a_stopped_run_stops_its_step_first`: a TERM mid-suite, exit 130, the step's process gone, the lock gone, no mark.
- Each failed on the old script first.
