//! The `/forgot` page (src/controllers/forgot.rs), the way a person uses
//! it: the form, the reset link mailed, and an unknown address answered
//! alike.

use app::{app::App, models::users};
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::{
    mails::{assert_from_the_configured_sender, mailed_token, unfolded},
    prepare_data::{CSP, user, without_nonce},
};

#[tokio::test]
#[serial]
async fn the_form_mails_a_link_to_the_reset_page() {
    request::<App, _, _>(|request, ctx| async move {
        let email = "forgot@example.com";
        user(&ctx, email, true).await;

        let page = request.get("/forgot").await;
        assert_eq!(page.status_code(), 200);
        assert_eq!(page.header("cache-control"), "no-store");
        let body = page.text();
        for wanted in [
            r#"action="/forgot""#,
            r#"autocomplete="username""#,
            r#"hx-sync="this:drop""#,
            r#"x-bind:aria-busy="sending""#,
            r#"href="/login""#,
        ] {
            assert!(body.contains(wanted), "{wanted}: {body}");
        }

        let sent = request
            .post("/forgot")
            .add_header("sec-fetch-site", "same-origin")
            .form(&serde_json::json!({ "email": email }))
            .await;
        assert_eq!(sent.status_code(), 200);
        assert_eq!(sent.header("hx-push-url"), "false");
        assert!(sent.text().contains("Check your mail"));

        let user = users::Model::find_by_email(&ctx.db, email)
            .await
            .expect("the user");
        let token = mailed_token(&ctx, "/reset");
        // The row keeps the token's digest, never the token.
        assert_eq!(user.reset_token, Some(app::secret::digest(&token)));
        assert!(user.reset_sent_at.is_some());

        let deliveries = ctx.mailer.expect("stub mailer").deliveries();
        assert_eq!(deliveries.count, 1, "the reset mail");
        // To the `/reset` page (controllers/reset.rs), from `server.host`.
        let mail = unfolded(&deliveries.messages[0]);
        assert_from_the_configured_sender(&mail);
        assert!(
            mail.contains(&format!("http://localhost:5150/reset?token={token}")),
            "the link does not start with server.host:\n{mail}"
        );
    })
    .await;
}

/// An address with no account gets the page an account's does, and no
/// mail goes anywhere.
#[tokio::test]
#[serial]
async fn an_unknown_address_is_answered_alike() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, "known@example.com", true).await;
        let known = request
            .post("/forgot")
            .form(&serde_json::json!({ "email": "known@example.com" }))
            .await;
        let unknown = request
            .post("/forgot")
            .form(&serde_json::json!({ "email": "nobody@example.com" }))
            .await;
        assert_eq!(known.status_code(), unknown.status_code());
        assert_eq!(
            without_nonce(&known.header(CSP), &known.text()),
            without_nonce(&unknown.header(CSP), &unknown.text())
        );
        assert_eq!(
            ctx.mailer.expect("stub mailer").deliveries().count,
            1,
            "a mail for the account alone"
        );
    })
    .await;
}

/// A second post while the first link is live mails nothing and replaces
/// nothing: whoever knows the address can't spend the person's link, nor
/// fill their inbox. The page says the same.
#[tokio::test]
#[serial]
async fn a_live_link_is_kept_and_not_mailed_again() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, "known@example.com", true).await;
        let form = serde_json::json!({ "email": "known@example.com" });
        let first = request.post("/forgot").form(&form).await;
        let token = mailed_token(&ctx, "/reset");
        let second = request.post("/forgot").form(&form).await;
        assert_eq!(
            without_nonce(&first.header(CSP), &first.text()),
            without_nonce(&second.header(CSP), &second.text())
        );
        assert_eq!(
            ctx.mailer.as_ref().expect("stub mailer").deliveries().count,
            1,
            "one mail"
        );
        let done = request
            .post("/reset")
            .form(&serde_json::json!({ "token": token, "password": "a-new-password" }))
            .await;
        assert_eq!(done.status_code(), 200);
        assert!(
            done.text().contains("Your password is changed"),
            "{}",
            done.text()
        );
    })
    .await;
}

/// Another site's page cannot send an account's reset mail.
#[tokio::test]
#[serial]
async fn another_sites_post_mails_nothing() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, "known@example.com", true).await;
        let res = request
            .post("/forgot")
            .add_header("sec-fetch-site", "cross-site")
            .form(&serde_json::json!({ "email": "known@example.com" }))
            .await;
        assert_eq!(res.status_code(), 403);
        assert_eq!(ctx.mailer.expect("stub mailer").deliveries().count, 0);
    })
    .await;
}
