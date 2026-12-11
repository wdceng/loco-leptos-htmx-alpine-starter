//! The account page (src/controllers/account.rs), the way a person uses
//! it: their browsers, each signed out on its own or all but this one, a
//! new password, and the account deleted.

use app::{
    app::App,
    models::{
        auth_events::{self, Event},
        sessions::{self, Session},
        sign_ins::SignIn,
        users,
    },
    sql, uploads,
};
use chrono::{Duration, Utc};
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::{
    html::assert_field_refused,
    mails::{assert_from_the_configured_sender, subject, unfolded},
    prepare_data::{PASSWORD, WantsPage, session_cookie, signs_in, user},
};

const EMAIL: &str = "account@example.com";
const MAC: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10.15; rv:140.0) Gecko/20100101 Firefox/140.0";
const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Mobile/15E148 Safari/604.1";

/// The session id behind `cookie` (`session=…`).
async fn session_id(ctx: &loco_rs::app::AppContext, cookie: &str) -> i64 {
    let secret = cookie.strip_prefix("session=").expect("the session cookie");
    Session::find(sql::pool(ctx), secret)
        .await
        .expect("read")
        .expect("live")
        .id
}

#[tokio::test]
#[serial]
async fn nobody_signed_in_is_sent_to_the_sign_in() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/account").wants_page().await;
        assert_eq!(res.status_code(), 303);
        assert_eq!(res.header("location"), "/login");
    })
    .await;
}

/// The shell's header on `body`, from its tag to its end.
fn header(body: &str) -> &str {
    let start = body
        .find("<header")
        .unwrap_or_else(|| panic!("no header: {body}"));
    let end = body[start..]
        .find("</header>")
        .unwrap_or_else(|| panic!("no header's end: {body}"));
    &body[start..start + end]
}

/// The header links the sign-in on a page anyone may see, never on one
/// that knows its visitor is signed in: the account page. The page after
/// a deleted account links it again.
#[tokio::test]
#[serial]
async fn a_signed_in_page_links_no_sign_in() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        let cookie = session_cookie(&request, EMAIL, MAC).await;
        let link = r#"href="/login""#;
        let body = request
            .get("/account")
            .add_header("cookie", cookie)
            .await
            .text();
        assert!(!header(&body).contains(link), "/account: {}", header(&body));
        for path in ["/", "/login", "/account/deleted"] {
            let body = request.get(path).await.text();
            assert!(header(&body).contains(link), "{path}: {}", header(&body));
        }
    })
    .await;
}

/// The page lists where the user is signed in, this browser marked; one
/// other signed out by its button, then every other.
#[tokio::test]
#[serial]
async fn the_browsers_are_listed_and_signed_out() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let phone = session_cookie(&request, EMAIL, IPHONE).await;
        let third = session_cookie(&request, EMAIL, MAC).await;

        let page = request
            .get("/account")
            .add_header("cookie", here.clone())
            .await;
        assert_eq!(page.status_code(), 200);
        assert_eq!(page.header("cache-control"), "no-store");
        let body = page.text();
        for wanted in [
            "Firefox on a Mac (this browser)",
            "Safari on an iPhone",
            r#"name="robots" content="noindex""#,
            r#"action="/account/browsers/close-others""#,
            r#"action="/logout""#,
        ] {
            assert!(body.contains(wanted), "{wanted}: {body}");
        }

        let phone_id = session_id(&ctx, &phone).await;
        let closed = request
            .post(&format!("/account/browsers/{phone_id}/close"))
            .add_header("cookie", here.clone())
            .await;
        assert_eq!(closed.status_code(), 303);
        assert_eq!(closed.header("location"), "/account");
        let pool = sql::pool(&ctx);
        assert_eq!(Session::count(pool, user.id).await.expect("counted"), 2);

        // A browser that typed the password and waits for its code is
        // another way in, signed out with the rest.
        let (waiting, _, _) = SignIn::open(pool, user.id, true).await.expect("opened");
        let rest = request
            .post("/account/browsers/close-others")
            .add_header("cookie", here.clone())
            .await;
        assert_eq!(rest.status_code(), 303);
        assert_eq!(Session::count(pool, user.id).await.expect("counted"), 1);
        assert!(SignIn::find(pool, &waiting).await.expect("read").is_none());
        let gone = request
            .get("/account")
            .add_header("cookie", third)
            .wants_page()
            .await;
        assert_eq!(gone.status_code(), 303, "the third browser is signed out");
    })
    .await;
}

/// Another user's session id closes nothing.
#[tokio::test]
#[serial]
async fn another_users_browser_is_not_yours_to_sign_out() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        user(&ctx, "other@example.com", true).await;
        let mine = session_cookie(&request, EMAIL, MAC).await;
        let theirs = session_cookie(&request, "other@example.com", MAC).await;
        let theirs_id = session_id(&ctx, &theirs).await;

        request
            .post(&format!("/account/browsers/{theirs_id}/close"))
            .add_header("cookie", mine)
            .await;
        let still = request.get("/account").add_header("cookie", theirs).await;
        assert_eq!(still.status_code(), 200, "their session stays");
    })
    .await;
}

/// A new password is told by mail, naming the browser and the way to
/// another: a change nobody asked for is someone else's (OWASP ASVS 4.0.3,
/// 2.2.3).
#[tokio::test]
#[serial]
async fn a_new_password_is_told_by_mail() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let mailer = ctx.mailer.as_ref().expect("stub mailer");
        let before = mailer.deliveries().count;
        let done = request
            .post("/account/password")
            .add_header("cookie", here)
            .add_header("user-agent", MAC)
            .form(&serde_json::json!({ "current": PASSWORD, "password": "a-new-password" }))
            .await;
        assert_eq!(done.status_code(), 200);
        let deliveries = mailer.deliveries();
        assert_eq!(deliveries.count, before + 1, "the password's mail");
        let mail = unfolded(&deliveries.messages[before]);
        assert_from_the_configured_sender(&mail);
        assert!(subject(&mail).contains("password was changed"), "{mail}");
        assert!(mail.contains("Firefox on a Mac"), "{mail}");
        assert!(mail.contains("http://localhost:5150/forgot"), "{mail}");
    })
    .await;
}

/// A new password needs the current one and the rule; it signs out every
/// other browser and is the one that signs in.
#[tokio::test]
#[serial]
async fn a_new_password_needs_the_current_one_and_signs_out_the_rest() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        session_cookie(&request, EMAIL, IPHONE).await;

        let wrong = request
            .post("/account/password")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "current": "not-it", "password": "a-new-password" }))
            .await;
        assert_eq!(wrong.status_code(), 400);
        let body = wrong.text();
        assert!(body.contains("<title>Error: Your account | "), "{body}");
        assert!(body.contains("That isn't your current password."), "{body}");
        // The field refused is the one marked, and the one pointing at the
        // reason.
        assert_field_refused(&body, "current", "password-problem");

        let short = request
            .post("/account/password")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "current": PASSWORD, "password": "short" }))
            .await;
        assert_eq!(short.status_code(), 400);
        let body = short.text();
        assert!(body.contains("must be 8 to 128 characters"));
        assert_field_refused(&body, "password", "password-problem");

        let done = request
            .post("/account/password")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "current": PASSWORD, "password": "a-new-password" }))
            .await;
        assert_eq!(done.status_code(), 200);
        assert_eq!(done.header("hx-push-url"), "false");
        assert!(done.text().contains("Your password is changed"));
        assert_eq!(
            Session::count(sql::pool(&ctx), user.id)
                .await
                .expect("counted"),
            1,
            "this browser alone"
        );
        assert!(signs_in(&request, EMAIL, "a-new-password").await);
        assert!(!signs_in(&request, EMAIL, PASSWORD).await);
    })
    .await;
}

/// A password asked again is counted per account: the fifth wrong one
/// mails the person, naming the browser; the sixth waits, unchecked, and
/// mails no one; the deletion's meets the same wait.
#[tokio::test]
#[serial]
async fn a_password_asked_again_waits_after_five_and_tells_the_owner() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let mailer = ctx.mailer.as_ref().expect("stub mailer");
        let before = mailer.deliveries().count;
        let wrong = || {
            request
                .post("/account/password")
                .add_header("cookie", here.clone())
                .add_header("user-agent", MAC)
                .form(&serde_json::json!({ "current": "not-it", "password": "a-new-password" }))
                .into_future()
        };
        for _ in 1..auth_events::FREE_TRIES {
            assert!(
                wrong()
                    .await
                    .text()
                    .contains("That isn't your current password.")
            );
        }
        assert_eq!(mailer.deliveries().count, before, "nothing told yet");
        assert!(
            wrong()
                .await
                .text()
                .contains("That isn't your current password.")
        );
        let deliveries = mailer.deliveries();
        assert_eq!(deliveries.count, before + 1, "the fifth told");
        let mail = unfolded(&deliveries.messages[before]);
        assert!(subject(&mail).contains("Wrong passwords"), "{mail}");
        assert!(mail.contains("Firefox on a Mac"), "{mail}");

        // Within the wait, even the right one is not checked.
        let waits = request
            .post("/account/password")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "current": PASSWORD, "password": "a-new-password" }))
            .await;
        assert_eq!(waits.status_code(), 400);
        let body = waits.text();
        assert!(
            body.contains("Too many wrong tries. Try again in"),
            "{body}"
        );
        assert_field_refused(&body, "current", "password-problem");

        let past = Utc::now() - Duration::hours(1);
        sqlx::query!(
            "UPDATE sessions SET proven_at = ? WHERE user_id = ?",
            past,
            user.id
        )
        .execute(sql::pool(&ctx))
        .await
        .expect("proved an hour ago");
        let delete = request
            .post("/account/delete")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "password": PASSWORD }))
            .await;
        assert_eq!(delete.status_code(), 400);
        assert!(delete.text().contains("Too many wrong tries. Try again in"));
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_ok());
        assert_eq!(
            mailer.deliveries().count,
            before + 1,
            "the fifth alone told"
        );
        // Last: a complete sign-in ends the streak.
        assert!(signs_in(&request, EMAIL, PASSWORD).await, "unchanged");
    })
    .await;
}

/// A right password asked again proves the session: the deletion that
/// follows asks for none.
#[tokio::test]
#[serial]
async fn a_right_password_asked_again_proves_the_session() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let pool = sql::pool(&ctx);
        let past = Utc::now() - Duration::hours(1);
        sqlx::query!(
            "UPDATE sessions SET proven_at = ? WHERE user_id = ?",
            past,
            user.id
        )
        .execute(pool)
        .await
        .expect("proved an hour ago");
        // Right, then the new password's rule refuses it: the proof stays.
        let short = request
            .post("/account/password")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "current": PASSWORD, "password": "short" }))
            .await;
        assert_eq!(short.status_code(), 400);
        assert_eq!(
            auth_events::failures(pool, user.id).await.expect("counted"),
            0,
            "a right one is no failure"
        );
        let deleted = request
            .post("/account/delete")
            .add_header("cookie", here)
            .form(&serde_json::json!({}))
            .await;
        assert_eq!(deleted.status_code(), 303, "{}", deleted.text());
    })
    .await;
}

/// Deleting asks for the password once the sign-in is older than fifteen
/// minutes, and not before; the account and its sessions go, the cookie
/// with them.
#[tokio::test]
#[serial]
async fn the_account_is_deleted_with_the_password_or_a_fresh_proof() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let pool = sql::pool(&ctx);

        // Fresh from the sign-in: no password field. The step asked in a
        // modal dialog (views/parts.rs), its button opening it by its
        // command.
        let page = request
            .get("/account")
            .add_header("cookie", here.clone())
            .await;
        let body = page.text();
        assert!(!body.contains(r#"id="delete-password""#));
        for wanted in [
            r#"commandfor="delete-account" command="show-modal""#,
            r#"<dialog id="delete-account" closedby="any""#,
            // Cancel, where the focus goes as it opens (views/parts.rs).
            r#"commandfor="delete-account" command="close""#,
            r#"data-cancel="""#,
        ] {
            assert!(body.contains(wanted), "{wanted}: {body}");
        }

        // An hour later: the password, and a wrong one keeps the account.
        let past = Utc::now() - Duration::hours(1);
        sqlx::query!(
            "UPDATE sessions SET proven_at = ? WHERE user_id = ?",
            past,
            user.id
        )
        .execute(pool)
        .await
        .expect("proved an hour ago");
        let page = request
            .get("/account")
            .add_header("cookie", here.clone())
            .await;
        let body = page.text();
        let field = body
            .split(r#"id="delete-password""#)
            .nth(1)
            .and_then(|rest| rest.split('>').next())
            .expect("the password field");
        assert!(
            !field.contains("autofocus"),
            "no autofocus in a dialog: {field}"
        );
        assert!(!body.contains("data-reopen"), "closed until asked");
        let wrong = request
            .post("/account/delete")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "password": "not-it" }))
            .await;
        assert_eq!(wrong.status_code(), 400);
        let body = wrong.text();
        assert!(body.contains("That isn't your current password."));
        // Refused, the dialog opens again as the page arrives, modal
        // (`data-reopen`, islands/dialogs.rs), its line and its field
        // focused inside it.
        let dialog = body
            .split(r#"<dialog id="delete-account""#)
            .nth(1)
            .and_then(|rest| rest.split("</dialog>").next())
            .expect("the dialog again");
        assert!(dialog.contains(r#"data-reopen="""#), "{dialog}");
        assert_field_refused(dialog, "delete-password", "delete-problem");
        // None typed: the page drawn while the sign-in was fresh, posted
        // after; the answer asks for it rather than calling it wrong.
        let none = request
            .post("/account/delete")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({}))
            .await;
        assert_eq!(none.status_code(), 400);
        assert!(
            none.text()
                .contains("Type your password to delete the account."),
            "{}",
            none.text()
        );
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_ok());

        // A second step waiting and a wrong code on the account: rows of
        // its own the deletion must take with it.
        let (waiting, _, _) = SignIn::open(pool, user.id, true).await.expect("opened");
        auth_events::record(pool, user.id, Event::CodeWrong)
            .await
            .expect("recorded");
        // The wrong password above counted too; the empty post not.
        assert_eq!(
            auth_events::failures(pool, user.id).await.expect("counted"),
            2
        );

        let deleted = request
            .post("/account/delete")
            .add_header("cookie", here.clone())
            .form(&serde_json::json!({ "password": PASSWORD }))
            .await;
        assert_eq!(deleted.status_code(), 303);
        assert_eq!(deleted.header("location"), "/account/deleted");
        // The session's cookie and the way back (src/return_to.rs), both
        // taken away.
        let taken: Vec<&str> = deleted
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|value| value.to_str().ok())
            .filter(|value| value.contains("Max-Age=0"))
            .collect();
        for name in ["session=", "return="] {
            assert!(
                taken.iter().any(|value| value.starts_with(name)),
                "{name} {taken:?}"
            );
        }
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_err());
        // The database's cascade, nothing deleted by hand: the sessions,
        // the sign-in and the events went with the account's row.
        assert_eq!(Session::count(pool, user.id).await.expect("counted"), 0);
        assert!(SignIn::find(pool, &waiting).await.expect("read").is_none());
        assert_eq!(
            auth_events::failures(pool, user.id).await.expect("counted"),
            0
        );

        let after = request.get("/account/deleted").await;
        assert_eq!(after.status_code(), 200);
        assert!(after.text().contains("Your account is deleted"));
    })
    .await;
}

/// Another site's page can't sign out, change a password or delete.
#[tokio::test]
#[serial]
async fn another_sites_post_changes_nothing() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        for (path, form) in [
            ("/account/browsers/close-others", serde_json::json!({})),
            (
                "/account/password",
                serde_json::json!({ "current": PASSWORD, "password": "a-new-password" }),
            ),
            (
                "/account/delete",
                serde_json::json!({ "password": PASSWORD }),
            ),
        ] {
            let res = request
                .post(path)
                .add_header("cookie", here.clone())
                .add_header("sec-fetch-site", "cross-site")
                .form(&form)
                .await;
            assert_eq!(res.status_code(), 403, "{path}");
        }
        assert!(users::Model::find_by_email(&ctx.db, EMAIL).await.is_ok());
        assert!(signs_in(&request, EMAIL, PASSWORD).await);
    })
    .await;
}

/// A PNG of `width` by `height`, one colour.
fn png(width: u32, height: u32, shade: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbImage::from_pixel(width, height, image::Rgb([shade, 0, 0]))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .expect("a PNG");
    bytes
}

/// The avatar's form as a browser sends it, `picture` in its file field.
fn avatar_form(picture: &[u8]) -> (String, axum::body::Bytes) {
    const BOUNDARY: &str = "picture-boundary";
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"avatar\"; filename=\"me.png\"\r\nContent-Type: image/png\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(picture);
    body.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
    (
        format!("multipart/form-data; boundary={BOUNDARY}"),
        body.into(),
    )
}

/// The avatar's address on the account page.
fn avatar_src(page: &str) -> String {
    page.split(r#"<img src=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("the avatar shown")
        .to_string()
}

/// A picture sent becomes the avatar, served for a year; a new one takes
/// its place and the old file goes; what isn't a picture is refused; the
/// account's deletion takes the file away.
#[tokio::test]
#[serial]
async fn the_avatar_is_made_served_replaced_and_taken_away() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;

        let page = request
            .get("/account")
            .add_header("cookie", here.clone())
            .await
            .text();
        for wanted in [
            r#"enctype="multipart/form-data""#,
            r#"data-shrink="1024""#,
            r#"data-shrink-under="1000000""#,
        ] {
            assert!(page.contains(wanted), "{wanted}: {page}");
        }
        assert!(!page.contains("<img src="), "no avatar yet");

        let (kind, body) = avatar_form(&png(640, 480, 10));
        let sent = request
            .post("/account/avatar")
            .add_header("cookie", here.clone())
            .bytes(body)
            .content_type(&kind)
            .await;
        assert_eq!(sent.status_code(), 200, "{}", sent.text());
        let first = avatar_src(&sent.text());
        assert!(first.starts_with("/uploads/avatars/"), "{first}");
        let file = request.get(&first).await;
        assert_eq!(file.status_code(), 200);
        assert_eq!(file.header("content-type"), "image/jpeg");
        assert_eq!(
            file.header("cache-control"),
            "public, max-age=31536000, immutable"
        );
        let made = image::load_from_memory(file.as_bytes()).expect("a picture");
        assert_eq!((made.width(), made.height()), (256, 256));

        let (kind, body) = avatar_form(&png(500, 500, 200));
        let again = request
            .post("/account/avatar")
            .add_header("cookie", here.clone())
            .bytes(body)
            .content_type(&kind)
            .await;
        let second = avatar_src(&again.text());
        assert_ne!(first, second);
        assert_eq!(
            request.get(&first).await.status_code(),
            404,
            "the old file gone"
        );

        let (kind, body) = avatar_form(b"not a picture");
        let refused = request
            .post("/account/avatar")
            .add_header("cookie", here.clone())
            .bytes(body)
            .content_type(&kind)
            .await;
        assert_eq!(refused.status_code(), 400);
        assert!(refused.text().contains("That isn't a picture we can use"));

        let deleted = request
            .post("/account/delete")
            .add_header("cookie", here)
            .form(&serde_json::json!({}))
            .await;
        assert_eq!(deleted.status_code(), 303);
        assert_eq!(
            request.get(&second).await.status_code(),
            404,
            "gone with the account"
        );
    })
    .await;
}

/// The same picture is one file, whoever sent it: one account replacing it,
/// or deleted, leaves it for the other that still shows it.
#[tokio::test]
#[serial]
async fn a_picture_two_accounts_show_stays_for_the_other() {
    request::<App, _, _>(|request, ctx| async move {
        const OTHER: &str = "other@example.com";
        user(&ctx, EMAIL, true).await;
        user(&ctx, OTHER, true).await;
        let ana = session_cookie(&request, EMAIL, MAC).await;
        let other = session_cookie(&request, OTHER, MAC).await;
        let send = |cookie: String, picture: Vec<u8>| {
            let (kind, body) = avatar_form(&picture);
            request
                .post("/account/avatar")
                .add_header("cookie", cookie)
                .bytes(body)
                .content_type(&kind)
        };
        let shared = avatar_src(&send(ana.clone(), png(300, 300, 50)).await.text());
        assert_eq!(
            avatar_src(&send(other, png(300, 300, 50)).await.text()),
            shared,
            "one file for one picture"
        );

        // One replaces it: the other still shows it.
        send(ana.clone(), png(300, 300, 150)).await;
        assert_eq!(request.get(&shared).await.status_code(), 200);

        // One shows it again, then is deleted: the other still shows it.
        send(ana.clone(), png(300, 300, 50)).await;
        let deleted = request
            .post("/account/delete")
            .add_header("cookie", ana)
            .form(&serde_json::json!({}))
            .await;
        assert_eq!(deleted.status_code(), 303);
        assert_eq!(request.get(&shared).await.status_code(), 200);
    })
    .await;
}

/// A body over the route's limit is told so, not "choose a picture": the
/// multipart's error was once read as no field at all.
#[tokio::test]
#[serial]
async fn a_picture_over_the_limit_is_told_so() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let (kind, body) = avatar_form(&vec![0; uploads::MAX_BYTES + 1_000_000]);
        let refused = request
            .post("/account/avatar")
            .add_header("cookie", here)
            .bytes(body)
            .content_type(&kind)
            .await;
        assert_eq!(refused.status_code(), 400);
        let page = refused.text();
        assert!(page.contains(uploads::TOO_LARGE), "{page}");
        assert_field_refused(&page, "avatar", "avatar-problem");
    })
    .await;
}

/// An empty file field, or none, is asked for a picture, the field marked.
#[tokio::test]
#[serial]
async fn no_picture_sent_is_asked_for_one() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        const BOUNDARY: &str = "picture-boundary";
        let kind = format!("multipart/form-data; boundary={BOUNDARY}");
        let empty = avatar_form(b"").1;
        let other_field = format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"other\"\r\n\r\nx\r\n--{BOUNDARY}--\r\n"
        );
        for (what, body) in [("empty", empty), ("no field", other_field.into())] {
            let refused = request
                .post("/account/avatar")
                .add_header("cookie", here.clone())
                .bytes(body)
                .content_type(&kind)
                .await;
            assert_eq!(refused.status_code(), 400, "{what}");
            let page = refused.text();
            assert!(page.contains("Choose a picture first."), "{what}: {page}");
            assert_field_refused(&page, "avatar", "avatar-problem");
        }
    })
    .await;
}

/// Past the browsers listed, the page says how many more, one or many.
#[tokio::test]
#[serial]
async fn the_browsers_left_out_are_counted() {
    request::<App, _, _>(|request, ctx| async move {
        let user = user(&ctx, EMAIL, true).await;
        let here = session_cookie(&request, EMAIL, MAC).await;
        let pool = sql::pool(&ctx);
        let listed = usize::try_from(sessions::BROWSERS_LISTED).expect("small");
        for _ in 1..=listed {
            Session::open(pool, &user, "Safari on an iPhone")
                .await
                .expect("written");
        }
        let page = request
            .get("/account")
            .add_header("cookie", here.clone())
            .await
            .text();
        assert!(page.contains("And 1 more browser, used earlier."), "{page}");
        Session::open(pool, &user, "Safari on an iPhone")
            .await
            .expect("written");
        let page = request
            .get("/account")
            .add_header("cookie", here)
            .await
            .text();
        assert!(
            page.contains("And 2 more browsers, used earlier."),
            "{page}"
        );
    })
    .await;
}

/// Only a name the pictures are given is served: nothing outside the
/// folder.
#[tokio::test]
#[serial]
async fn only_an_avatars_own_name_is_served() {
    request::<App, _, _>(|request, _ctx| async move {
        for path in [
            "/uploads/avatars/..%2F..%2FCargo.toml",
            "/uploads/avatars/abc.jpg",
        ] {
            assert_eq!(request.get(path).await.status_code(), 404, "{path}");
        }
    })
    .await;
}
