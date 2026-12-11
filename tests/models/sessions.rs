use app::{
    app::App,
    models::{
        sessions::{BROWSERS_LISTED, NewPassword, Session},
        users::{self, RegisterParams},
    },
    secret, sql,
};
use chrono::{Duration, Utc};
use loco_rs::{app::AppContext, testing::prelude::*};
use serial_test::serial;
use sqlx::SqlitePool;

/// The browser every test session is opened in.
const BROWSER: &str = "Firefox on a Mac";

/// A user to open sessions for, by `email`: their row.
async fn user(ctx: &AppContext, email: &str) -> users::Model {
    users::Model::create_with_password(
        &ctx.db,
        &RegisterParams {
            email: email.into(),
            password: "12341234".into(),
            name: "Session".into(),
        },
    )
    .await
    .expect("the user is created")
}

/// A session opened for `user` in `browser`: its secret and its row.
async fn open(pool: &SqlitePool, user: &users::Model, browser: &str) -> (String, Session) {
    Session::open(pool, user, browser)
        .await
        .expect("written")
        .expect("opened")
}

#[tokio::test]
#[serial]
async fn an_open_session_is_found_by_its_secret_alone() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "open@example.com").await;

    let (secret, opened) = open(pool, &user, BROWSER).await;
    assert!(secret::is_secret(&secret));
    assert_eq!(opened.user_id, user.id);
    let found = Session::find(pool, &secret).await.expect("read");
    assert_eq!(found, Some(opened));

    // Another secret, of the same shape, finds nothing.
    let other = secret::fresh();
    assert_eq!(Session::find(pool, &other).await.expect("read"), None);
    // A value without the shape is turned away before the database.
    assert_eq!(Session::find(pool, "nope").await.expect("read"), None);
}

/// The row keeps the secret's digest, never the secret: a copy of the
/// database signs nobody in.
#[tokio::test]
#[serial]
async fn the_row_holds_the_digest_not_the_secret() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "digest@example.com").await;

    let (secret, _) = open(pool, &user, BROWSER).await;
    let digest = secret::digest(&secret);
    let kept = sqlx::query_scalar!("SELECT token_hash FROM sessions WHERE user_id = ?", user.id)
        .fetch_one(pool)
        .await
        .expect("the row");
    assert_eq!(kept, digest);
    assert_ne!(kept, secret);
}

/// A session past its time is found by nobody, and the next sign-in sweeps
/// its row away.
#[tokio::test]
#[serial]
async fn a_session_that_ran_out_is_not_found_and_swept() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "late@example.com").await;

    let (secret, opened) = open(pool, &user, BROWSER).await;
    let past = Utc::now() - Duration::minutes(1);
    sqlx::query!(
        "UPDATE sessions SET expires_at = ? WHERE id = ?",
        past,
        opened.id
    )
    .execute(pool)
    .await
    .expect("moved into the past");
    assert_eq!(Session::find(pool, &secret).await.expect("read"), None);

    open(pool, &user, BROWSER).await;
    assert_eq!(
        Session::count(pool, user.id).await.expect("counted"),
        1,
        "the run-out row is gone, the new one stays"
    );
}

/// A sign-in checked against the old password opens nothing once a new one
/// is set: the new password ended every session, this one included.
#[tokio::test]
#[serial]
async fn no_session_opens_after_a_new_password() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let checked = user(ctx, "outrun@example.com").await;
    let (_, kept) = open(pool, &checked, BROWSER).await;

    let how = NewPassword::Changed { kept: kept.id };
    let set = Session::set_password(pool, checked.id, &"a-new-password".into(), how)
        .await
        .expect("set");
    assert!(set);
    let opened = Session::open(pool, &checked, BROWSER)
        .await
        .expect("written");
    assert_eq!(opened, None, "the row read before the new password");
    assert_eq!(Session::count(pool, checked.id).await.expect("counted"), 1);
}

/// A new password from a session a reset or another browser closed
/// meanwhile sets nothing: the old password stays, the other ways in too.
#[tokio::test]
#[serial]
async fn a_new_password_from_a_session_closed_meanwhile_sets_nothing() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "closed-meanwhile@example.com").await;
    let (_, kept) = open(pool, &user, BROWSER).await;
    open(pool, &user, BROWSER).await;
    Session::close(pool, kept.id).await.expect("closed");

    let how = NewPassword::Changed { kept: kept.id };
    let set = Session::set_password(pool, user.id, &"a-new-password".into(), how)
        .await
        .expect("asked");
    assert!(!set, "its session closed");
    let row = users::Model::find_by_email(&ctx.db, "closed-meanwhile@example.com")
        .await
        .expect("the user");
    assert!(row.verify_password(&"12341234".into()).await, "the old one");
    assert_eq!(Session::count(pool, user.id).await.expect("counted"), 1);
}

/// An account is deleted only from a session still open: a reset or a new
/// password elsewhere meanwhile, which closed it, wins.
#[tokio::test]
#[serial]
async fn an_account_is_deleted_only_from_an_open_session() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "deleted@example.com").await;
    let (_, closed) = open(pool, &user, BROWSER).await;
    let (_, live) = open(pool, &user, BROWSER).await;
    Session::close(pool, closed.id).await.expect("closed");

    let deleted = Session::delete_account(pool, user.id, closed.id)
        .await
        .expect("asked");
    assert!(!deleted, "its session closed");
    assert!(
        Session::delete_account(pool, user.id, live.id)
            .await
            .expect("deleted")
    );
    assert!(
        users::Model::find_by_email(&ctx.db, "deleted@example.com")
            .await
            .is_err(),
        "the row gone"
    );
    assert_eq!(Session::count(pool, user.id).await.expect("counted"), 0);
}

/// A session opened is a sign-in recorded, in the same write.
#[tokio::test]
#[serial]
async fn a_session_opened_records_its_sign_in() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "recorded@example.com").await;
    open(pool, &user, BROWSER).await;
    let recorded = sqlx::query_scalar!(
        r#"SELECT count(*) AS "count!: i64" FROM auth_events WHERE user_id = ?"#,
        user.id
    )
    .fetch_one(pool)
    .await
    .expect("counted");
    assert_eq!(recorded, 1);
}

/// A password through the mailed link uses its token up in the same write:
/// a token that isn't the account's sets nothing and ends nothing; the
/// right one ends every session and can't be used twice.
#[tokio::test]
#[serial]
async fn a_reset_token_sets_one_password_once() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "token@example.com").await;
    open(pool, &user, BROWSER).await;
    // The column keeps the token's digest.
    let digest = secret::digest("the-token");
    sqlx::query!(
        "UPDATE users SET reset_token = ? WHERE id = ?",
        digest,
        user.id
    )
    .execute(pool)
    .await
    .expect("a token");

    let wrong = NewPassword::Set { token: "not-it" };
    let set = Session::set_password(pool, user.id, &"a-new-password".into(), wrong)
        .await
        .expect("asked");
    assert!(!set, "not the account's token");
    assert_eq!(Session::count(pool, user.id).await.expect("counted"), 1);

    let right = NewPassword::Set { token: "the-token" };
    let set = Session::set_password(pool, user.id, &"a-new-password".into(), right)
        .await
        .expect("set");
    assert!(set);
    assert_eq!(Session::count(pool, user.id).await.expect("counted"), 0);
    let again = Session::set_password(pool, user.id, &"another-password".into(), right)
        .await
        .expect("asked");
    assert!(!again, "the token used up");
}

#[tokio::test]
#[serial]
async fn closing_takes_one_session_or_all_of_them() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let other = user(ctx, "other@example.com").await;
    let user = user(ctx, "close@example.com").await;

    let (first, opened) = open(pool, &user, BROWSER).await;
    let (second, _) = open(pool, &user, BROWSER).await;
    let (others, _) = open(pool, &other, BROWSER).await;

    Session::close(pool, opened.id).await.expect("closed");
    assert_eq!(Session::find(pool, &first).await.expect("read"), None);
    assert!(Session::find(pool, &second).await.expect("read").is_some());

    Session::close_all(pool, user.id).await.expect("closed");
    assert_eq!(Session::count(pool, user.id).await.expect("counted"), 0);
    assert!(
        Session::find(pool, &others).await.expect("read").is_some(),
        "another user's session stays"
    );
}

/// The account page's list: each live session as its browser, the last
/// used first; one closed by its id among the user's own alone, and every
/// one but the one kept.
#[tokio::test]
#[serial]
async fn the_browsers_are_listed_and_closed_one_by_one_or_but_one() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let other = user(ctx, "stranger@example.com").await;
    let user = user(ctx, "browsers@example.com").await;

    let (_, mac) = open(pool, &user, BROWSER).await;
    let (_, phone) = open(pool, &user, "Safari on an iPhone").await;
    let (_, laptop) = open(pool, &user, "Edge on Windows").await;
    let (_, stranger) = open(pool, &other, BROWSER).await;
    let earlier = Utc::now() - Duration::hours(1);
    sqlx::query!(
        "UPDATE sessions SET seen_at = ? WHERE id = ?",
        earlier,
        mac.id
    )
    .execute(pool)
    .await
    .expect("seen an hour ago");

    let (listed, all) = Session::browsers(pool, user.id, laptop.id)
        .await
        .expect("listed");
    let names: Vec<&str> = listed.iter().map(|b| b.browser.as_str()).collect();
    assert_eq!(names, ["Edge on Windows", "Safari on an iPhone", BROWSER]);
    assert_eq!(all, 3);
    // The browser asking first, though another was used after it.
    let (listed, _) = Session::browsers(pool, user.id, mac.id)
        .await
        .expect("listed");
    assert_eq!(listed[0].id, mac.id);

    assert!(
        !Session::close_of(pool, user.id, stranger.id)
            .await
            .expect("asked"),
        "another user's session is not the user's to close"
    );
    assert!(
        Session::close_of(pool, user.id, phone.id)
            .await
            .expect("closed")
    );
    assert_eq!(Session::count(pool, user.id).await.expect("counted"), 2);

    Session::close_others(pool, user.id, laptop.id)
        .await
        .expect("closed");
    let (listed, all) = Session::browsers(pool, user.id, laptop.id)
        .await
        .expect("listed");
    assert_eq!((listed.len(), all), (1, 1));
    assert_eq!(listed[0].id, laptop.id);
    assert_eq!(Session::count(pool, other.id).await.expect("counted"), 1);
}

/// The account page lists at most `BROWSERS_LISTED` browsers, this one
/// among them however long ago it was used, and counts them all.
#[tokio::test]
#[serial]
async fn a_long_list_of_browsers_is_cut_and_counted() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "many@example.com").await;
    let (_, first) = open(pool, &user, BROWSER).await;
    let earlier = Utc::now() - Duration::hours(1);
    sqlx::query!(
        "UPDATE sessions SET seen_at = ? WHERE id = ?",
        earlier,
        first.id
    )
    .execute(pool)
    .await
    .expect("seen an hour ago");
    for _ in 0..BROWSERS_LISTED + 4 {
        open(pool, &user, "Safari on an iPhone").await;
    }
    let (listed, all) = Session::browsers(pool, user.id, first.id)
        .await
        .expect("listed");
    assert_eq!(
        listed.len(),
        usize::try_from(BROWSERS_LISTED).expect("small")
    );
    assert_eq!(all, BROWSERS_LISTED + 5);
    assert_eq!(listed[0].id, first.id, "this browser first");
}

/// A session is proven at its sign-in, for fifteen minutes; a password
/// typed later proves it again.
#[tokio::test]
#[serial]
async fn a_proof_holds_fifteen_minutes() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "proof@example.com").await;

    let (secret, opened) = open(pool, &user, BROWSER).await;
    assert!(opened.proven(), "proven at the sign-in");
    let past = Utc::now() - Duration::minutes(16);
    sqlx::query!(
        "UPDATE sessions SET proven_at = ? WHERE id = ?",
        past,
        opened.id
    )
    .execute(pool)
    .await
    .expect("moved into the past");
    let found = Session::find(pool, &secret)
        .await
        .expect("read")
        .expect("live");
    assert!(!found.proven(), "sixteen minutes later");

    Session::prove(pool, opened.id).await.expect("proven");
    let found = Session::find(pool, &secret)
        .await
        .expect("read")
        .expect("live");
    assert!(found.proven(), "a password typed again");
}
