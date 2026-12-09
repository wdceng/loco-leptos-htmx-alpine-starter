#!/usr/bin/env bash
# A full run of the browser tests, this Mac's half (the maintainer's call,
# 2026-12-01; as an islands app on this stack runs its own):
#
#   e2e/full.sh test|dev
#
# Three rounds, each Mac going on to its next as soon as its own half of a
# round is done, never waiting for the other:
#
#   round  test machine                          development Mac
#   1      high: iphone, ipad-air, the four      high: android, then
#          desktop browsers at once              android-tablet
#   2      low: iphone-low, ipad-air-low,        low: android-low, then
#          firefox-low, chrome-low               android-tablet-low
#   3      beta: the four at once                apps: app-android-17,
#                                                then app-ios-27, then
#                                                app-ipad-27
#
# The halves are run.sh's (E2E_HALF). Run in a checkout of its own at the
# commit to test (the test machine's `<project>-ci`, the development Mac's
# spare checkout, never the maintainer's folder), in the background, its
# output to a file as it goes. Each lane's line goes into the results log
# (docs/testing.md, The results log) as its round ends: green where it ran
# tests and none failed, red otherwise, a lane that ran none included;
# then the round's own line with run.sh's exit, red where no lane said a
# word; then "full <half> done". The log is E2E_RESULTS_LOG under the home
# folder, by default this checkout's folder's name with `-results.log`
# (`<project>-ci-results.log` on the test machine); from the development
# Mac E2E_RESULTS_HOST names the test machine's ssh alias, and
# E2E_RESULTS_LOG the log there. The branch on each line is CI_BRANCH,
# else the checkout's own, else "-" (a detached hash). On the test half, Safari and its
# Technology Preview are quit first (a lane refuses while either is open),
# unless another run of the browser tests drives them.
set -euo pipefail

half=${1:-}
if [[ ! $half =~ ^(test|dev)$ ]]; then
  echo "usage: e2e/full.sh test|dev" >&2
  exit 2
fi
if [[ -n ${E2E_RESULTS_HOST:-} && -z ${E2E_RESULTS_LOG:-} ]]; then
  echo "E2E_RESULTS_HOST needs E2E_RESULTS_LOG, the log's path under that machine's home" >&2
  exit 2
fi
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
hash=$(git rev-parse --short=8 HEAD)
branch=${CI_BRANCH:-$(git branch --show-current)}
branch=${branch:--}
log=${E2E_RESULTS_LOG:-Developer/$(basename "$root")-results.log}

# Lines to the results log, here or over ssh; one that does not get there
# is said and the run goes on.
to_log() {
  if [[ -n ${E2E_RESULTS_HOST:-} ]]; then
    # The log's path made here, quoted for the other side's shell.
    # shellcheck disable=SC2029
    ssh "$E2E_RESULTS_HOST" "cat >> ~/$(printf '%q' "$log")"
  else
    cat >>~/"$log"
  fi || echo "the results log not reached: its lines are in this output" >&2
}

# The bar running now, stopped with this script: a TERM or a Ctrl-C reaches
# it, never left running alone.
child=
shown=
out=
stop() {
  if [[ -n $child ]]; then
    kill -TERM "$child" 2>/dev/null || true
    wait "$child" 2>/dev/null || true
  fi
  [[ -z $shown ]] || kill "$shown" 2>/dev/null || true
  rm -f "$out"
  exit 130
}
trap stop INT TERM

# A round: its bar run, its output shown as it comes and kept, each lane's
# `== <lane>: …` line logged green or red, then the round's line with
# run.sh's exit, whatever the bar found.
round() {
  local name=$1 bar=$2 status=0 stamp lines lane passed flaky failed counts verdict
  shift 2
  out=$(mktemp)
  "$@" e2e/run.sh "$bar" >"$out" 2>&1 &
  child=$!
  tail -n +1 -f "$out" &
  shown=$!
  wait "$child" || status=$?
  child=
  # tail's last read, a second at most behind the file, then it stops.
  sleep 1
  kill "$shown" 2>/dev/null || true
  wait "$shown" 2>/dev/null || true
  shown=
  stamp=$(date '+%Y-%m-%d %H:%M')
  # A lane that did not run (no summary) is red, as any lane that ran none.
  lines=$(sed -nE 's/^== ([a-z0-9-]+): ((-?[0-9]+) passed, ([0-9]+) flaky, ([0-9]+) failed.*)$/\1 \3 \4 \5 \2/p; s/^== ([a-z0-9-]+): (did not run.*)$/\1 0 0 0 \2/p' "$out")
  {
    while read -r lane passed flaky failed counts; do
      [[ -n $lane ]] || continue
      if ((failed == 0 && passed + flaky > 0)); then verdict=green; else verdict=red; fi
      echo "$stamp $hash $branch $lane $half $verdict: $counts"
    done <<<"$lines"
    if [[ -z $lines ]]; then
      echo "$stamp $hash $branch round $half red: $name, no lane ran, exit $status"
    else
      echo "$stamp $hash $branch round $half done: $name, exit $status"
    fi
  } | to_log
  rm -f "$out"
  out=
}

# Safari and its Technology Preview quit on the test half, unless another
# run of the browser tests drives them.
if [[ $half == test ]] && ! pgrep -f 'e2e/run.sh' >/dev/null; then
  for app in Safari "Safari Technology Preview"; do
    osascript -e "quit app \"$app\"" >/dev/null 2>&1 || true
  done
fi

if [[ $half == test ]]; then
  round "1 high" high env E2E_HALF=test
  round "2 low" low env E2E_HALF=test
  round "3 beta" beta env
else
  round "1 high" high env E2E_HALF=dev
  round "2 low" low env E2E_HALF=dev
  round "3 apps" apps env
fi
echo "$(date '+%Y-%m-%d %H:%M') $hash $branch full $half done" | to_log
