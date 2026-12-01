use app::{
    app::App,
    models::users::{self, RegisterParams},
    sql,
};
use loco_rs::testing::prelude::*;
use serial_test::serial;

/// SQLx runs on the pool Sea-ORM opened (`src/sql.rs`): a row Sea-ORM writes
/// is one SQLx reads. `query_scalar!` on purpose, so the compile-time check
/// and the `.sqlx/` cache are exercised from the first commit on.
#[tokio::test]
#[serial]
async fn sqlx_reads_what_sea_orm_wrote() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let ctx = &boot.app_context;

    users::Model::create_with_password(
        &ctx.db,
        &RegisterParams {
            email: "pool@example.com".into(),
            password: "12341234".into(),
            name: "Pool".into(),
        },
    )
    .await
    .expect("Sea-ORM writes the user");

    let email = "pool@example.com";
    let count = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!: i64" FROM users WHERE email = ?"#,
        email
    )
    .fetch_one(sql::pool(ctx))
    .await
    .expect("SQLx reads through the same pool");
    assert_eq!(count, 1);
}

/// A full disk's leftover, made by hand: SQLite's transaction ended behind
/// SQLx's back (a plain `ROLLBACK` run through it, a fixture, the one SQL
/// here not checked by the macros), then the transaction dropped. The test
/// pool's one connection writes on, twice over: before sqlx 0.9.1 it
/// refused every `BEGIN IMMEDIATE` until a restart (sqlx #4434).
#[tokio::test]
#[serial]
async fn a_transaction_sqlite_ended_leaves_the_connection_writing() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let pool = sql::pool(&boot.app_context);
    let mut stuck = sql::write(pool).await.expect("begun");
    sqlx::query("ROLLBACK")
        .execute(&mut *stuck)
        .await
        .expect("ended behind SQLx's back");
    drop(stuck);
    for n in 1..=2 {
        sql::write(pool)
            .await
            .unwrap_or_else(|e| panic!("write {n}: {e}"))
            .commit()
            .await
            .unwrap_or_else(|e| panic!("commit {n}: {e}"));
    }
}
