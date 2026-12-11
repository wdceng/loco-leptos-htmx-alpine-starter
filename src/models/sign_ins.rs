//! A sign-in whose password passed and whose second step is still due
//! (controllers/login.rs): a row of `sign_ins` (migration/src), its secret
//! in the `signin` cookie and the six digits mailed to the person, both
//! kept as digests, the code's together with the cookie's secret, so a copy
//! of the database reads neither. It is no session: the pages know nobody
//! until the code is right and a session is opened. As an islands app on
//! this stack keeps them.
//!
//! A code lasts [`CODE_MINUTES`]; a sign-in has [`CODE_TRIES`] tries,
//! counted across the codes sent again, after which the password is asked
//! anew. A new code goes at most once a minute ([`RESEND_SECONDS`]),
//! decided by the database in its one write.

use axum::http::HeaderMap;
use chrono::{DateTime, Duration, Utc};
use sqlx::SqlitePool;

use crate::{
    cookies,
    models::auth_events::{self, Event, FREE_TRIES},
    secret, sql,
};

/// The cookie that holds the sign-in's secret.
pub const COOKIE: &str = "signin";

/// How long a code lasts, and the sign-in with it.
pub const CODE_MINUTES: i64 = 10;

/// How many codes a sign-in may try before the password is asked again.
pub const CODE_TRIES: i64 = 5;

/// The least time between two codes mailed.
pub const RESEND_SECONDS: i64 = 60;

/// How many digits a code has.
const DIGITS: usize = 6;

/// The step a sign-in waits for: the mailed code.
pub const BY_MAIL: &str = "email";

/// A sign-in waiting for its second step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignIn {
    pub id: i64,
    pub user_id: i64,
    pub expires_at: DateTime<Utc>,
    /// When the last code went out: the pause before another.
    pub code_sent_at: DateTime<Utc>,
}

/// What a code typed was ([`SignIn::check`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// The account waits after wrong codes, these whole seconds: nothing
    /// checked, no try counted.
    Waiting(i64),
    Right,
    /// Wrong, `left` tries left; `tell` when it was the account's
    /// [`FREE_TRIES`]th wrong code in a row, the one the person is mailed
    /// about.
    Wrong {
        left: i64,
        tell: bool,
    },
    /// No tries left, or the sign-in ran out: the sign-in closed, the
    /// password again; `tell` as for a wrong one.
    Spent {
        tell: bool,
    },
    /// Closed since the request read it (its right code posted before, the
    /// account page's "sign out every other browser"): nothing checked, no
    /// try counted, the password again.
    Gone,
}

impl SignIn {
    /// A sign-in opened for the user whose row is `user_id`: its secret,
    /// for the cookie, the code, for the mail, and its row. The user's
    /// other sign-ins still waiting are closed, as are the ones that ran
    /// out, so the table holds what is live. Not `mailed` (the account
    /// waits after wrong codes), its code is never sent and its pause is
    /// already over, so a code can be asked for once the wait ends
    /// ([`SignIn::code_mailed`]).
    ///
    /// # Errors
    /// The database refused the write.
    pub async fn open(
        pool: &SqlitePool,
        user_id: i64,
        mailed: bool,
    ) -> sqlx::Result<(String, String, Self)> {
        let secret = secret::fresh();
        let token_hash = secret::digest(&secret);
        let code = fresh_code();
        let code_hash = code_digest(&secret, &code);
        let now = Utc::now();
        let expires_at = now + Duration::minutes(CODE_MINUTES);
        let sent_at = if mailed {
            now
        } else {
            now - Duration::seconds(RESEND_SECONDS)
        };
        let mut tx = sql::write(pool).await?;
        sqlx::query!(
            "DELETE FROM sign_ins WHERE expires_at <= ? OR user_id = ?",
            now,
            user_id,
        )
        .execute(&mut *tx)
        .await?;
        let sign_in = sqlx::query_as!(
            SignIn,
            r#"INSERT INTO sign_ins (user_id, token_hash, code_hash, expires_at, code_sent_at, method)
               VALUES (?, ?, ?, ?, ?, ?)
               RETURNING id AS "id!", user_id,
                         expires_at AS "expires_at: DateTime<Utc>",
                         code_sent_at AS "code_sent_at: DateTime<Utc>""#,
            user_id,
            token_hash,
            code_hash,
            expires_at,
            sent_at,
            BY_MAIL,
        )
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok((secret, code, sign_in))
    }

    /// The live sign-in whose secret is `secret`; none for a secret without
    /// that shape, one nobody has or one that ran out.
    ///
    /// # Errors
    /// The database could not be read.
    pub async fn find(pool: &SqlitePool, secret: &str) -> sqlx::Result<Option<Self>> {
        if !secret::is_secret(secret) {
            return Ok(None);
        }
        let token_hash = secret::digest(secret);
        let now = Utc::now();
        sqlx::query_as!(
            SignIn,
            r#"SELECT id AS "id!", user_id,
                      expires_at AS "expires_at: DateTime<Utc>",
                      code_sent_at AS "code_sent_at: DateTime<Utc>"
               FROM sign_ins WHERE token_hash = ? AND expires_at > ?"#,
            token_hash,
            now,
        )
        .fetch_optional(pool)
        .await
    }

    /// The mailed `code`, typed for the sign-in whose cookie holds `secret`,
    /// checked in one write (`BEGIN IMMEDIATE`, src/sql.rs): the account's
    /// wait read, a try counted, the digests compared, a right one closing
    /// the sign-in and a wrong one recorded for the account
    /// (src/models/auth_events.rs). Codes posted together go one after
    /// another, so each sees the ones before it: none slips past the wait,
    /// the [`FREE_TRIES`]th is told once, and one right code opens one
    /// session, a second post of it finding the sign-in [`Checked::Gone`].
    ///
    /// # Errors
    /// The database refused the write.
    pub async fn check(
        &self,
        pool: &SqlitePool,
        secret: &str,
        code: &str,
    ) -> sqlx::Result<Checked> {
        let now = Utc::now();
        let mut tx = sql::write(pool).await?;
        if let Some(seconds) = auth_events::waiting(&mut *tx, self.user_id, now).await? {
            return Ok(Checked::Waiting(seconds));
        }
        let counted = sqlx::query!(
            r#"UPDATE sign_ins SET tries = tries + 1, updated_at = ?
               WHERE id = ? AND tries < ? AND expires_at > ?
               RETURNING code_hash, tries AS "tries!: i64""#,
            now,
            self.id,
            CODE_TRIES,
            now,
        )
        .fetch_optional(&mut *tx)
        .await?;
        let typed: String = code.chars().filter(char::is_ascii_digit).collect();
        let left = match counted {
            Some(counted)
                if typed.len() == DIGITS
                    && secret::same(&code_digest(secret, &typed), &counted.code_hash) =>
            {
                self.close(&mut *tx).await?;
                tx.commit().await?;
                return Ok(Checked::Right);
            }
            Some(counted) => CODE_TRIES - counted.tries,
            None => {
                // Spent or run out, or closed since the request read it.
                let open = sqlx::query_scalar!(
                    r#"SELECT EXISTS(SELECT 1 FROM sign_ins WHERE id = ?) AS "open!: bool""#,
                    self.id
                )
                .fetch_one(&mut *tx)
                .await?;
                if !open {
                    return Ok(Checked::Gone);
                }
                0
            }
        };
        let event = if left > 0 {
            Event::CodeWrong
        } else {
            self.close(&mut *tx).await?;
            Event::CodeSpent
        };
        auth_events::record(&mut *tx, self.user_id, event).await?;
        let tell = auth_events::failures(&mut *tx, self.user_id).await? == FREE_TRIES;
        tx.commit().await?;
        Ok(if left > 0 {
            Checked::Wrong { left, tell }
        } else {
            Checked::Spent { tell }
        })
    }

    /// A new code for the sign-in, to be mailed, lasting [`CODE_MINUTES`]
    /// from now, the tries kept. None within [`RESEND_SECONDS`] of the
    /// last, decided by the database in the one write.
    ///
    /// # Errors
    /// The database refused the write.
    pub async fn renew_code(
        &self,
        pool: &SqlitePool,
        secret: &str,
    ) -> sqlx::Result<Option<String>> {
        let code = fresh_code();
        let code_hash = code_digest(secret, &code);
        let now = Utc::now();
        let expires_at = now + Duration::minutes(CODE_MINUTES);
        let before = now - Duration::seconds(RESEND_SECONDS);
        let renewed = sqlx::query!(
            "UPDATE sign_ins SET code_hash = ?, expires_at = ?, code_sent_at = ?, updated_at = ?
             WHERE id = ? AND code_sent_at <= ? AND expires_at > ?",
            code_hash,
            expires_at,
            now,
            now,
            self.id,
            before,
            now,
        )
        .execute(pool)
        .await?
        .rows_affected();
        Ok((renewed > 0).then_some(code))
    }

    /// The whole seconds left of the pause before another code, rounded
    /// up; none once it is over.
    #[must_use]
    pub fn code_wait(&self) -> Option<i64> {
        auth_events::seconds_left(
            self.code_sent_at + Duration::seconds(RESEND_SECONDS) - Utc::now(),
        )
    }

    /// Whether a code went out for this sign-in: a mailed one lasts
    /// [`CODE_MINUTES`] from when it went, one opened within the wait was
    /// never sent and is dated before ([`SignIn::open`]).
    #[must_use]
    pub fn code_mailed(&self) -> bool {
        self.expires_at - self.code_sent_at <= Duration::minutes(CODE_MINUTES)
    }

    /// The sign-in closed: the code was right, or spent.
    ///
    /// # Errors
    /// The database refused the write.
    async fn close<'e>(&self, db: impl sqlx::SqliteExecutor<'e>) -> sqlx::Result<()> {
        sqlx::query!("DELETE FROM sign_ins WHERE id = ?", self.id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// Every sign-in of the user closed: a new password, the account gone.
    ///
    /// # Errors
    /// The database refused the write.
    pub async fn close_all<'e>(
        db: impl sqlx::SqliteExecutor<'e>,
        user_id: i64,
    ) -> sqlx::Result<()> {
        sqlx::query!("DELETE FROM sign_ins WHERE user_id = ?", user_id)
            .execute(db)
            .await?;
        Ok(())
    }

    /// The secret a request's `signin` cookie carries, if it has one.
    #[must_use]
    pub fn secret_from(headers: &HeaderMap) -> Option<String> {
        cookies::value(headers, COOKIE)
    }

    /// The cookie that carries the sign-in's secret, as long as its code
    /// lasts.
    #[must_use]
    pub fn cookie(secret: &str, secure: bool) -> String {
        cookies::set_cookie(COOKIE, secret, CODE_MINUTES * 60, secure)
    }

    /// The cookie taken away.
    #[must_use]
    pub fn cookie_deleted(secure: bool) -> String {
        cookies::set_cookie(COOKIE, "", 0, secure)
    }
}

/// Six random digits, each drawn evenly.
fn fresh_code() -> String {
    secret::drawn(b"0123456789", DIGITS)
}

/// What the row keeps of a code: its digest together with the sign-in's
/// secret, which only the cookie holds, since six digits alone are a
/// million guesses from their digest.
fn code_digest(secret: &str, code: &str) -> String {
    secret::digest(&format!("{secret}:{code}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_six_digits_and_two_differ() {
        let codes: Vec<String> = (0..20).map(|_| fresh_code()).collect();
        for code in &codes {
            assert_eq!(code.len(), DIGITS, "{code}");
            assert!(code.bytes().all(|byte| byte.is_ascii_digit()), "{code}");
        }
        assert!(codes.iter().any(|code| code != &codes[0]), "{codes:?}");
    }

    #[test]
    fn a_codes_digest_needs_the_cookies_secret() {
        let one = code_digest(&"a".repeat(32), "123456");
        assert_eq!(one, code_digest(&"a".repeat(32), "123456"));
        assert_ne!(one, code_digest(&"b".repeat(32), "123456"));
        assert_ne!(one, secret::digest("123456"));
    }

    #[test]
    fn the_wait_is_whole_seconds_rounded_up() {
        let mut sign_in = SignIn {
            id: 1,
            user_id: 1,
            expires_at: Utc::now() + Duration::minutes(CODE_MINUTES),
            code_sent_at: Utc::now() - Duration::seconds(10),
        };
        assert_eq!(sign_in.code_wait(), Some(50));
        sign_in.code_sent_at = Utc::now() - Duration::seconds(61);
        assert_eq!(sign_in.code_wait(), None);
    }

    #[test]
    fn a_code_opened_within_the_wait_was_never_mailed() {
        let now = Utc::now();
        let mut sign_in = SignIn {
            id: 1,
            user_id: 1,
            expires_at: now + Duration::minutes(CODE_MINUTES),
            code_sent_at: now,
        };
        assert!(sign_in.code_mailed());
        sign_in.code_sent_at = now - Duration::seconds(RESEND_SECONDS);
        assert!(!sign_in.code_mailed());
        assert_eq!(sign_in.code_wait(), None, "asked for at once");
    }
}
