//! Canaries over every route the app mounts, read from its own table
//! (`Hooks::routes`), so a route added later is checked the day it is,
//! with nobody having to remember a test for it: every account page asks
//! for a signed-in person (`Signed`, controllers/signed.rs), every guest
//! page sends one to the account (`Guest`, its list here), every page a
//! visitor opens is a public one (`PUBLIC_PAGES`) or named here, and every
//! POST refuses another site's page (`CrossSite`, middleware/cross_site.rs).
//!
//! The routes are served without the site-wide middleware but the
//! cross-site layer, each request from a visitor of its own
//! (`page_server`, prepare_data.rs): the site's bucket would answer 429
//! before the walk ends, and what is checked here is the handlers' own and
//! the layer every route has.

use app::{
    app::App,
    controllers::{account, login, public_pages::PUBLIC_PAGES, register, reset, verify},
};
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

/// The pages for a visitor alone (`Guest`, controllers/signed.rs), a line
/// each: a new guest page gets its line here.
const GUEST: [(Method, &str); 3] = [
    (Method::GET, login::PATH),
    (Method::GET, register::PATH),
    (Method::POST, register::PATH),
];

/// Signed in, every guest page sends to the account, never to itself or a
/// page that sends back; signed out, it answers.
#[tokio::test]
#[serial]
async fn every_guest_page_sends_a_signed_in_person_to_their_own() {
    request::<App, _, _>(|request, ctx| async move {
        assert!(
            !GUEST.iter().any(|(_, uri)| *uri == account::PATH),
            "the account is where a guest page sends: not one itself"
        );
        let email = user(&ctx, "guest-canary@example.com", true).await.email;
        let cookie = session_cookie(&request, &email, "Firefox on a Mac").await;
        let server = server(&ctx);
        for (method, uri) in GUEST {
            let signed = server
                .method(method.clone(), uri)
                .add_header("cookie", cookie.clone())
                .add_header("sec-fetch-site", "same-origin")
                .wants_page()
                .await;
            let to = signed
                .maybe_header("location")
                .map(|to| to.to_str().unwrap_or_default().to_string());
            assert!(
                signed.status_code() == StatusCode::SEE_OTHER
                    && to.as_deref() == Some(account::PATH),
                "{method} {uri} signed in: {} {to:?}, not the account",
                signed.status_code()
            );
            // Signed out: the page, or the post's own refusal of an empty
            // form, the handler's answer.
            let mut ask = server
                .method(method.clone(), uri)
                .add_header("sec-fetch-site", "same-origin")
                .wants_page();
            let answer = if method == Method::POST {
                ask = ask.form(&[("name", "")]);
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::OK
            };
            let guest = ask.await;
            assert_eq!(
                guest.status_code(),
                answer,
                "{method} {uri} signed out: not the handler's answer"
            );
        }
    })
    .await;
}

/// The pages a signed-out visitor is drawn that are not public ones, each
/// with its reason: every other is in `PUBLIC_PAGES`.
const NOT_PUBLIC: [(&str, &str); 3] = [
    (account::DELETED, "the line after an account's deletion"),
    (reset::PATH, "opened from a mailed link's token"),
    (verify::PATH, "opened from a mailed link's token"),
];

/// Every page has its policy: a GET route a signed-out visitor is drawn a
/// page at is a public page (`PUBLIC_PAGES`, the sitemap's and
/// `/llms.txt`'s) or named in `NOT_PUBLIC` with its reason; the rest ask
/// for a signed-in person (above) or answer no page. So a new page added
/// without its line fails here.
#[tokio::test]
#[serial]
async fn every_page_a_visitor_opens_is_public_or_named() {
    request::<App, _, _>(|_request, ctx| async move {
        let server = server(&ctx);
        let public: Vec<&str> = PUBLIC_PAGES.iter().map(|page| page.path).collect();
        let mut unlisted = Vec::new();
        let mut drawn = 0;
        for (uri, methods) in routes(&ctx) {
            if !methods.contains(&Method::GET) {
                continue;
            }
            let res = server.get(&uri).wants_page().await;
            let page = res
                .maybe_header("content-type")
                .is_some_and(|kind| kind.to_str().is_ok_and(|kind| kind.starts_with("text/html")));
            if res.status_code() != StatusCode::OK || !page {
                continue;
            }
            drawn += 1;
            if !public.contains(&uri.as_str()) && !NOT_PUBLIC.iter().any(|(path, _)| *path == uri) {
                unlisted.push(uri);
            }
        }
        assert!(
            unlisted.is_empty(),
            "pages a visitor opens, neither in PUBLIC_PAGES (src/controllers/public_pages.rs) nor in NOT_PUBLIC: {unlisted:?}"
        );
        // The public pages at least, not none.
        assert!(drawn >= PUBLIC_PAGES.len(), "only {drawn} pages drawn");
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
