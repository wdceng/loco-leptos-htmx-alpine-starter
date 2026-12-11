//! Indexes for the mailed links' lookups, which scanned the users table:
//! a reset link's token (`users.reset_token`) and a welcome mail's
//! (`users.email_verification_token`), src/models/users.rs. Partial, so the
//! rows with no link pending take no room.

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
        db.execute_unprepared(
            r#"CREATE INDEX "idx-users-reset_token" ON "users" ("reset_token")
               WHERE "reset_token" IS NOT NULL"#,
        )
        .await?;
        db.execute_unprepared(
            r#"CREATE INDEX "idx-users-email_verification_token" ON "users" ("email_verification_token")
               WHERE "email_verification_token" IS NOT NULL"#,
        )
        .await?;
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        let db = m.get_connection();
        for index in [
            "idx-users-reset_token",
            "idx-users-email_verification_token",
        ] {
            db.execute_unprepared(&format!(r#"DROP INDEX "{index}""#))
                .await?;
        }
        Ok(())
    }
}
