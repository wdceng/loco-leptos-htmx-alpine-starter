#!/usr/bin/env bash
# The runs a push starts (docs/testing.md, The watcher), so none is left
# to a session's memory. Run every 2 minutes by launchd on the run Mac
# (ci/watch.plist), from main's copy, in the run Mac's checkout:
#
#   git show origin/main:ci/watch.sh > /tmp/<name>-watch.sh && bash /tmp/<name>-watch.sh origin/main
#
# Each pass fetches origin and starts ci/run.sh, from the hash's own copy,
# on the oldest tip of a task's branch (e<N>t<M>…) or the instruction
# files' (claude-…) that has no verdict, or one waiting for its lane
# note's filter (a run by hand of another filter came first), that main
# does not hold, and that
# this watcher never started (target/ci/watch-tried.txt, so a start that
# fails is not tried again every pass). One run a pass, its output in
# target/ci/watch-<hash>.txt; none while a run holds the checkout's lock,
# none on battery where ci/lib.sh's ci_battery says wait, none on another
# Mac. A pass that starts no run audits main's advisories, once a day.
# It never merges. Exits 2 on a wrong call. Plain bash 3.2 too.
set -euo pipefail
# The runs' builds in the checkout's own target/, never a folder the
# caller's settings name.
unset CARGO_TARGET_DIR

rev=${1:-}
if [[ -z $rev ]] || (($# > 1)); then
  echo "usage: ci/watch.sh <the revision its ci/lib.sh comes from>, from the run Mac's checkout" >&2
  exit 2
fi
if ! root=$(git rev-parse --show-toplevel 2>/dev/null); then
  echo "ci/watch.sh: run it from the run Mac's checkout" >&2
  exit 2
fi
cd "$root"
if ! git fetch -q --prune origin 2>/dev/null; then
  echo "ci/watch.sh: origin not fetched" >&2
  exit 1
fi
if ! lib=$(git show "$rev:ci/lib.sh" 2>/dev/null); then
  echo "ci/watch.sh: no ci/lib.sh at $rev" >&2
  exit 2
fi
# shellcheck source=ci/lib.sh
source /dev/stdin <<<"$lib"

if ! on_run_mac; then
  echo "$(stamp) on $(mac_of), the runs are on $ci_run_mac: nothing started"
  exit 0
fi
if [[ $ci_battery == wait ]] && pmset -g batt 2>/dev/null | head -1 | grep -q "'Battery Power'"; then
  echo "$(stamp) on battery: nothing started, waiting for power"
  exit 0
fi
# A live run holds the lock (shlock -f exits 0): the next pass looks again.
lock=$root/target/ci/run.pid
if [[ -e $lock ]] && /usr/bin/shlock -f "$lock" 2>/dev/null; then
  exit 0
fi
mkdir -p "$root/target/ci"
tried=$root/target/ci/watch-tried.txt
touch "$tried"

while read -r full ref; do
  branch=${ref#refs/remotes/origin/}
  [[ $branch =~ ^e[0-9]+t[0-9]+ || $branch =~ ^claude- ]] || continue
  hash=$(git rev-parse --short=8 "$full")
  case $(verdict_of "$hash") in
    "" | waiting:*) ;;
    *) continue ;;
  esac
  ! git merge-base --is-ancestor "$full" "origin/$ci_main" || continue
  ! grep -qx "$hash" "$tried" || continue
  echo "$hash" >>"$tried"
  copy=${TMPDIR:-/tmp}/$(basename "$root")-run-$hash.sh
  if ! git show "$hash:ci/run.sh" >"$copy" 2>/dev/null; then
    echo "$(stamp) $hash $branch: no ci/run.sh at it, not started"
    continue
  fi
  echo "$(stamp) $hash $branch: run started"
  status=0
  bash "$copy" "$hash" "$branch" </dev/null >"$root/target/ci/watch-$hash.txt" 2>&1 || status=$?
  echo "$(stamp) $hash $branch: run ended, exit $status"
  exit 0
done < <(git for-each-ref --sort=committerdate --format='%(objectname) %(refname)' refs/remotes/origin/)

# No run this pass: main's advisories, the day's first such pass alone,
# so a quiet main is audited between pushes. Its day written first (a
# failing audit waits for the next day), main's tip in a worktree of its
# own, the checkout's tree untouched; a line in the log, no mark.
day=$(date '+%Y-%m-%d')
daily=$root/target/ci/advisories-day.txt
if [[ $(cat "$daily" 2>/dev/null || true) != "$day" ]]; then
  echo "$day" >"$daily"
  hash=$(git rev-parse --short=8 "origin/$ci_main")
  branch=$ci_main
  where=$(mac_of)
  tree=$root/target/ci/advisories-main
  git worktree remove --force "$tree" 2>/dev/null || true
  if git worktree add -q --detach "$tree" "$hash" 2>/dev/null; then
    (cd "$tree" && advisories "$root/target/ci/advisories-$day.txt") || true
    git worktree remove --force "$tree" 2>/dev/null || true
  else
    echo "$(stamp) $hash $branch: no worktree for its advisories"
  fi
fi
