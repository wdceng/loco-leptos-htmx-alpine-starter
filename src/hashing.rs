//! Password hashing, the one way: Argon2id through Loco's `hash`, run on
//! Tokio's blocking threads, at most four at a time, each permit held until
//! its hash ends.
//!
//! An Argon2id hash or check takes tens of milliseconds of CPU and about
//! 19 MB of memory. Run on the async threads, a burst of sign-ins would stall
//! every other request; run without a limit, it would take as much memory as
//! the burst asks for. Never call `loco_rs::hash` for a password directly.
//!
//! `verify_dummy` is for a sign-in whose email has no account: it checks the
//! password against a real hash made at startup by the same function, so the
//! answer takes as long as a real check and the time does not tell whether
//! the address is registered.
//!
//! A typed password is a [`Password`] from the form on: it never prints in
//! a log or a `Debug`, nor serialises. As an islands app on this stack
//! types it (2026-12-08).

use std::{fmt, sync::LazyLock};

use loco_rs::{Error, Result, hash};
use serde::Deserialize;
use tokio::sync::Semaphore;

/// A password as typed: read from a form, never printed, logged or sent
/// back. No `Clone`, so a stray copy does not build.
#[derive(Default, Deserialize)]
#[serde(transparent)]
pub struct Password(String);

impl Password {
    /// The typed text, for the password's rules alone (`tests/one_job.rs`
    /// keeps the readers to their files).
    #[must_use]
    pub fn expose_secret(&self) -> &str {
        &self.0
    }

    /// Whether nothing was typed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// A copy for a blocking thread, still typed.
    fn copied(&self) -> Self {
        Self(self.0.clone())
    }
}

impl From<String> for Password {
    fn from(typed: String) -> Self {
        Self(typed)
    }
}

impl From<&str> for Password {
    fn from(typed: &str) -> Self {
        Self(typed.to_owned())
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Password(..)")
    }
}

/// How many hashes or checks may run at once.
const AT_ONCE: usize = 4;

static PERMITS: Semaphore = Semaphore::const_new(AT_ONCE);

/// A hash of a value no account has, made with the same parameters as
/// every real one. `None` only if hashing itself fails, which the tests
/// rule out.
static DUMMY_HASH: LazyLock<Option<String>> =
    LazyLock::new(|| hash::hash_password("no account has this password").ok());

/// Runs `work` on a blocking thread, once one of the permits is free.
async fn run<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T> {
    run_under(&PERMITS, work).await
}

/// [`run`] under `permits`: the site's, or a test's own. The permit goes
/// into the blocking task with the work, so a request dropped mid-hash
/// never lets a fifth hash start beside the four still running.
async fn run_under<T: Send + 'static>(
    permits: &'static Semaphore,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T> {
    let permit = permits
        .acquire()
        .await
        .map_err(|e| Error::Message(format!("hashing: {e}")))?;
    tokio::task::spawn_blocking(move || {
        let done = work();
        drop(permit);
        done
    })
    .await
    .map_err(|e| Error::Message(format!("hashing: {e}")))
}

/// The Argon2id hash of `password`, for storing.
///
/// # Errors
/// Hashing failed, or its thread could not run.
pub async fn hash(password: &Password) -> Result<String> {
    let password = password.copied();
    run(move || hash::hash_password(&password.0)).await?
}

/// Whether `password` matches the stored `hashed`. False when the hash is
/// malformed or its thread could not run.
#[must_use]
pub async fn verify(password: &Password, hashed: &str) -> bool {
    let (password, hashed) = (password.copied(), hashed.to_owned());
    run(move || hash::verify_password(&password.0, &hashed))
        .await
        .unwrap_or(false)
}

/// Builds the dummy hash now, at boot (`after_context`, app.rs), so the
/// first sign-in with an unknown email doesn't pay for it and stand out.
pub fn prepare() {
    LazyLock::force(&DUMMY_HASH);
}

/// A check that matches nothing and costs what [`verify`] costs: for a
/// sign-in whose email has no account.
pub async fn verify_dummy(password: &Password) {
    let password = password.copied();
    let _ = run(move || {
        DUMMY_HASH
            .as_deref()
            .is_some_and(|dummy| hash::verify_password(&password.0, dummy))
    })
    .await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_hash_verifies_its_password_only() {
        let right = Password::from("correct horse");
        let hashed = hash(&right).await.expect("hash");
        assert!(verify(&right, &hashed).await);
        assert!(!verify(&Password::from("wrong horse"), &hashed).await);
        assert!(!verify(&right, "not a hash").await);
    }

    #[test]
    fn a_password_never_prints() {
        let typed = Password::from("correct horse");
        assert_eq!(format!("{typed:?}"), "Password(..)");
        let read: Password = serde_json::from_str(r#""correct horse""#).expect("JSON");
        assert_eq!(read.expose_secret(), "correct horse");
    }

    /// A hash still running once its request is gone keeps its permit
    /// until it ends: the cap counts what runs, not who waits.
    #[tokio::test]
    async fn a_dropped_request_keeps_its_permit_while_its_hash_runs() {
        use std::time::Duration;

        static PERMITS: Semaphore = Semaphore::const_new(AT_ONCE);
        let asked = tokio::spawn(run_under(&PERMITS, || {
            std::thread::sleep(Duration::from_millis(300));
        }));
        tokio::time::sleep(Duration::from_millis(50)).await;
        asked.abort();
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(
            PERMITS.available_permits(),
            AT_ONCE - 1,
            "given back while the hash runs"
        );
        tokio::time::sleep(Duration::from_millis(400)).await;
        assert_eq!(PERMITS.available_permits(), AT_ONCE, "never given back");
    }

    #[test]
    fn the_dummy_is_a_real_argon2id_hash() {
        let dummy = DUMMY_HASH.as_deref().expect("the dummy hash builds");
        assert!(dummy.starts_with("$argon2id$"), "{dummy}");
        // The same parameters as a stored hash, so a check costs the same.
        let real = hash::hash_password("x").expect("hash");
        let params = |h: &str| h.split('$').nth(3).map(str::to_owned);
        assert_eq!(params(dummy), params(&real));
    }
}
