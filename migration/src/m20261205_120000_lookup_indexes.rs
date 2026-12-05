//! Indexes for the lookups that scanned a whole table: whether an avatar is
//! still shown (`users.avatar`, src/models/avatars.rs, inside the uploads'
//! one turn), and an account's sessions and waiting sign-ins (`user_id`,
//! read on the account page and closed by a new password).

use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    /// In one transaction, its statements all or none: sea-orm-migration
    /// 2.0.4 runs SQLite's outside one (sea-orm #3136).
    fn use_transaction(&self) -> Option<bool> {
        Some(true)
    }

    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        db.execute_unprepared(r#"CREATE INDEX "idx-users-avatar" ON "users" ("avatar")"#)
            .await?;
        db.execute_unprepared(r#"CREATE INDEX "idx-sessions-user_id" ON "sessions" ("user_id")"#)
            .await?;
        db.execute_unprepared(r#"CREATE INDEX "idx-sign_ins-user_id" ON "sign_ins" ("user_id")"#)
            .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        for index in [
            "idx-users-avatar",
            "idx-sessions-user_id",
            "idx-sign_ins-user_id",
        ] {
            db.execute_unprepared(&format!(r#"DROP INDEX "{index}""#))
                .await?;
        }
        Ok(())
    }
}
