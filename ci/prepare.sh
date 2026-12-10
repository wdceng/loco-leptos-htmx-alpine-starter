#!/usr/bin/env bash
# The queries' cache, .sqlx/, rewritten from the migrated schema
# (docs/development.md, Database), in one command from the project's repo:
#
#   ci/prepare.sh
#
# Never against the development database itself: a copy of it in a scratch
# folder, with its -wal and -shm, since a migration just applied can sit in
# the WAL alone and a copy without it empties .sqlx/ (2026-11-27). Refused
# (exit 1, one line why, nothing prepared) where there is no database or
# the copy lacks the newest migration of ci/lib.sh's ci_migrations. Then
# `cargo sqlx prepare` over every crate's targets, SQLX_OFFLINE=false and
# DATABASE_URL on its one command, built in ci/lib.sh's ci_check_target;
# the copy removed on every way out. Exits 2 on a wrong call. Plain bash
# 3.2 too.
set -euo pipefail

if (($# > 0)); then
  echo "usage: ci/prepare.sh, from the project's repo" >&2
  exit 2
fi
if ! root=$(git rev-parse --show-toplevel 2>/dev/null); then
  echo "ci/prepare.sh: run it from the project's repo" >&2
  exit 2
fi
cd "$root"
# shellcheck source=ci/lib.sh
source "$root/ci/lib.sh"

# Nothing prepared: the one line why.
refused() {
  echo "ci/prepare.sh: nothing prepared: $1" >&2
  exit 1
}

db=$ci_dev_database
[[ -f $db ]] || refused "no $db: start the app once, or cargo loco db migrate"

# The copy, with its WAL and its index where they stand beside it.
scratch=$(mktemp -d "${TMPDIR:-/tmp}/prepare.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
copy=$scratch/$(basename "$db")
cp "$db" "$copy"
for side in -wal -shm; do
  [[ ! -f $db$side ]] || cp "$db$side" "$copy$side"
done

# The newest migration, by its file's name, held by the copy.
newest=''
for file in "$ci_migrations"/m[0-9]*.rs; do
  [[ -f $file ]] || continue
  newest=$(basename "$file" .rs)
done
[[ -n $newest ]] || refused "no migration in $ci_migrations"
applied=$(sqlite3 "$copy" "SELECT version FROM seaql_migrations ORDER BY version DESC LIMIT 1" 2>/dev/null || true)
[[ $applied == "$newest" ]] || refused "the copy's newest migration is ${applied:-none}, $ci_migrations's $newest: apply it first (a start, or cargo loco db migrate)"

if ! SQLX_OFFLINE=false DATABASE_URL="sqlite://$copy" CARGO_TARGET_DIR="$root/$ci_check_target" \
  cargo sqlx prepare --workspace -- --workspace --all-targets; then
  echo "ci/prepare.sh: the prepare failed; git checkout -- .sqlx puts the cache back" >&2
  exit 1
fi
echo "ci/prepare.sh: .sqlx/ rewritten from $db at $newest"
