use app::{
    app::App,
    models::{roles::Role, users},
    sql,
    tasks::user_create,
    views::layout::absolute,
};
use loco_rs::{task, testing::prelude::*};

use loco_rs::boot::run_task;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn test_can_run_user_create() {
    let boot = boot_test::<App>().await.unwrap();

    let email = "test@example.com";
    let user = users::Model::find_by_email(&boot.app_context.db, email).await;
    assert!(user.is_err());

    let vars = task::Vars::from_cli_args(vec![
        ("email".to_string(), email.to_string()),
        ("name".to_string(), "Test User".to_string()),
        ("password".to_string(), "securepassword".to_string()),
    ]);
    assert!(
        run_task::<App>(&boot.app_context, Some(&"user:create".to_string()), &vars)
            .await
            .is_ok()
    );

    let deliveries = boot.app_context.mailer.unwrap().deliveries();
    assert_eq!(deliveries.count, 1, "Exactly one email should be sent");

    let user = users::Model::find_by_email(&boot.app_context.db, email).await;
    assert!(user.is_ok());
}

/// `role:admin` makes an admin (src/models/roles.rs); a word that is no
/// role creates nobody.
#[tokio::test]
#[serial]
async fn the_task_gives_the_role_it_is_told() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;

    let vars = |email: &str, role: &str| {
        task::Vars::from_cli_args(vec![
            ("email".to_string(), email.to_string()),
            ("name".to_string(), "Admin User".to_string()),
            ("password".to_string(), "securepassword".to_string()),
            ("role".to_string(), role.to_string()),
        ])
    };
    run_task::<App>(
        ctx,
        Some(&"user:create".to_string()),
        &vars("admin@example.com", "admin"),
    )
    .await
    .expect("created");
    let admin = users::Model::find_by_email(&ctx.db, "admin@example.com")
        .await
        .expect("the admin");
    assert_eq!(
        Role::of(sql::pool(ctx), admin.id).await.expect("read"),
        Role::Admin
    );

    let err = run_task::<App>(
        ctx,
        Some(&"user:create".to_string()),
        &vars("owner@example.com", "owner"),
    )
    .await
    .expect_err("no such role");
    assert_eq!(err.to_string(), "role:owner is not a role");
    assert!(
        users::Model::find_by_email(&ctx.db, "owner@example.com")
            .await
            .is_err()
    );
}

/// A role typed without its colon (`role admin`) reaches the task unread,
/// as Loco 1.3 hands over every argument: the user is a member, the least a
/// role can do, and the task's summary says so (`Role: member`).
#[tokio::test]
#[serial]
async fn a_role_without_its_colon_makes_a_member() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let vars = task::Vars::from_args(
        [
            "email:typo@example.com",
            "name:Typo",
            "password:securepassword",
            "role",
            "admin",
        ]
        .map(String::from)
        .to_vec(),
    );
    run_task::<App>(ctx, Some(&"user:create".to_string()), &vars)
        .await
        .expect("created");
    let user = users::Model::find_by_email(&ctx.db, "typo@example.com")
        .await
        .expect("the user");
    assert_eq!(
        Role::of(sql::pool(ctx), user.id).await.expect("read"),
        Role::Member
    );
}

/// The address and the name are asked for by name, and either missing
/// creates nobody or sends a mail; the password is optional (the link
/// form, below).
#[tokio::test]
#[serial]
async fn a_missing_argument_is_named_and_creates_nobody() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let all = [
        ("email", "missing@example.com"),
        ("name", "Missing"),
        ("password", "securepassword"),
    ];
    for left_out in ["email", "name"] {
        let vars = task::Vars::from_cli_args(
            all.iter()
                .filter(|(key, _)| *key != left_out)
                .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
                .collect(),
        );
        let err = run_task::<App>(ctx, Some(&"user:create".to_string()), &vars)
            .await
            .expect_err("refused");
        assert_eq!(err.to_string(), format!("{left_out} is mandatory"));
    }
    assert!(
        users::Model::find_by_email(&ctx.db, "missing@example.com")
            .await
            .is_err()
    );
    let deliveries = ctx.mailer.as_ref().expect("stub mailer").deliveries();
    assert_eq!(deliveries.count, 0, "no mail");
}

/// Without a password, the first admin's way: an admin made, its address
/// counted as verified, a reset token given for the printed link, a
/// password nobody knows, and no mail; the same address again creates
/// nobody.
#[tokio::test]
#[serial]
async fn without_a_password_a_link_is_given_and_no_mail_sent() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let vars = task::Vars::from_cli_args(vec![
        ("email".to_string(), "first@example.com".to_string()),
        ("name".to_string(), "First Admin".to_string()),
        ("role".to_string(), "admin".to_string()),
    ]);
    run_task::<App>(ctx, Some(&"user:create".to_string()), &vars)
        .await
        .expect("created");
    let user = users::Model::find_by_email(&ctx.db, "first@example.com")
        .await
        .expect("made");
    assert_eq!(
        Role::of(sql::pool(ctx), user.id).await.expect("read"),
        Role::Admin
    );
    assert!(user.email_verified_at.is_some(), "counted as verified");
    let token = user.reset_token.clone().expect("a link's token");
    assert!(user.reset_sent_at.is_some());
    for guess in ["", "first@example.com", "First Admin", "securepassword"] {
        assert!(
            !user.verify_password(guess).await,
            "a password nobody knows: {guess}"
        );
    }
    let deliveries = ctx.mailer.as_ref().expect("stub mailer").deliveries();
    assert_eq!(deliveries.count, 0, "no mail");
    // What the task prints: the link to this account's reset page.
    let said = user_create::said(ctx, &user, Role::Admin, true).expect("said");
    let link = absolute(&ctx.config.server.host, &format!("/reset?token={token}"));
    assert!(
        said.iter().any(|line| line.trim() == link),
        "{link} in {said:?}"
    );
    assert!(
        run_task::<App>(ctx, Some(&"user:create".to_string()), &vars)
            .await
            .is_err(),
        "the same address again"
    );
}

/// The link's way is the first admin's alone: a member without a password
/// is refused, nobody made, no mail; and a typed password the register
/// route would refuse is refused too.
#[tokio::test]
#[serial]
async fn a_member_needs_a_password_and_a_short_one_is_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let member = task::Vars::from_cli_args(vec![
        ("email".to_string(), "member@example.com".to_string()),
        ("name".to_string(), "Member".to_string()),
    ]);
    let err = run_task::<App>(ctx, Some(&"user:create".to_string()), &member)
        .await
        .expect_err("refused");
    assert!(
        err.to_string()
            .contains("password is mandatory for a member"),
        "{err}"
    );
    let short = task::Vars::from_cli_args(vec![
        ("email".to_string(), "member@example.com".to_string()),
        ("name".to_string(), "Member".to_string()),
        ("password".to_string(), "short".to_string()),
    ]);
    let err = run_task::<App>(ctx, Some(&"user:create".to_string()), &short)
        .await
        .expect_err("refused");
    assert!(err.to_string().contains("password"), "{err}");
    assert!(
        users::Model::find_by_email(&ctx.db, "member@example.com")
            .await
            .is_err()
    );
    let deliveries = ctx.mailer.as_ref().expect("stub mailer").deliveries();
    assert_eq!(deliveries.count, 0, "no mail");
}

/// The welcome mail is sent before the task returns, where the servers'
/// background mode would leave it to a job the task's process ends
/// before: the test's runtime runs no spawned job until the test awaits.
#[tokio::test]
#[serial]
async fn the_welcome_mail_is_sent_before_the_task_returns() {
    let boot = boot_test::<App>().await.unwrap();
    let mut ctx = boot.app_context.clone();
    ctx.config.workers.mode = loco_rs::config::WorkerMode::BackgroundAsync;
    let vars = task::Vars::from_cli_args(vec![
        ("email".to_string(), "welcomed@example.com".to_string()),
        ("name".to_string(), "Welcomed".to_string()),
        ("password".to_string(), "securepassword".to_string()),
    ]);
    run_task::<App>(&ctx, Some(&"user:create".to_string()), &vars)
        .await
        .expect("created");
    let deliveries = ctx.mailer.as_ref().expect("stub mailer").deliveries();
    assert_eq!(deliveries.count, 1, "the welcome mail out already");
}

#[tokio::test]
#[serial]
async fn test_user_email_already_exists() {
    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap();

    let email = "user1@example.com";

    let vars = task::Vars::from_cli_args(vec![
        ("email".to_string(), email.to_string()),
        ("name".to_string(), "Test User".to_string()),
        ("password".to_string(), "securepassword".to_string()),
    ]);
    let err = run_task::<App>(&boot.app_context, Some(&"user:create".to_string()), &vars)
        .await
        .expect_err("err");

    assert_eq!(
        err.to_string(),
        "Failed to create user. err: Entity already exists"
    );

    let deliveries = boot.app_context.mailer.unwrap().deliveries();
    assert_eq!(deliveries.count, 0, "No email should be sent");
}
