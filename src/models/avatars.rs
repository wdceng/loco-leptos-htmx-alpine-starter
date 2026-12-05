//! A user's avatar (`users.avatar`, migration/src): the name of its file in
//! the avatars' folder (src/uploads.rs), none until one is sent. The folder
//! itself, made at boot, is in the shared store as [`Avatars`].

use std::path::PathBuf;

use sqlx::SqlitePool;

use crate::sql;

/// The avatars' folder (`uploads::avatars_folder`), made at boot and
/// parked in the shared store.
#[derive(Clone, Debug)]
pub struct Avatars(pub PathBuf);

/// The avatar's file of the user whose row is `user_id`, if they sent one.
///
/// # Errors
/// The database could not be read.
pub async fn of<'e>(
    db: impl sqlx::SqliteExecutor<'e>,
    user_id: i64,
) -> sqlx::Result<Option<String>> {
    Ok(
        sqlx::query_scalar!("SELECT avatar FROM users WHERE id = ?", user_id)
            .fetch_optional(db)
            .await?
            .flatten(),
    )
}

/// The user whose row is `user_id` given the avatar `name`: the one they
/// had before, if any. No avatar is taken away yet; that job gets its own
/// way when it comes. Read and written in one write, so two pictures
/// sent at once each hand back the one they replaced, and no file is left
/// that nobody shows.
///
/// # Errors
/// The database refused the write.
pub async fn set(pool: &SqlitePool, user_id: i64, name: &str) -> sqlx::Result<Option<String>> {
    let mut tx = sql::write(pool).await?;
    let before = of(&mut *tx, user_id).await?;
    sqlx::query!("UPDATE users SET avatar = ? WHERE id = ?", name, user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(before)
}

/// Whether any user still has the avatar `name`: the same picture is one
/// file, whoever sent it, so a file goes only when nobody shows it.
///
/// # Errors
/// The database could not be read.
pub async fn in_use(pool: &SqlitePool, name: &str) -> sqlx::Result<bool> {
    // The first match is enough, found by `idx-users-avatar`.
    let shown = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM users WHERE avatar = ?) AS "shown!: bool""#,
        name
    )
    .fetch_one(pool)
    .await?;
    Ok(shown)
}
