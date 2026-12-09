# shellcheck shell=bash
# What the runs share, sourced by ci/run.sh and the browser tests' scripts
# (e2e/run.sh, e2e/full.sh): a results line's parts and its way to the log
# (docs/testing.md, The results log), and nextest's summary read.
#
# The log is E2E_RESULTS_LOG under the home folder, by default the
# checkout's folder's name with `-results.log`; from the development Mac
# E2E_RESULTS_HOST names the test machine's ssh alias, and E2E_RESULTS_LOG
# the log there. The caller sets `root`, the checkout's folder.

# A log on another machine needs its path there.
results_checked() {
  if [[ -n ${E2E_RESULTS_HOST:-} && -z ${E2E_RESULTS_LOG:-} ]]; then
    echo "E2E_RESULTS_HOST needs E2E_RESULTS_LOG, the log's path under that machine's home" >&2
    exit 2
  fi
}

# The date and time a line opens with.
stamp() {
  date '+%Y-%m-%d %H:%M'
}

# The branch a line names: CI_BRANCH, else the checkout's own, else "-"
# (a detached hash).
branch_of() {
  local branch=${CI_BRANCH:-$(git -C "$root" branch --show-current)}
  echo "${branch:--}"
}

# Lines from stdin to the results log, here or over ssh; one that does not
# get there is said and the run goes on.
to_log() {
  local log=${E2E_RESULTS_LOG:-Developer/$(basename "$root")-results.log}
  if [[ -n ${E2E_RESULTS_HOST:-} ]]; then
    # The log's path made here, quoted for the other side's shell.
    # shellcheck disable=SC2029
    ssh "$E2E_RESULTS_HOST" "cat >> ~/$(printf '%q' "$log")"
  else
    cat >>~/"$log"
  fi || echo "the results log not reached: its lines are in this output" >&2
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
