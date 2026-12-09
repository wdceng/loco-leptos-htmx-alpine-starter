//! The sign-in's events (src/models/auth_events.rs): the wrong codes'
//! streak starting again after a complete sign-in or a new password, a
//! password asked again counted in it, and the rows that ran out purged at
//! every start.

use app::{
    app::App,
    models::{
        auth_events::{self, Event, FREE_TRIES, KEEP_DAYS, PasswordTry},
        users::{self, RegisterParams},
    },
    sql,
};
use chrono::{Duration, Utc};
use loco_rs::{app::AppContext, testing::prelude::*};
use serial_test::serial;

/// A user, by `email`: their row's id.
async fn user(ctx: &AppContext, email: &str) -> i64 {
    users::Model::create_with_password(
        &ctx.db,
        &RegisterParams {
            email: email.into(),
            password: "12341234".into(),
            name: "Events".into(),
        },
    )
    .await
    .expect("the user is created")
    .id
}

/// Five wrong codes make a streak and a wait; a complete sign-in, a
/// password set through the link and one changed on the account page each
/// start it again, with no wait.
#[tokio::test]
#[serial]
async fn the_streak_starts_again_after_a_sign_in_or_a_new_password() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let id = user(ctx, "streak@example.com").await;
    for ends in [Event::SignedIn, Event::PasswordSet, Event::PasswordChanged] {
        for _ in 0..FREE_TRIES {
            auth_events::record(pool, id, Event::CodeWrong)
                .await
                .expect("recorded");
        }
        assert_eq!(
            auth_events::failures(pool, id).await.expect("counted"),
            FREE_TRIES,
            "before {ends:?}"
        );
        assert!(
            auth_events::waiting(pool, id, Utc::now())
                .await
                .expect("read")
                .is_some(),
            "a wait before {ends:?}"
        );
        auth_events::record(pool, id, ends).await.expect("recorded");
        assert_eq!(
            auth_events::failures(pool, id).await.expect("counted"),
            0,
            "after {ends:?}"
        );
        assert_eq!(
            auth_events::waiting(pool, id, Utc::now())
                .await
                .expect("read"),
            None,
            "no wait after {ends:?}"
        );
    }
}

/// A password asked again counts in the codes' streak before it is
/// checked; a right one is taken back and ends nothing; at the free tries
/// the next waits, nothing counted.
#[tokio::test]
#[serial]
async fn a_password_asked_again_counts_with_the_codes() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let id = user(ctx, "again@example.com").await;
    auth_events::record(pool, id, Event::CodeWrong)
        .await
        .expect("recorded");
    let PasswordTry::Counted { id: row, failures } =
        auth_events::password_try(pool, id).await.expect("counted")
    else {
        panic!("no wait yet");
    };
    assert_eq!(failures, 2, "the code's and the password's");
    auth_events::password_right(pool, row)
        .await
        .expect("taken back");
    assert_eq!(
        auth_events::failures(pool, id).await.expect("counted"),
        1,
        "a right one is out of the streak and ends nothing"
    );
    for want in 2..=FREE_TRIES {
        assert!(
            matches!(
                auth_events::password_try(pool, id).await.expect("counted"),
                PasswordTry::Counted { failures, .. } if failures == want
            ),
            "the {want}th"
        );
    }
    assert!(
        matches!(
            auth_events::password_try(pool, id).await.expect("read"),
            PasswordTry::Waiting(_)
        ),
        "the wait after the free tries"
    );
    assert_eq!(
        auth_events::failures(pool, id).await.expect("counted"),
        FREE_TRIES,
        "a try within the wait is not counted"
    );
}

/// The purge at every start takes the rows older than `KEEP_DAYS` and
/// keeps today's.
#[tokio::test]
#[serial]
async fn the_purge_takes_the_old_rows_alone() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let id = user(ctx, "purge@example.com").await;
    auth_events::record(pool, id, Event::SignedIn)
        .await
        .expect("recorded");
    auth_events::record(pool, id, Event::SignedIn)
        .await
        .expect("recorded");
    let old = Utc::now() - Duration::days(KEEP_DAYS + 1);
    sqlx::query("UPDATE auth_events SET at = ? WHERE id = (SELECT min(id) FROM auth_events)")
        .bind(old)
        .execute(pool)
        .await
        .expect("made old");
    let purged = auth_events::purge(pool, Utc::now()).await.expect("purged");
    assert_eq!(purged, 1);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM auth_events WHERE user_id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .expect("counted");
    assert_eq!(left, 1, "today's row kept");
}
