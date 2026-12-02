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
#   1      high: iphone, ipad, ipad-air, the     high: android, then
#          four desktop browsers at once         android-tablet
#   2      low: iphone-low, ipad-low,            low: android-low, then
#          ipad-air-low, firefox-low, chrome-low android-tablet-low
#   3      beta: the four at once                app: the Android app
#
# The halves are run.sh's (E2E_HALF). Run in a checkout of its own at the
# commit to test (the test machine's `<project>-ci`, the development Mac's
# spare checkout, never the maintainer's folder), in the background, its
# output to a file. Each lane's line goes into the results log
# (docs/testing.md, The results log) as its round ends, then the round's
# own line, then "full <half> done". The log is E2E_RESULTS_LOG under the
# home folder, by default this checkout's folder's name with
# `-results.log` (`<project>-ci-results.log` on the test machine); from the
# development Mac E2E_RESULTS_HOST names the test machine's ssh alias.
set -euo pipefail

half=${1:-}
if [[ ! $half =~ ^(test|dev)$ ]]; then
  echo "usage: e2e/full.sh test|dev" >&2
  exit 2
fi
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
hash=$(git rev-parse --short=8 HEAD)
log=${E2E_RESULTS_LOG:-Developer/$(basename "$root")-results.log}

# Lines to the results log, here or over ssh; one that does not get there
# is said and the run goes on.
to_log() {
  if [[ -n ${E2E_RESULTS_HOST:-} ]]; then
    ssh "$E2E_RESULTS_HOST" "cat >> ~/$log"
  else
    cat >>~/"$log"
  fi || echo "the results log not reached: its lines are in this output" >&2
}

# A round: its bar run, each lane's `== <lane>: …` line logged green or red
# by its failed count, then the round's line, whatever the bar found.
round() {
  local name=$1 bar=$2 out stamp
  shift 2
  out=$(mktemp)
  "$@" e2e/run.sh "$bar" >"$out" 2>&1 || true
  stamp=$(date '+%Y-%m-%d %H:%M')
  {
    sed -nE 's/^== ([a-z0-9-]+): (.* ([0-9]+) failed.*)$/\1 \3 \2/p' "$out" |
      while read -r lane failed counts; do
        if ((failed == 0)); then verdict=green; else verdict=red; fi
        echo "$stamp $hash $lane $half $verdict: $counts"
      done
    echo "$stamp $hash round $name $half done"
  } | to_log
  cat "$out"
  rm -f "$out"
}

if [[ $half == test ]]; then
  round "1 high" high env E2E_HALF=test
  round "2 low" low env E2E_HALF=test
  round "3 beta" beta env
else
  round "1 high" high env E2E_HALF=dev
  round "2 low" low env E2E_HALF=dev
  round "3 app" app env
fi
echo "$(date '+%Y-%m-%d %H:%M') $hash full $half done" | to_log
