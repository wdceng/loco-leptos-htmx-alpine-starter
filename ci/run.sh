#!/usr/bin/env bash
# A commit's runs, by its hash (docs/testing.md, The runs at a hash), from
# the checkout of its own as the working folder, launched from the hash's
# own copy, so a run waiting on the lock never runs a script another
# checkout changed under it:
#
#   git show <hash>:ci/run.sh > /tmp/<name>-run-<hash>.sh && bash /tmp/<name>-run-<hash>.sh <hash> <branch> [flags]
#
#   --app, --no-app             the app's Rust tests run, or not; else they
#                               run where the app's folder differs from
#                               origin/main since the branch left it
#   --lane none|all|<filter>    the project's browser lane (e2e/run.sh),
#                               its line the lane's own; by default the
#                               hash's ci-lane note's filter where the
#                               branch changed a browser path (red where
#                               it has none), else none
#   --carried-from <hash> <why> no tests run: the suite's line carried
#                               from an earlier hash marked green by a run
#                               of its own (never a carry), its ancestor,
#                               with only docs and tests changed since
#                               (ci/lib.sh's ci_carry_paths), onto a hash
#                               no run marked red, and why; the advisories
#                               audited
#
# The lane and the app's folder are ci/lib.sh's values; a project with
# neither refuses its flag. One run a checkout at a time, the next waiting
# on the lock. The hash and main fetched from origin and the hash checked
# out, the hash's npm packages installed, then the workspace's suite, the
# lint, the app's Rust tests, the advisories and the lane, each run
# whatever the one before found,
# its output kept in target/ci/<hash>/ and its line in the results log
# (ci/lib.sh). A run, or a carry, marks the hash's verdict on it last
# (`git notes --ref=ci`), which ci/merge.sh reads: the lines of every run
# at the hash, a rerun of a part and filter in place of its earlier line;
# red while one is red, waiting while a browser change's lane note's
# filter has not run. Every start that fails
# (the wrong Mac, a tool missing, the lock, the checkout with changes, the
# fetch or the checkout, npm ci) is one red `run` line, no mark, and
# nothing after it. CI_LOCK_POLL is the seconds between two looks at the
# lock (20; the tests' 1). Plain bash 3.2 too. Exits 1 when a line is red,
# a carry is refused or the mark is not made, 2 on a wrong call.
set -euo pipefail
# The builds in the checkout's own target/, never a folder the caller's
# settings name.
unset CARGO_TARGET_DIR

usage() {
  echo "usage: ci/run.sh <hash> <branch> [--app|--no-app] [--lane none|all|<filter>] [--carried-from <hash> <why>], from its checkout" >&2
  exit 2
}
hash=${1:-} branch=${2:-} app='' lane=none from='' why=''
[[ -n $hash && -n $branch ]] || usage
shift 2
while (($# > 0)); do
  case $1 in
    --app) app=1 ;;
    --no-app) app=0 ;;
    --lane)
      [[ -n ${2:-} ]] || usage
      lane=$2
      shift
      ;;
    --carried-from)
      # The reason is every word after the hash, as a shell over ssh splits it.
      from=${2:-}
      shift 2 || usage
      why=$*
      [[ -n $from && -n $why ]] || usage
      break
      ;;
    *) usage ;;
  esac
  shift
done
if ! root=$(git rev-parse --show-toplevel 2>/dev/null); then
  echo "ci/run.sh: run it from its checkout, the working folder a git repo" >&2
  exit 2
fi
cd "$root"
# The hash's own lib, before its checkout.
given=$hash
if ! hash=$(git rev-parse -q --verify --short=8 "$given^{commit}") || ! lib=$(git show "$hash:ci/lib.sh"); then
  echo "ci/run.sh: $given is not in $root: fetch it first" >&2
  exit 2
fi
# shellcheck source=ci/lib.sh
source /dev/stdin <<<"$lib"
if [[ $app == 1 && -z $ci_app ]]; then
  echo "ci/run.sh: --app, but no app in ci/lib.sh (ci_app)" >&2
  exit 2
fi
if [[ $lane != none && -z $ci_lane ]]; then
  echo "ci/run.sh: --lane, but no lane in ci/lib.sh (ci_lane)" >&2
  exit 2
fi
where=$(mac_of)
name=$(basename "$root")
red=0

# A start that failed: its red `run` line, and nothing after it.
refused() {
  line run red "did not run: $1"
  exit 1
}

on_run_mac || refused "on $where, the runs are on $ci_run_mac (ci/lib.sh)"

# The run lines the hash's mark keeps: an earlier run's, this run's taking
# the place of one of the same part and filter (`latest_lines`), so a
# later run of another filter never hides an earlier one's failure; an
# earlier "its lane not run" gone once this run ran a lane.
lane_not_run='a browser change, its lane not run'
kept_lines() {
  {
    git notes --ref=ci show "$hash" 2>/dev/null | sed '1,/^$/d' |
      awk -v lane="$lane" -v gone=" red: $lane_not_run" 'lane == "none" || !index($0, gone)' || true
    printf '%s' "$ci_said"
  } | latest_lines
}

# The hash's verdict marked on it, `<verdict>: <what>` then the lines
# that gave it.
mark() {
  if ! printf '%s\n\n%s\n' "$1" "$2" |
    git -c user.name=ci/run.sh -c user.email=ci@localhost notes --ref=ci add -f -F - "$hash" >/dev/null 2>&1; then
    echo "ci/run.sh: the verdict not marked on $hash" >&2
    exit 1
  fi
}

# A carried line: only from a hash a run of its own marked green; the
# line and the advisories once the hash is checked out (below).
if [[ -n $from ]]; then
  if ! carried=$(git rev-parse -q --verify --short=8 "$from^{commit}"); then
    echo "ci/run.sh: $from is not in $root" >&2
    exit 2
  fi
  case $(verdict_of "$carried") in
    "green: carried "*)
      echo "ci/run.sh: $carried is itself carried: carry from the hash it names" >&2
      exit 1
      ;;
    green:*) ;;
    *)
      echo "ci/run.sh: $carried is not marked green: nothing to carry" >&2
      exit 1
      ;;
  esac
  # Only to a later commit, never over a run's own failure, and only
  # where nothing but docs and tests changed since (ci/lib.sh's
  # ci_carry_paths).
  if ! git merge-base --is-ancestor "$carried" "$hash"; then
    echo "ci/run.sh: $carried is not an ancestor of $hash: nothing to carry" >&2
    exit 1
  fi
  case $(verdict_of "$hash") in
    red:*)
      echo "ci/run.sh: $hash is marked red: a carry never covers it" >&2
      exit 1
      ;;
  esac
  # The globs read as words, never matched against this folder's files.
  read -r -a carry_globs <<<"$ci_carry_paths"
  # Both sides of a rename: a file moved into docs/ leaves its old path.
  outside=$(git diff --no-renames --name-only "$carried" "$hash" | not_matching "${carry_globs[@]}" | paste -sd' ' -)
  if [[ -n $outside ]]; then
    echo "ci/run.sh: $hash changes more than docs and tests since $carried: $outside" >&2
    exit 1
  fi
fi

missing=()
for tool in cargo cargo-nextest cargo-audit npm node bc; do
  command -v "$tool" >/dev/null || missing+=("$tool")
done
((${#missing[@]} == 0)) || refused "not on the PATH: ${missing[*]} (a login shell has them: bash -lc)"

# The lock: taken, or waited on while a live run holds it; one that cannot
# be made at all is a failed start. shlock reads a missing file as held.
lock=$root/target/ci/run.pid
mkdir -p "$root/target/ci" 2>/dev/null || true
until /usr/bin/shlock -p $$ -f "$lock" 2>/dev/null; do
  if [[ ! -e $lock ]] || ! /usr/bin/shlock -f "$lock" 2>/dev/null; then
    # No live run holds it (its run just ended, or it cannot be made).
    /usr/bin/shlock -p $$ -f "$lock" 2>/dev/null || refused "the lock $lock could not be taken"
    break
  fi
  sleep "${CI_LOCK_POLL:-20}"
done
trap 'rm -f "$lock"' EXIT

# A long step's command, waited on in the background, so a TERM or a
# Ctrl-C reaches the trap at once: the command stopped and waited for
# before the lock goes, never left running beside the next run; the hash
# left unmarked.
step=
in_step() {
  local status=0
  "$@" &
  step=$!
  wait "$step" || status=$?
  step=
  return "$status"
}
stopped() {
  if [[ -n $step ]]; then
    kill -TERM "$step" 2>/dev/null || true
    wait "$step" 2>/dev/null || true
  fi
  echo "ci/run.sh: stopped, $hash left unmarked" >&2
  exit 130
}
trap stopped INT TERM

# The app's tests in its folder, the shell replaced by cargo, so the step's
# process is the one a TERM reaches.
app_tests() {
  cd "$ci_app" && exec cargo nextest run --no-fail-fast
}

git diff --quiet HEAD || refused "the checkout has changes; run in a checkout of its own"
if ! git fetch -q origin "$branch" "$ci_main" || ! git checkout -q --force --detach "$hash"; then
  refused "the fetch or the checkout of $hash failed"
fi
out_dir=$root/target/ci/$hash
mkdir -p "$out_dir"

# A run's output file.
kept() {
  echo "$out_dir/$1.txt"
}

# A carry: the suite's line from the hash checked above, the advisories
# audited afresh here, as at every hash.
if [[ -n $from ]]; then
  line suite carried "from $carried, $why"
  advisories "$(kept advisories)"
  if ((red)); then
    mark "red: advisories, carried from $carried, $why" "$(kept_lines)"
  else
    mark "green: carried from $carried, $why" "$(kept_lines)"
  fi
  exit "$red"
fi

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
    names=$(failed_names "$out")
    line "$run" red "$counts${names:+; $names} ($out)"
  fi
}

# The app's tests run after a change in its folder or in a file outside it
# that they read (ci/lib.sh's ci_app_sources), or on --app; never where
# the project has no app.
app_changed() {
  case $app in
    1) return 0 ;;
    0) return 1 ;;
  esac
  [[ -n $ci_app ]] || return 1
  local base sources
  base=$(git merge-base "origin/$ci_main" HEAD 2>/dev/null) || return 0
  git diff --quiet "$base" HEAD -- "$ci_app/" || return 0
  [[ -n ${ci_app_sources:-} ]] || return 1
  # The globs read as words, never matched against this folder's files.
  read -r -a sources <<<"$ci_app_sources"
  any_matches "${sources[@]}" <<<"$(git diff --name-only "$base" HEAD)"
}

# Whether the branch changed a browser path (ci/lib.sh's ci_browser_paths)
# since it left main.
browser_changed() {
  local base globs
  [[ -n $ci_lane && -n $ci_browser_paths ]] || return 1
  base=$(git merge-base "origin/$ci_main" HEAD 2>/dev/null) || return 1
  # The globs read as words, never matched against this folder's files.
  read -r -a globs <<<"$ci_browser_paths"
  any_matches "${globs[@]}" <<<"$(git diff --name-only "$base" HEAD)"
}

# The hash's own npm packages first: the suite reads them too (its Alpine
# test), so a run never tests one hash with another's node_modules.
out=$(kept npm)
in_step npm ci --no-audit --no-fund >"$out" 2>&1 || refused "npm ci failed ($out)"

out=$(kept suite)
status=0
in_step env TEST_DATABASE_URL="${TEST_DATABASE_URL:-"sqlite:///tmp/$name-test.sqlite?mode=rwc"}" \
  cargo nextest run --workspace >"$out" 2>&1 || status=$?
tested suite "$out" "$status"

out=$(kept lint)
status=0
in_step npm run lint >"$out" 2>&1 || status=$?
passed=$(sed -nE 's/^ℹ pass ([0-9]+)$/\1/p' "$out" | tail -1)
failed=$(sed -nE 's/^ℹ fail ([0-9]+)$/\1/p' "$out" | tail -1)
if ((status == 0)) && [[ -n $passed ]]; then
  line lint green "$passed passed, 0 flaky, ${failed:-0} failed"
else
  # The failing JS tests by name, as node's runner marks them ("✖ <name>
  # (1.2ms)"), each once.
  names=$(sed -nE 's/^ *✖ (.+) \([0-9.]+m?s\)$/\1/p' "$out" | sort -u | paste -sd, - || true)
  line lint red "${passed:-0} passed, 0 flaky, ${failed:-0} failed, exit $status${names:+; $names} ($out)"
fi

if app_changed; then
  out=$(kept app)
  status=0
  in_step app_tests >"$out" 2>&1 || status=$?
  tested app "$out" "$status"
fi

advisories "$(kept advisories)"

# A browser change is green only with its own lane run: the tests its
# ci-lane note names where no --lane was given, else a red line. The notes
# fetched here, after the suite, so one added after the push still counts.
if [[ $lane == none ]] && browser_changed; then
  git fetch -q origin "+refs/notes/ci-lane:refs/notes/ci-lane" 2>/dev/null || true
  lane=$(git notes --ref=ci-lane show "$hash" 2>/dev/null | head -1 || true)
  if [[ -z $lane || $lane == none ]]; then
    lane=none
    line "$ci_lane" red "$lane_not_run: name its tests, git notes --ref=ci-lane add -m '<part of a test's name>' $hash"
  fi
fi

# The project's lane, its whole or a filter's tests: the lane's own line,
# a filter named in it.
if [[ $lane != none ]]; then
  out=$(kept "$ci_lane")
  status=0
  if [[ $lane == all ]]; then
    in_step e2e/run.sh "$ci_lane" >"$out" 2>&1 || status=$?
  else
    in_step e2e/run.sh "$ci_lane" "$lane" >"$out" 2>&1 || status=$?
  fi
  lanes=$(lane_lines "$out")
  if [[ -z $lanes ]]; then
    line "$ci_lane" red "did not run, the lane said no word, exit $status ($out)"
  fi
  while read -r ran verdict counts; do
    [[ -n $ran ]] || continue
    [[ $lane == all ]] || counts="$counts; filter $lane"
    [[ $verdict == green ]] || counts="$counts ($out)"
    line "$ran" "$verdict" "$counts"
  done <<<"$lanes"
fi

# The filter a browser change's lane note names, where no kept line ran
# it yet (a run by hand of another filter came first); nothing otherwise.
waiting_for() {
  local wanted
  browser_changed || return 0
  git fetch -q origin "+refs/notes/ci-lane:refs/notes/ci-lane" 2>/dev/null || true
  wanted=$(git notes --ref=ci-lane show "$hash" 2>/dev/null | head -1 || true)
  [[ -n $wanted && $wanted != none ]] || return 0
  awk -v want="$wanted" "$ci_filter_of"' NF {
      filter = filter_of($0)
      if (want == "all" && filter == "" && $5 !~ /^(suite|lint|app|advisories)$/) found = 1
      if (want != "all" && filter == want) found = 1
    }
    END { exit !found }' <<<"$1" || echo "$wanted"
}

# The verdict, and the runs that gave it, marked on the hash: red while a
# kept line is red, waiting while the lane note's filter has not run.
lines=$(kept_lines)
ran=$(awk "$ci_filter_of"' NF {
    filter = filter_of($0)
    print $5 (filter == "" ? "" : " (" filter ")")
  }' <<<"$lines" | paste -sd, - | sed 's/,/, /g')
pending=$(waiting_for "$lines")
if awk '$7 == "red:" { found = 1 } END { exit !found }' <<<"$lines"; then
  mark "red: $ran" "$lines"
elif [[ -n $pending ]]; then
  mark "waiting: $ran; the lane note's filter $pending not run" "$lines"
else
  mark "green: $ran" "$lines"
fi
exit "$red"
