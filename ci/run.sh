#!/usr/bin/env bash
# A commit's runs at the checkout's hash (docs/testing.md, The runs at a
# hash):
#
#   ci/run.sh [branch]
#
# the hash's npm packages installed first (a failed install a red `run`
# line, and nothing after it), then the suite, the lint, the app's Rust
# tests after a change in src-tauri/, and the advisories, each run
# whatever the one before found, its output
# kept by hash (CI_OUT, /tmp by default) and its line in the results log
# (ci/lib.sh). Run in a checkout of its own, the hash checked out first,
# never the maintainer's folder. The branch names the lines (else
# CI_BRANCH, the checkout's own, "-"). CI_APP=1 or 0 runs the app's tests
# or not; else they run where src-tauri/ differs from origin/main, or
# where there is no origin/main to compare with. Where the line says it
# ran: "dev" when the log is another machine's (E2E_RESULTS_HOST), else
# "test". Exits 1 when a line is red.
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
# shellcheck source=ci/lib.sh
source "$root/ci/lib.sh"
results_checked
[[ -z ${1:-} ]] || CI_BRANCH=$1
branch=$(branch_of)
hash=$(git rev-parse --short=8 HEAD)
if ! git diff --quiet HEAD; then
  echo "ci/run.sh: the checkout has changes; run at a clean hash" >&2
  exit 2
fi
missing=()
for tool in cargo cargo-nextest cargo-audit npm node bc; do
  command -v "$tool" >/dev/null || missing+=("$tool")
done
if ((${#missing[@]} > 0)); then
  echo "ci/run.sh: not on the PATH: ${missing[*]} (a login shell has them: zsh -lc)" >&2
  exit 2
fi
where="test"
[[ -z ${E2E_RESULTS_HOST:-} ]] || where="dev"
out_dir=${CI_OUT:-/tmp}
mkdir -p "$out_dir"
name=$(basename "$root")
red=0

# A run's line, to the log and to this output.
line() {
  local text
  text="$(stamp) $hash $branch $1 $where $2: $3"
  [[ $2 == green ]] || red=1
  echo "$text"
  echo "$text" | to_log
}

# A run's output file.
kept() {
  echo "$out_dir/$name-$1-$hash.log"
}

# A nextest run's line from its output and exit: green where it ran tests,
# none failed and it exited 0; a red one names the tests that failed.
tested() {
  local run=$1 out=$2 status=$3 counts passed flaky failed names
  counts=$(nextest_counts "$out")
  if [[ -z $counts ]]; then
    line "$run" red "did not run, nextest left no summary ($out)"
    return 0
  fi
  read -r passed flaky failed <<<"$counts"
  counts="$passed passed, $flaky flaky, $failed failed"
  if ((status == 0 && failed == 0 && passed + flaky > 0)); then
    line "$run" green "$counts"
  else
    names=$(sed -n '/^ *Summary \[/,$p' "$out" | sed -nE 's/^ *(FAIL|TIMEOUT|SIG[A-Z]+) \[[^]]*\] (\([^)]*\) )?//p' | sort -u | paste -sd, - || true)
    line "$run" red "$counts${names:+; $names} ($out)"
  fi
}

# The app's tests run after a change in src-tauri/.
app_changed() {
  case ${CI_APP:-} in
    1) return 0 ;;
    0) return 1 ;;
  esac
  local base
  base=$(git merge-base origin/main HEAD 2>/dev/null) || return 0
  ! git diff --quiet "$base" HEAD -- src-tauri/
}

# The hash's own npm packages first: the suite reads them too (its Alpine
# test), so a run never tests one hash with another's node_modules.
out=$(kept npm)
if ! npm ci --no-audit --no-fund >"$out" 2>&1; then
  line run red "did not run: npm ci failed ($out)"
  exit 1
fi

out=$(kept suite)
status=0
TEST_DATABASE_URL=${TEST_DATABASE_URL:-"sqlite:///tmp/$name-test.sqlite?mode=rwc"} \
  cargo nextest run >"$out" 2>&1 || status=$?
tested suite "$out" "$status"

out=$(kept lint)
status=0
npm run lint >"$out" 2>&1 || status=$?
passed=$(sed -nE 's/^ℹ pass ([0-9]+)$/\1/p' "$out" | tail -1)
failed=$(sed -nE 's/^ℹ fail ([0-9]+)$/\1/p' "$out" | tail -1)
if ((status == 0)) && [[ -n $passed ]]; then
  line lint green "$passed passed, 0 flaky, ${failed:-0} failed"
else
  line lint red "${passed:-0} passed, 0 flaky, ${failed:-0} failed, exit $status ($out)"
fi

if app_changed; then
  out=$(kept app)
  status=0
  (cd src-tauri && cargo nextest run --no-fail-fast) >"$out" 2>&1 || status=$?
  tested app "$out" "$status"
fi

out=$(kept advisories)
status=0
node security/advisories.mjs >"$out" 2>&1 || status=$?
last=$(tail -1 "$out")
if ((status == 0)) && [[ $last == "green: "* ]]; then
  line advisories green "${last#green: }"
elif [[ $last == "red: "* ]]; then
  line advisories red "${last#red: } ($out)"
else
  line advisories red "no answer, exit $status ($out)"
fi

exit "$red"
