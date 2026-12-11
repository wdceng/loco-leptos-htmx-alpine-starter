//! A sign-in's code checked (src/models/sign_ins.rs) by a request that
//! read its sign-in before another closed it: two posts of the right code
//! at once, or the sign-in closed meanwhile from the account page. Each
//! check here is the later request's, with the row it had read.

use app::{
    app::App,
    models::{
        auth_events,
        sessions::Session,
        sign_ins::{Checked, SignIn},
    },
    sql,
};
use loco_rs::testing::prelude::*;
use serial_test::serial;

use crate::requests::prepare_data::user;

/// The right code checked twice: the first closes the sign-in in its own
/// write, so the second, which read the sign-in before, finds it gone,
/// opens nothing and counts no wrong try.
#[tokio::test]
#[serial]
async fn a_right_code_opens_one_session_alone() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let id = user(ctx, "twice@example.com", false).await.id;
    let (secret, code, sign_in) = SignIn::open(pool, id, true).await.expect("opened");

    let first = sign_in.check(pool, &secret, &code).await.expect("checked");
    assert_eq!(first, Checked::Right);
    assert_eq!(
        SignIn::find(pool, &secret).await.expect("read"),
        None,
        "closed by the right code"
    );
    let second = sign_in.check(pool, &secret, &code).await.expect("checked");
    assert_eq!(second, Checked::Gone);
    assert_eq!(
        auth_events::failures(pool, id).await.expect("counted"),
        0,
        "no wrong try counted"
    );
}

/// A sign-in closed meanwhile ("sign out every other browser"): its code,
/// posted from the page read before, finds it gone and counts no wrong try.
#[tokio::test]
#[serial]
async fn a_code_for_a_sign_in_closed_meanwhile_counts_nothing() {
    let boot = boot_test::<App>().await.expect("the app boots");
    let ctx = &boot.app_context;
    let pool = sql::pool(ctx);
    let user = user(ctx, "closed@example.com", false).await;
    let id = user.id;
    let (secret, code, sign_in) = SignIn::open(pool, id, true).await.expect("opened");
    let (_, kept) = Session::open(pool, &user, "a browser")
        .await
        .expect("opened")
        .expect("a session");
    Session::close_other_ways_in(pool, id, kept.id)
        .await
        .expect("closed");

    let checked = sign_in.check(pool, &secret, &code).await.expect("checked");
    assert_eq!(checked, Checked::Gone);
    assert_eq!(
        auth_events::failures(pool, id).await.expect("counted"),
        0,
        "no wrong try counted"
    );
}
