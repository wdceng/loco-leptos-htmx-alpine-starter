use app::{
    app::App,
    models::users::{self, Model, RegisterParams},
};
use chrono::{Duration, offset::Local};
use insta::assert_debug_snapshot;
use loco_rs::{model::ModelError, testing::prelude::*};
use sea_orm::{ActiveModelTrait, ActiveValue, IntoActiveModel};
use serial_test::serial;

macro_rules! configure_insta {
    ($($expr:expr),*) => {
        let mut settings = insta::Settings::clone_current();
        settings.set_prepend_module_to_snapshot(false);
        settings.set_snapshot_suffix("users");
        let _guard = settings.bind_to_scope();
    };
}

#[tokio::test]
#[serial]
async fn test_can_validate_model() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");

    let invalid_user = users::ActiveModel {
        name: ActiveValue::set("1".to_string()),
        email: ActiveValue::set("invalid-email".to_string()),
        ..Default::default()
    };

    let res = invalid_user.insert(&boot.app_context.db).await;

    assert_debug_snapshot!(res);
}

#[tokio::test]
#[serial]
async fn can_create_with_password() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");

    let params = RegisterParams {
        email: "test@framework.com".to_string(),
        password: "1234".into(),
        name: "framework".to_string(),
    };

    let user = Model::create_with_password(&boot.app_context.db, &params)
        .await
        .expect("a user should be created");

    // Snapshot only the fields this test is about, never the whole `Model`.
    // A whole-model snapshot encodes every column, so adding one field to
    // `users` — the first thing most apps do — fails every such test at once
    // and buries the one real change in a pile of mechanical re-blessing.
    // Anything the snapshot does not cover, assert directly:
    assert!(
        user.password.starts_with("$argon2id$"),
        "the password must be stored hashed, never in the clear"
    );
    assert_debug_snapshot!((user.email, user.name));
}
#[tokio::test]
#[serial]
async fn handle_create_with_password_with_duplicate() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let new_user = Model::create_with_password(
        &boot.app_context.db,
        &RegisterParams {
            email: "user1@example.com".to_string(),
            password: "1234".into(),
            name: "framework".to_string(),
        },
    )
    .await;

    assert_debug_snapshot!(new_user);
}

/// Two sign-ups of one address at once: one account, the other told it is
/// taken, never a database error.
#[tokio::test]
#[serial]
async fn two_sign_ups_of_one_address_at_once_make_one_account() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    let db = &boot.app_context.db;
    let params = RegisterParams {
        email: "twice@example.com".to_string(),
        password: "12341234".into(),
        name: "Twice".to_string(),
    };
    let (first, second) = tokio::join!(
        Model::create_with_password(db, &params),
        Model::create_with_password(db, &params)
    );
    let mut results = [first, second];
    results.sort_by_key(Result::is_err);
    assert!(results[0].is_ok(), "{results:?}");
    assert!(
        matches!(results[1], Err(ModelError::EntityAlreadyExists)),
        "{results:?}"
    );
}

#[tokio::test]
#[serial]
async fn can_find_by_email() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let existing_user = Model::find_by_email(&boot.app_context.db, "user1@example.com").await;
    let non_existing_user_results =
        Model::find_by_email(&boot.app_context.db, "un@existing-email.com").await;

    // Narrowed on purpose — see `can_create_with_password` above.
    assert_debug_snapshot!(existing_user.map(|user| (user.email, user.name)));
    assert_debug_snapshot!(non_existing_user_results.map(|user| (user.email, user.name)));
}

#[tokio::test]
#[serial]
async fn can_find_by_pid() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let existing_user =
        Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111").await;
    let non_existing_user_results =
        Model::find_by_pid(&boot.app_context.db, "23232323-2323-2323-2323-232323232323").await;

    // Narrowed on purpose — see `can_create_with_password` above.
    assert_debug_snapshot!(existing_user.map(|user| (user.pid, user.email)));
    assert_debug_snapshot!(non_existing_user_results.map(|user| (user.pid, user.email)));
}

#[tokio::test]
#[serial]
async fn can_verification_token() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID");

    assert!(
        user.email_verification_sent_at.is_none(),
        "Expected no email verification sent timestamp"
    );
    assert!(
        user.email_verification_token.is_none(),
        "Expected no email verification token"
    );

    let result = user
        .into_active_model()
        .set_email_verification_sent(&boot.app_context.db)
        .await;

    assert!(result.is_ok(), "Failed to set email verification sent");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID after setting verification sent");

    assert!(
        user.email_verification_sent_at.is_some(),
        "Expected email verification sent timestamp to be present"
    );
    assert!(
        user.email_verification_token.is_some(),
        "Expected email verification token to be present"
    );
}

#[tokio::test]
#[serial]
async fn can_set_forgot_password_sent() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID");

    assert!(
        user.reset_sent_at.is_none(),
        "Expected no reset sent timestamp"
    );
    assert!(user.reset_token.is_none(), "Expected no reset token");

    let (_, token) = user
        .into_active_model()
        .set_forgot_password_sent(&boot.app_context.db)
        .await
        .expect("Failed to set forgot password sent");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID after setting forgot password sent");

    assert!(
        user.reset_sent_at.is_some(),
        "Expected reset sent timestamp to be present"
    );
    // The row keeps the token's digest: the token finds the account, what
    // a copy of the database holds finds nothing.
    let digest = app::secret::digest(&token);
    assert_eq!(user.reset_token.as_deref(), Some(digest.as_str()));
    assert!(
        Model::find_by_reset_token(&boot.app_context.db, &token)
            .await
            .is_ok()
    );
    assert!(
        Model::find_by_reset_token(&boot.app_context.db, &digest)
            .await
            .is_err()
    );
}

/// A new link is decided in the one write: none while one mailed within
/// `LINK_MAIL_MINUTES` stands, against the time Sea-ORM wrote too; one
/// again once that time has passed, its token the one the row keeps.
#[tokio::test]
#[serial]
async fn a_new_link_goes_once_in_its_minutes() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");
    let ctx = &boot.app_context;
    let pool = app::sql::pool(ctx);
    let user = Model::find_by_pid(&ctx.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("the user");

    for link in [users::Link::Reset, users::Link::Verification] {
        let first = Model::renew_link(pool, user.id, link)
            .await
            .expect("written");
        assert!(first.is_some(), "{link:?}: the first link");
        let again = Model::renew_link(pool, user.id, link).await.expect("asked");
        assert_eq!(again, None, "{link:?}: one within the minutes");
    }

    // Sea-ORM's own time, past the minutes: a new one goes.
    let row = Model::find_by_pid(&ctx.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("the user");
    let past = Local::now() - Duration::minutes(users::LINK_MAIL_MINUTES + 1);
    let mut active = row.into_active_model();
    active.reset_sent_at = ActiveValue::set(Some(past.into()));
    active.update(&ctx.db).await.expect("moved into the past");
    let token = Model::renew_link(pool, user.id, users::Link::Reset)
        .await
        .expect("written")
        .expect("a new link");
    assert!(Model::find_by_reset_token(&ctx.db, &token).await.is_ok());

    // Sea-ORM's own time, within the minutes: none.
    let row = Model::find_by_pid(&ctx.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("the user");
    let lately = Local::now() - Duration::minutes(users::LINK_MAIL_MINUTES - 1);
    let mut active = row.into_active_model();
    active.reset_sent_at = ActiveValue::set(Some(lately.into()));
    active.update(&ctx.db).await.expect("moved");
    assert_eq!(
        Model::renew_link(pool, user.id, users::Link::Reset)
            .await
            .expect("asked"),
        None
    );
}

#[tokio::test]
#[serial]
async fn can_verified() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID");

    assert!(
        user.email_verified_at.is_none(),
        "Expected email to be unverified"
    );

    let result = user
        .into_active_model()
        .verified(&boot.app_context.db)
        .await;

    assert!(result.is_ok(), "Failed to mark email as verified");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID after verification");

    assert!(
        user.email_verified_at.is_some(),
        "Expected email to be verified"
    );
}

#[tokio::test]
#[serial]
async fn can_reset_password() {
    configure_insta!();

    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID");

    assert!(
        user.verify_password(&"12341234".into()).await,
        "Password verification failed for original password"
    );

    let result = user
        .clone()
        .into_active_model()
        .reset_password(&boot.app_context.db, &"new-password".into())
        .await;

    assert!(result.is_ok(), "Failed to reset password");

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .expect("Failed to find user by PID after password reset");

    assert!(
        user.verify_password(&"new-password".into()).await,
        "Password verification failed for new password"
    );
}

/// A sign-in's check: the account for its own password, none for a wrong
/// one or an address with no account.
#[tokio::test]
#[serial]
async fn find_by_password_finds_the_account_for_its_password_alone() {
    let boot = boot_test::<App>()
        .await
        .expect("Failed to boot test application");
    seed::<App>(&boot.app_context)
        .await
        .expect("Failed to seed database");
    let db = &boot.app_context.db;

    let found = Model::find_by_password(db, "user1@example.com", &"12341234".into())
        .await
        .expect("read");
    assert_eq!(
        found.map(|user| user.pid.to_string()).as_deref(),
        Some("11111111-1111-1111-1111-111111111111")
    );
    for (email, password) in [
        ("user1@example.com", "wrong-password"),
        ("nobody@example.com", "12341234"),
    ] {
        let found = Model::find_by_password(db, email, &password.into())
            .await
            .expect("read");
        assert!(found.is_none(), "{email}");
    }
}

#[tokio::test]
#[serial]
async fn magic_link() {
    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap();

    let user = Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
        .await
        .unwrap();

    assert!(
        user.magic_link_token.is_none(),
        "Magic link token should be initially unset"
    );
    assert!(
        user.magic_link_expiration.is_none(),
        "Magic link expiration should be initially unset"
    );

    let create_result = user
        .into_active_model()
        .create_magic_link(&boot.app_context.db)
        .await;

    assert!(
        create_result.is_ok(),
        "Failed to create magic link: {:?}",
        create_result.unwrap_err()
    );

    let updated_user =
        Model::find_by_pid(&boot.app_context.db, "11111111-1111-1111-1111-111111111111")
            .await
            .expect("Failed to refetch user after magic link creation");

    assert!(
        updated_user.magic_link_token.is_some(),
        "Magic link token should be set after creation"
    );

    let magic_link_token = updated_user.magic_link_token.unwrap();
    assert_eq!(
        magic_link_token.len(),
        users::MAGIC_LINK_LENGTH as usize,
        "Magic link token length does not match expected length"
    );

    assert!(
        updated_user.magic_link_expiration.is_some(),
        "Magic link expiration should be set after creation"
    );

    let now = Local::now();
    let should_expired_at = now + Duration::minutes(users::MAGIC_LINK_EXPIRATION_MIN.into());
    let actual_expiration = updated_user.magic_link_expiration.unwrap();

    assert!(
        actual_expiration >= now,
        "Magic link expiration should be in the future or now"
    );

    assert!(
        actual_expiration <= should_expired_at,
        "Magic link expiration exceeds expected maximum expiration time"
    );
}
