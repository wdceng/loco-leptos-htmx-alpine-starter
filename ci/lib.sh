# shellcheck shell=bash
# What the runs share, sourced by ci/run.sh, ci/watch.sh and the browser
# tests' scripts (e2e/run.sh, e2e/full.sh): a results line's parts and its
# way to the log (docs/testing.md, The results log), a hash's verdict
# (ci/merge.sh reads it), nextest's summary read and the advisories'
# line. The caller sets `root`, the checkout's folder.

# This project's own values, the one block another project changes.
# The Mac that keeps the results log, by its chip (its ssh alias the
# chip's name in lower case), and the log's path under its home folder
# (E2E_RESULTS_LOG on the command for another). The Mac ci/run.sh runs on,
# any other refused. The browser lane `--lane` runs (e2e/run.sh's), and
# the app's folder, its Rust tests run and its fmt and clippy checked on
# a change there; '' for none.
ci_log_mac=M1
ci_log=Developer/oxisle-ci-results.log
ci_run_mac=M5
# shellcheck disable=SC2034 # read by ci/run.sh
ci_lane=chrome
# shellcheck disable=SC2034 # read by ci/run.sh and ci/check.sh
ci_app=src-tauri
# The files outside the app's folder its tests read (`include_str!`),
# globs, whose change runs its tests too ('' for none).
# shellcheck disable=SC2034 # read by ci/run.sh
ci_app_sources=''
# The run Mac's checkout, under its home folder, where ci/run.sh marks
# each hash's verdict; the remote ci/merge.sh merges on; the branch every
# task's branch merges into.
# shellcheck disable=SC2034 # read by ci/merge.sh
ci_run_repo=Developer/oxisle-ci
# The run checkout's origin, where ci/merge.sh pushes the merged main (an
# ssh alias and a path); '' where its origin is the project's repo, whose
# own main the merge moves.
# shellcheck disable=SC2034 # read by ci/merge.sh
ci_run_origin=''
# shellcheck disable=SC2034 # read by ci/merge.sh
ci_remote=origin
# shellcheck disable=SC2034 # read by ci/run.sh and ci/merge.sh
ci_main=main
# ci/check.sh's: the folder its builds go to (apart from the watch loop's
# and the runs'), the browser tests' crate checked where its folder
# changed ('' for none), and the paths whose change runs the JS and CSS
# lint, globs ('' for none); the crates of the browser half, a list, its
# clippy's `-p` a name ('' for the root's).
# shellcheck disable=SC2034 # read by ci/check.sh and ci/prepare.sh
ci_check_target=target/claude
# shellcheck disable=SC2034 # read by ci/check.sh
ci_wasm_package=''
# shellcheck disable=SC2034 # read by ci/check.sh
ci_e2e=e2e
# shellcheck disable=SC2034 # read by ci/check.sh
ci_lint_paths='*.js *.mjs *.cjs jsconfig*.json package.json style/*.css'
# The scripts shellcheck leaves out where a script changed, every other
# *.sh, tracked or new, checked: files only sourced, checked through the
# scripts that source them (-x), a list ('' for none).
# shellcheck disable=SC2034 # read by ci/check.sh
ci_shellcheck_skip='ci/lib.sh e2e/lib/site.sh'
# ci/prepare.sh's: the development database it copies, and the folder of
# the migrations whose newest the copy must hold.
# shellcheck disable=SC2034 # read by ci/prepare.sh
ci_dev_database=app_development.sqlite
# shellcheck disable=SC2034 # read by ci/prepare.sh
ci_migrations=migration/src
# A browser change's paths, globs: a verdict there is green only with its
# lane run ('' for none). ci/watch.sh's: a run waits while the run Mac is
# on battery (wait) or runs anyway (run).
# shellcheck disable=SC2034 # read by ci/run.sh
ci_browser_paths='src/islands.rs src/islands/* src/views/* src/render.rs public/* style/* e2e/*'
# shellcheck disable=SC2034 # read by ci/watch.sh
ci_battery=wait
# What a commit may change and still carry an earlier run's verdict
# (`--carried-from`): docs and tests, globs.
# shellcheck disable=SC2034 # read by ci/run.sh
ci_carry_paths='*.md docs/* tests/* e2e/tests/* .claude/*'

# The date and time a line opens with.
stamp() {
  date '+%Y-%m-%d %H:%M'
}

# The Mac a line names, its chip read from the machine ("Apple M5 Pro" is
# M5); "-" where there is none to read.
mac_of() {
  local chip
  chip=$(sysctl -n machdep.cpu.brand_string 2>/dev/null || true)
  if [[ $chip =~ (M[0-9]+) ]]; then
    echo "${BASH_REMATCH[1]}"
  else
    echo "-"
  fi
}

# Whether this is the Mac ci/run.sh runs on.
on_run_mac() {
  [[ $(mac_of) == "$ci_run_mac" ]]
}

# The branch a line names: CI_BRANCH, else the checkout's own, else "-"
# (a detached hash).
branch_of() {
  local branch=${CI_BRANCH:-$(git -C "$root" branch --show-current)}
  echo "${branch:--}"
}

# A Mac's ssh alias: its chip's name in lower case. Plain bash 3.2 too.
alias_of() {
  tr '[:upper:]' '[:lower:]' <<<"$1"
}

# Lines from stdin appended to the results log: here on the Mac that
# keeps it, over ssh from any other, never into a log of this Mac's own.
# One that does not get there is said and the run goes on.
to_log() {
  local log=${E2E_RESULTS_LOG:-$ci_log}
  if [[ $(mac_of) == "$ci_log_mac" ]]; then
    cat >>~/"$log"
  else
    # The log's path made here, quoted for the other side's shell.
    # shellcheck disable=SC2029
    ssh "$(alias_of "$ci_log_mac")" "cat >> ~/$(printf '%q' "$log")"
  fi || echo "the results log not reached: its lines are in this output" >&2
}

# A run's line, `line <run> <verdict> <what it counted>`, to this output
# and the log, in the one shape, and kept in `ci_said` for the hash's
# mark: the caller sets `hash`, `branch` and `where`; a red one sets `red`.
ci_said=''
line() {
  local text
  text="$(stamp) $hash $branch $1 $where $2: $3"
  # shellcheck disable=SC2034 # ci/run.sh exits with it
  [[ $2 != red ]] || red=1
  ci_said="$ci_said$text"$'\n'
  echo "$text"
  echo "$text" | to_log
}

# The advisories of the tree in this folder (security/advisories.mjs,
# docs/testing.md, Advisories), its output kept in the file given, as a
# run's line: green while only accepted ones remain, else red with its ids
# or "no answer". ci/run.sh's at each hash, ci/watch.sh's on main daily.
advisories() {
  local out=$1 status=0 last
  node security/advisories.mjs >"$out" 2>&1 || status=$?
  last=$(tail -1 "$out")
  if ((status == 0)) && [[ $last == "green: "* ]]; then
    line advisories green "${last#green: }"
  elif [[ $last == "red: "* ]]; then
    line advisories red "${last#red: } ($out)"
  else
    line advisories red "no answer, exit $status ($out)"
  fi
}

# Whether a path from stdin, one a line, matches one of the globs given.
any_matches() {
  local file glob
  while read -r file; do
    for glob in "$@"; do
      # shellcheck disable=SC2254 # a glob of ci/lib.sh's, matched as one
      case $file in
        $glob) return 0 ;;
      esac
    done
  done
  return 1
}

# The paths from stdin, one a line, that match none of the globs given.
not_matching() {
  local file
  while read -r file; do
    [[ -z $file ]] || any_matches "$@" <<<"$file" || echo "$file"
  done
}

# The awk function that reads a run line's lane filter (`; filter <word>`,
# ci/run.sh's lane line), "" where it names none: the one parse of it.
ci_filter_of='function filter_of(line) { return match(line, /; filter [^ ;]+/) ? substr(line, RSTART + 9, RLENGTH - 9) : "" }'

# A mark's run lines from stdin, an earlier run's first, each run kept by
# its part and its filter (`; filter <words>`): a later line of the same
# part and filter takes the earlier one's place, another filter's stays;
# in the order each part and filter first ran.
latest_lines() {
  awk "$ci_filter_of"' NF {
      key = $5 " " filter_of($0)
      if (!(key in text)) order[++n] = key
      text[key] = $0
    }
    END { for (i = 1; i <= n; i++) print text[order[i]] }'
}

# A hash's verdict, the first line of its mark (`git notes --ref=ci`, by
# ci/run.sh): `green: …`, `red: …`, or `waiting: …` where its lane note's
# filter has not run; nothing where it has none.
verdict_of() {
  git -C "$root" notes --ref=ci show "$1" 2>/dev/null | head -1 || true
}

# A browser run's `== <lane>: …` lines in its output as "lane verdict
# counts", read from the checkout's root: green where the lane booted (its
# target/e2e/<lane>/boot.txt says so), ran tests and none failed; red
# where it did not boot (its summary may be the last run's), passed fewer
# than none, or did not run (no summary), the tests that failed named from
# its target/e2e/<lane>/nextest.txt. Judged on the Mac the lane ran on, in
# its checkout: anywhere else every lane reads "did not boot".
lane_lines() {
  local lane passed flaky failed counts boot_file names
  sed -nE 's/^== ([a-z0-9-]+): ((-?[0-9]+) passed, ([0-9]+) flaky, ([0-9]+) failed.*)$/\1 \3 \4 \5 \2/p; s/^== ([a-z0-9-]+): (did not run.*)$/\1 0 0 0 \2/p' "$1" |
    while read -r lane passed flaky failed counts; do
      boot_file=target/e2e/$lane/boot.txt
      if ! grep -qs '^booted' "$boot_file"; then
        echo "$lane red did not boot ($boot_file)"
      elif ((failed == 0 && passed >= 0 && passed + flaky > 0)); then
        echo "$lane green $counts"
      else
        names=$(failed_names "target/e2e/$lane/nextest.txt")
        echo "$lane red $counts${names:+; $names}"
      fi
    done
}

# The tests a nextest output names as failed after its summary (FAIL,
# TIMEOUT, a signal; `TRY 2 FAIL` where a lane retried it), comma-joined;
# nothing where there are none.
failed_names() {
  sed -n '/^ *Summary \[/,$p' "$1" 2>/dev/null |
    sed -nE 's/^ *(TRY [0-9]+ )?(FAIL|TIMEOUT|SIG[A-Z]+) \[[^]]*\] (\([^)]*\) )?//p' | sort -u | paste -sd, - || true
}

# nextest's last summary in a run's output as "passed flaky failed", a
# test that passed on its retry flaky alone; nothing where there is none.
# A run cut short ("12/40 tests run") counts the tests it never ran as
# failed, so it is never read green.
nextest_counts() {
  local line passed flaky failed
  line=$(grep -sE '^ *Summary \[' "$1" | tail -1 || true)
  [[ -n $line ]] || return 0
  passed=$(grep -oE '[0-9]+ passed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
  flaky=$(grep -oE '[0-9]+ flaky' <<<"$line" | grep -oE '[0-9]+' || echo 0)
  failed=$(grep -oE '[0-9]+ (exec failed|failed|timed out)' <<<"$line" | grep -oE '^[0-9]+' | paste -sd+ - | bc || echo 0)
  if [[ $line =~ ([0-9]+)/([0-9]+)\ tests?\ run ]]; then
    failed=$((${failed:-0} + BASH_REMATCH[2] - BASH_REMATCH[1]))
  fi
  echo "$((passed - flaky)) $((flaky)) $((${failed:-0}))"
}
