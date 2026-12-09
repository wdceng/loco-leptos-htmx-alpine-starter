#!/usr/bin/env bash
# A green hash merged (docs/testing.md, Merging), the one way main and an
# epic's branch move, run from the project's repo:
#
#   ci/merge.sh <hash> <source-branch> <target-branch>
#
# A task's branch merges into its epic's (e2t7s2-words into e2-words), an
# epic's, or the instruction files' (claude-words), into main (ci/lib.sh's
# ci_main). Refused (exit 1, one line why,
# nothing merged) unless the hash is the source's tip on the remote and
# its verdict is green: its own mark, fetched from the run Mac's checkout,
# or, for a merge that changed nothing (its tree its second parent's, as
# an epic's merge of a task), that parent's. An epic's branch not on the
# remote yet is made there from main first. Merged in a temporary
# worktree (--no-ff --no-edit), the target pushed, then read back holding
# the hash; then a task's or the instruction files' branch deleted on the
# remote, here and in the run Mac's checkout, an epic's kept, and the
# worktree removed. A cleanup
# that fails is said and the rest goes on. Exits 0 only after a merge read
# back, 2 on a wrong call. Plain bash 3.2 too.
set -euo pipefail

usage() {
  echo "usage: ci/merge.sh <hash> <source-branch> <target-branch>, from the project's repo" >&2
  exit 2
}
(($# == 3)) || usage
hash=$1 source=$2 target=$3
for name in "$source" "$target"; do
  git check-ref-format --branch "$name" >/dev/null 2>&1 || usage
done
if ! root=$(git rev-parse --show-toplevel 2>/dev/null); then
  echo "ci/merge.sh: run it from the project's repo" >&2
  exit 2
fi
cd "$root"
# shellcheck source=ci/lib.sh
source "$root/ci/lib.sh"

# Nothing merged: the one line why.
refused() {
  echo "ci/merge.sh: $hash not merged: $1" >&2
  exit 1
}

# A cleanup step that failed, said; the rest goes on.
left() {
  echo "ci/merge.sh: $1" >&2
}

# The shape: a task into its own epic's branch; an epic's, or the
# instruction files' (claude-words), into main.
if [[ $target == "$ci_main" ]]; then
  [[ $source =~ ^e[0-9]+- || $source =~ ^claude- ]] || refused "only an epic's branch (e<N>-words) or the instruction files' (claude-words) merges into $ci_main"
elif [[ $target =~ ^e([0-9]+)- ]]; then
  epic=${BASH_REMATCH[1]}
  [[ $source =~ ^e${epic}t[0-9]+ ]] || refused "only a task of epic $epic (e${epic}t<M>-words) merges into $target"
else
  refused "$target is neither $ci_main nor an epic's branch"
fi

git fetch -q "$ci_remote" "$source" "$ci_main" 2>/dev/null || refused "$source or $ci_main not fetched from $ci_remote"
full=$(git rev-parse -q --verify "$hash^{commit}") || refused "not in $root"
hash=$(git rev-parse --short=8 "$full")
tip=$(git rev-parse "refs/remotes/$ci_remote/$source")
[[ $tip == "$full" ]] || refused "the tip of $source is $(git rev-parse --short=8 "$tip")"

# The verdicts, from the run Mac's checkout: here, or over ssh.
if on_run_mac; then
  runs=$HOME/$ci_run_repo
else
  runs=$(alias_of "$ci_run_mac"):$ci_run_repo
fi
git fetch -q "$runs" "+refs/notes/ci:refs/notes/ci" 2>/dev/null || refused "no verdicts fetched from $runs"
verdict=$(verdict_of "$hash")
if [[ -z $verdict && $(git rev-parse "$hash^{tree}") == "$(git rev-parse -q --verify "$hash^2^{tree}" || true)" ]]; then
  verdict=$(verdict_of "$hash^2")
fi
case $verdict in
  green:*) ;;
  "") refused "unmarked, no run's verdict on it" ;;
  *) refused "its verdict is ${verdict%%:*}" ;;
esac

# An epic's branch not on the remote yet (its epic just started), made
# there from main; one here alone is set aside where main holds it all,
# a refusal where it holds commits main lacks.
heads=$(git ls-remote --heads "$ci_remote" "refs/heads/$target" 2>/dev/null) || refused "$ci_remote not reached"
if [[ -z $heads ]]; then
  [[ $target != "$ci_main" ]] || refused "$ci_main is not on $ci_remote"
  if git show-ref -q --verify "refs/heads/$target"; then
    extra=$(git rev-list --abbrev-commit --abbrev=8 "refs/remotes/$ci_remote/$ci_main..refs/heads/$target" | paste -sd, -)
    [[ -z $extra ]] || refused "$target, here alone, holds commits $ci_main lacks: $extra"
    echo "ci/merge.sh: $target here alone, all in $ci_main: set aside"
  fi
  git push -q "$ci_remote" "refs/remotes/$ci_remote/$ci_main:refs/heads/$target" 2>/dev/null || refused "$target not made on $ci_remote"
  echo "ci/merge.sh: $target made on $ci_remote from $ci_main"
fi
git fetch -q "$ci_remote" "$target" 2>/dev/null || refused "$target not fetched from $ci_remote"

# The merge, in a worktree of its own, removed on every way out.
worktree=$(mktemp -d "${TMPDIR:-/tmp}/merge.XXXXXX")
trap 'git worktree remove --force "$worktree" 2>/dev/null || rm -rf "$worktree"' EXIT
git worktree add -q --detach "$worktree" "refs/remotes/$ci_remote/$target" 2>/dev/null || refused "no worktree made at $worktree"
message="Merge branch '$source'"
[[ $target == "$ci_main" ]] || message="$message into $target"
if ! git -C "$worktree" merge -q --no-ff --no-edit -m "$message" "$full" >/dev/null 2>&1; then
  git -C "$worktree" merge --abort 2>/dev/null || true
  refused "it does not merge cleanly into $target"
fi
git -C "$worktree" push -q "$ci_remote" "HEAD:refs/heads/$target" 2>/dev/null || refused "the push of $target to $ci_remote failed (moved meanwhile? run it again)"
if ! git fetch -q "$ci_remote" "$target" 2>/dev/null || ! git merge-base --is-ancestor "$full" "refs/remotes/$ci_remote/$target"; then
  echo "ci/merge.sh: $hash pushed into $target, but not read back there: look before anything else" >&2
  exit 1
fi
echo "ci/merge.sh: $hash ($source) merged into $target, now $(git rev-parse --short=8 "refs/remotes/$ci_remote/$target")"

# A task's or the instruction files' branch, gone; an epic's stays for its
# next task.
[[ ! $source =~ ^e[0-9]+- ]] || exit 0
git push -q "$ci_remote" --delete "$source" 2>/dev/null || left "$source left on $ci_remote: its deletion failed"
if git show-ref -q --verify "refs/heads/$source"; then
  if [[ $(git rev-parse "refs/heads/$source") != "$full" ]]; then
    left "$source kept here: its tip is not $hash"
  elif ! git branch -q -D "$source" 2>/dev/null; then
    left "$source kept here: it is checked out (switch away, then git branch -d $source)"
  fi
fi
prune="cd $(printf '%q' "$ci_run_repo") && for ref in $(printf '%q' "refs/heads/$source") $(printf '%q' "refs/remotes/origin/$source"); do ! git show-ref -q --verify \"\$ref\" || git update-ref -d \"\$ref\"; done"
if on_run_mac; then
  (cd && bash -c "$prune") || left "$source left in $runs"
else
  # The command made here, quoted for the other side's shell.
  # shellcheck disable=SC2029
  ssh "$(alias_of "$ci_run_mac")" "$prune" || left "$source left in $runs"
fi
