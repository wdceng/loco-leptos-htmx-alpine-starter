---
name: migration
description: Use when adding or changing a table or a column in this starter: the migration, applying it, the SQLx cache, the queries, the tests and the docs. On top of the loco skill, which explains Loco's migrations.
---

# A table or a column

How Loco's migrations work: the loco skill (`.claude/skills/loco/`). Which queries are SQLx and which Sea-ORM: [docs/architecture.md](../../../docs/architecture.md), "Sea-ORM and SQLx". The commands: [docs/development.md](../../../docs/development.md), "After a migration, or a new or changed query".

1. **The migration.** `migration/src/m<YYYYMMDD_HHMMSS>_<what>.rs`, written with Write (a generator only in a scratch `git worktree`, each file brought over by hand), added to `migration/src/lib.rs` after the last one. The newest file there is the shape to follow. Loco's own `users` migration stays as generated. **A migration of several statements takes a transaction:** `fn use_transaction(&self) -> Option<bool> { Some(true) }` on it, since sea-orm-migration 2.0.4 runs SQLite's outside one (sea-orm #3136, its fix #3225 unreleased): one failing halfway leaves its tables without the migration's record, and the next start fails on "table already exists". Drop the rule once a sea-orm-migration release has the fix.
2. **Apply it to the development database.** If the maintainer's watch loop runs (`pgrep -fl cargo-leptos`), its rebuild after the save starts the server, which migrates (`auto_migrate`); never a `cargo leptos build` beside it. Otherwise `cargo loco db migrate`.
3. **The SQLx cache**, a repo change Bash may make: `ci/prepare.sh` (`docs/development.md`). It copies the development database with its `-wal` and `-shm` to a scratch folder, never touching the file itself, which the watch loop's server holds; refuses a copy without the newest migration in `migration/src/`; rewrites `.sqlx/` from the copy over every target, the tests' queries too; and removes the copy.
4. **The queries**: the app's own through `sqlx::query!` on `sql::pool(&ctx)`, every value bound; Loco's own models stay on Sea-ORM. A wrong column shows with `SQLX_OFFLINE=false DATABASE_URL=sqlite://app_development.sqlite cargo check --all-targets`.
5. **A migration that rewrites or copies rows has a test over seeded rows**: a fresh database migrated up to just before it (`Migrator::up(&db, Some(<migrations before it>))`), the rows seeded as the tables were then, the rest migrated (`Migrator::up(&db, None)`), and the rows read back with the app's own queries.
6. **Tests**: a request test in `tests/requests/`, a model test in `tests/models/` (`sql_pool.rs` runs an own query on the test database); then fmt, both clippys, and nextest on the test machine with its own test database.
7. **Docs**: a sentence the change made false in `docs/architecture.md`; a choice of schema with its dated line in `docs/decisions.md`.
8. **The commit line**, `.sqlx/` and the migration in it.
