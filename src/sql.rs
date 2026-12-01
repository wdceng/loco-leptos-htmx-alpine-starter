//! The app's own queries run on SQLx (`sqlx::query!`, checked at compile
//! time), on the pool Sea-ORM opened for Loco: one set of connections, each
//! with the PRAGMAs Loco 1.3 applies to every connection it opens. Sea-ORM
//! keeps the migrations and Loco's own
//! models (`docs/architecture.md`, "Sea-ORM and SQLx").

use loco_rs::app::AppContext;
use sqlx::{Sqlite, SqlitePool, Transaction};

/// The SQLite pool behind `ctx.db`, for `sqlx::query!` and friends.
///
/// # Panics
/// Never in this app: Sea-ORM panics for a database other than SQLite, and
/// SQLite is the only driver compiled in (Loco's `db-postgres` off,
/// `Cargo.toml`), so another database's URL refuses to boot first.
#[must_use]
pub fn pool(ctx: &AppContext) -> &SqlitePool {
    ctx.db.get_sqlite_connection_pool()
}

/// Every SQLx transaction: `BEGIN IMMEDIATE`, the write lock taken at the
/// start, so a transaction that reads and then writes never fails at its
/// write, `SQLITE_BUSY_SNAPSHOT`, which no timeout waits out, whenever
/// another connection wrote in between (WAL mode).
///
/// A transaction SQLite ends itself (a full disk, `SQLITE_FULL`) leaves the
/// connection fit to write again since sqlx 0.9.1 (#4434, fixed by #4473);
/// `tests/models/sql_pool.rs` holds it to that.
///
/// # Errors
/// The write lock not had within the busy timeout, or no connection.
pub async fn write(pool: &SqlitePool) -> sqlx::Result<Transaction<'static, Sqlite>> {
    pool.begin_with("BEGIN IMMEDIATE").await
}
