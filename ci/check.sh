#!/usr/bin/env bash
# The checks a task passes before its commit (docs/development.md, The
# checks), in one command from the project's repo:
#
#   ci/check.sh
#
# cargo fmt's check, clippy on the workspace and on the browser half
# (wasm32, hydrate), the browser tests' crate's fmt and clippy where its
# folder changed, the app's (ci/lib.sh's ci_app) where its folder
# changed, and the JS and CSS lint where a path ci/lib.sh names
# changed: changed since the branch left main, committed or not, new
# files too (every file where there is no main to compare with). Its
# builds in ci/lib.sh's ci_check_target, never a CARGO_TARGET_DIR the
# caller set; each check's output in <that folder>/check/<check>.txt.
# Stops at the first check that fails, one line naming it, exit 1; green,
# one line naming what ran. Exits 2 on a wrong call. Plain bash 3.2 too.
set -euo pipefail

if (($# > 0)); then
  echo "usage: ci/check.sh, from the project's repo" >&2
  exit 2
fi
if ! root=$(git rev-parse --show-toplevel 2>/dev/null); then
  echo "ci/check.sh: run it from the project's repo" >&2
  exit 2
fi
cd "$root"
# shellcheck source=ci/lib.sh
source "$root/ci/lib.sh"
export CARGO_TARGET_DIR=$root/$ci_check_target
out_dir=$CARGO_TARGET_DIR/check
mkdir -p "$out_dir"

# The files changed since the branch left main, committed or not, and the
# new ones; every file where there is no main to compare with.
if base=$(git merge-base HEAD "$ci_remote/$ci_main" 2>/dev/null); then
  files=$(git diff --name-only "$base" && git ls-files --others --exclude-standard)
else
  files=$(git ls-files)
fi

# Whether a changed file matches one of the globs given.
touched() {
  local file glob
  while read -r file; do
    for glob in "$@"; do
      # shellcheck disable=SC2254 # a glob of ci/lib.sh's, matched as one
      case $file in
        $glob) return 0 ;;
      esac
    done
  done <<<"$files"
  return 1
}

# A command run in a folder of the project's.
inside() {
  (cd "$1" && shift && "$@")
}

# A check, its output kept: the first that fails ends the run.
ran=()
check() {
  local name=$1 out="$out_dir/$1.txt"
  shift
  if ! "$@" >"$out" 2>&1; then
    echo "ci/check.sh: red at $name: $* ($out)" >&2
    exit 1
  fi
  ran+=("$name")
}

check fmt cargo fmt --all -- --check
check clippy cargo clippy --workspace --all-targets -- -D warnings
check clippy-wasm cargo clippy ${ci_wasm_package:+-p "$ci_wasm_package"} --lib --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings
if [[ -n $ci_e2e ]] && touched "$ci_e2e/*"; then
  check e2e-fmt inside "$ci_e2e" cargo fmt --all -- --check
  check e2e-clippy inside "$ci_e2e" cargo clippy --all-targets -- -D warnings
fi
if [[ -n $ci_app ]] && touched "$ci_app/*"; then
  check app-fmt inside "$ci_app" cargo fmt --all -- --check
  check app-clippy inside "$ci_app" cargo clippy --workspace --all-targets -- -D warnings
fi
# The globs read as words, never matched against this folder's files.
read -r -a lint_globs <<<"$ci_lint_paths"
if ((${#lint_globs[@]} > 0)) && touched "${lint_globs[@]}"; then
  check lint npm run lint
fi
echo "ci/check.sh: green: ${ran[*]}"
