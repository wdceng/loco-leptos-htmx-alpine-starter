#!/usr/bin/env bash
# A green hash merged into main (docs/testing.md, Merging), the one way
# main moves, run from the project's repo:
#
#   ci/merge.sh <hash> <source-branch> <target-branch>
#
# A task's branch (e2t7s2-words) or the instruction files' (claude-words)
# merges into main (ci/lib.sh's ci_main), the one target. Refused (exit 1,
# one line why, nothing merged) unless the hash is the source's tip on the
# remote and its own mark, fetched from the run Mac's checkout, is green.
# Merged in a temporary worktree (--no-ff --no-edit), main pushed, then
# read back holding the hash; the run checkout's origin brought to it
# (ci/lib.sh's ci_run_origin, else main here); then the source deleted on the remote, in
# ci_run_origin, here and in the run Mac's checkout, and the worktree removed. A cleanup that
# fails is said and the rest goes on. Exits 0 only after a merge read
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

# The shape: a task's or the instruction files' branch, into main alone.
[[ $target == "$ci_main" ]] || refused "merges go into $ci_main alone, not $target"
[[ $source =~ ^e[0-9]+t[0-9]+ || $source =~ ^claude- ]] || refused "only a task's branch (e<N>t<M>-words) or the instruction files' (claude-words) merges into $ci_main"

git fetch -q "$ci_remote" "$source" "$target" 2>/dev/null || refused "$source or $target not fetched from $ci_remote"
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
case $verdict in
  green:*) ;;
  "") refused "unmarked, no run's verdict on it" ;;
  *) refused "its verdict is ${verdict%%:*}" ;;
esac

# The merge, in a worktree of its own, removed on every way out.
worktree=$(mktemp -d "${TMPDIR:-/tmp}/merge.XXXXXX")
trap 'git worktree remove --force "$worktree" 2>/dev/null || rm -rf "$worktree"' EXIT
git worktree add -q --detach "$worktree" "refs/remotes/$ci_remote/$target" 2>/dev/null || refused "no worktree made at $worktree"
if ! git -C "$worktree" merge -q --no-ff --no-edit -m "Merge branch '$source'" "$full" >/dev/null 2>&1; then
  git -C "$worktree" merge --abort 2>/dev/null || true
  refused "it does not merge cleanly into $target"
fi
git -C "$worktree" push -q "$ci_remote" "HEAD:refs/heads/$target" 2>/dev/null || refused "the push of $target to $ci_remote failed (moved meanwhile? run it again)"
if ! git fetch -q "$ci_remote" "$target" 2>/dev/null || ! git merge-base --is-ancestor "$full" "refs/remotes/$ci_remote/$target"; then
  echo "ci/merge.sh: $hash pushed into $target, but not read back there: look before anything else" >&2
  exit 1
fi
echo "ci/merge.sh: $hash ($source) merged into $target, now $(git rev-parse --short=8 "refs/remotes/$ci_remote/$target")"

# The run checkout's origin brought to the merged main, so its runs and its
# watcher read it: pushed there, or this repo's own main fast-forwarded,
# in the worktree that has it checked out where that one is clean.
merged=refs/remotes/$ci_remote/$target
if [[ -n $ci_run_origin ]]; then
  git push -q "$ci_run_origin" "$merged:refs/heads/$target" 2>/dev/null || left "$target not pushed to $ci_run_origin: the runs read an old $target"
else
  home=$(git worktree list --porcelain | awk -v ref="refs/heads/$target" '/^worktree /{p=substr($0,10)} $0=="branch " ref {print p}')
  if [[ -z $home ]]; then
    git fetch -q "$ci_remote" "$target:$target" 2>/dev/null || left "$target here not moved: it is not behind $ci_remote's alone"
  elif [[ -n $(git -C "$home" status --porcelain --untracked-files=no) ]]; then
    left "$target here not moved: $home has changes (commit or stash, then git merge --ff-only $ci_remote/$target there)"
  else
    git -C "$home" merge -q --ff-only "$merged" 2>/dev/null || left "$target here not moved: it is not behind $ci_remote's alone"
  fi
fi

# The source, gone, only where its tip is still the merged hash: a commit
# pushed after it is kept.
git push -q --force-with-lease="refs/heads/$source:$full" "$ci_remote" --delete "$source" 2>/dev/null ||
  left "$source left on $ci_remote: its deletion failed, or its tip there is not $hash"
# And in the repo the runs fetch, or its next fetch brings the source back
# to the run checkout (the review of 2026-12-10).
if [[ -n $ci_run_origin ]]; then
  # Only where its tip there is still the merged hash.
  git push -q --force-with-lease="refs/heads/$source:$full" "$ci_run_origin" --delete "$source" 2>/dev/null ||
    left "$source left on $ci_run_origin: its deletion failed, or its tip there is not $hash"
fi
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
