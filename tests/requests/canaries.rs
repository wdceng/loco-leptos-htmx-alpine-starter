//! Canaries over every route the app mounts, read from its own table
//! (`Hooks::routes`), so a route added later is checked the day it is,
//! with nobody having to remember a test for it: every account page asks
//! for a signed-in person (`Signed`, controllers/signed.rs), and every POST
//! refuses another site's page (`CrossSite`, middleware/cross_site.rs).
//!
//! The routes are served without the site-wide middleware but the
//! cross-site layer, each request from a visitor of its own
//! (`page_server`, prepare_data.rs): the site's bucket would answer 429
//! before the walk ends, and what is checked here is the handlers' own and
//! the layer every route has.

use app::{app::App, controllers::account};
use axum::http::{Method, StatusCode};
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data::{
    WantsPage, assert_unique_ids, every_page, page_server as server, routes, session_cookie, user,
};

/// The account pages anyone may open: the line after an account's
/// deletion, whose session is gone with it.
const OPEN: [&str; 1] = [account::DELETED];

#[tokio::test]
#[serial]
async fn every_account_page_asks_a_signed_in_person() {
    request::<App, _, _>(|_request, ctx| async move {
        let server = server(&ctx);
        let mut checked = 0;
        for (uri, methods) in routes(&ctx) {
            let signed = uri == account::PATH || uri.starts_with(&format!("{}/", account::PATH));
            if !signed || OPEN.contains(&uri.as_str()) {
                continue;
            }
            for method in methods {
                let res = server.method(method.clone(), &uri).wants_page().await;
                let to = res
                    .maybe_header("location")
                    .map(|to| to.to_str().unwrap_or_default().to_string());
                assert!(
                    res.status_code() == StatusCode::SEE_OTHER && to.as_deref() == Some("/login"),
                    "{method} {uri} signed out: {} {to:?}, not the sign-in",
                    res.status_code()
                );
                checked += 1;
            }
        }
        // The table read as expected: the page and its five posts
        // (2026-11-12), not none.
        assert!(checked >= 6, "only {checked} pages checked");
    })
    .await;
}

/// No page has an id twice, signed out and signed in (`every_page`): a
/// second one makes a label, an `aria-labelledby` or a dialog's button
/// find the first.
#[tokio::test]
#[serial]
async fn no_page_has_an_id_twice() {
    request::<App, _, _>(|_request, ctx| async move {
        let pages = every_page(&ctx).await;
        for (_, body) in &pages {
            assert_unique_ids(body);
        }
        // Every page, not none.
        assert!(pages.len() >= 10, "only {} pages checked", pages.len());
    })
    .await;
}

#[tokio::test]
#[serial]
async fn every_post_refuses_another_sites_page() {
    request::<App, _, _>(|request, ctx| async move {
        // Signed in, so the layer, not `Signed`, is what refuses a post.
        let email = user(&ctx, "canary@example.com", true).await.email;
        let cookie = session_cookie(&request, &email, "Firefox on a Mac").await;
        let server = server(&ctx);
        let mut checked = 0;
        for (uri, methods) in routes(&ctx) {
            if !methods.contains(&Method::POST) {
                continue;
            }
            // Both body kinds, a form's and a photo's multipart: each must
            // get the layer's 403 before any body extractor runs.
            let mut statuses = Vec::new();
            for kind in [
                "application/x-www-form-urlencoded",
                "multipart/form-data; boundary=canary",
            ] {
                let body = if kind.starts_with("multipart") {
                    "--canary--\r\n"
                } else {
                    ""
                };
                let res = server
                    .post(&uri)
                    .wants_page()
                    .add_header("cookie", cookie.clone())
                    .add_header("sec-fetch-site", "cross-site")
                    // After the body, whose own type it replaces.
                    .text(body)
                    .content_type(kind)
                    .await;
                let start: String = res.text().chars().take(40).collect();
                statuses.push((res.status_code(), start));
            }
            // The layer's own answer for both kinds, a 403 with no body: it
            // runs before the body is read, so no body extractor's 4xx and
            // no handler's 403 page passes for it.
            assert!(
                statuses
                    .iter()
                    .all(|(status, body)| *status == StatusCode::FORBIDDEN && body.is_empty()),
                "POST {uri} from another site's page: {statuses:?}, not refused by `CrossSite`"
            );
            checked += 1;
        }
        // Every form's target (14 on 2026-11-12), not none.
        assert!(checked >= 14, "only {checked} posts checked");
    })
    .await;
}
