//! The cross-site posts refused through the whole stack (`CrossSite`,
//! middleware/cross_site.rs, tower-http's `CsrfLayer`): by
//! `Sec-Fetch-Site` where the browser sends it, by the `Origin` where an
//! old one does not, neither header passing, a safe method always; a
//! refusal a page of the site's own, nothing done. Every route's refusal:
//! canaries.rs.

use app::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data::{WantsPage, user};

/// The forgotten password's form for a known account: mailed when let
/// through.
fn forgot() -> serde_json::Value {
    serde_json::json!({ "email": "known@example.com" })
}

#[tokio::test]
#[serial]
async fn an_old_browsers_post_is_refused_by_its_origin() {
    request::<App, _, _>(|request, ctx| async move {
        user(&ctx, "known@example.com", true).await;
        let mailed = || ctx.mailer.as_ref().expect("stub mailer").deliveries().count;
        // No `Sec-Fetch-Site` and another site's `Origin`: refused, as a
        // page of the site's own, nothing mailed.
        let res = request
            .post("/forgot")
            .wants_page()
            .add_header("host", "starter.example")
            .add_header("origin", "https://another.example")
            .form(&forgot())
            .await;
        assert_eq!(res.status_code(), 403, "a foreign origin");
        assert!(res.text().starts_with("<!DOCTYPE html>"), "{}", res.text());
        assert_eq!(mailed(), 0, "nothing mailed");
        // Our own `Origin`, the request's host: let through and mailed.
        let res = request
            .post("/forgot")
            .add_header("host", "starter.example")
            .add_header("origin", "http://starter.example")
            .form(&forgot())
            .await;
        assert_ne!(res.status_code(), 403, "our own origin");
        assert_eq!(mailed(), 1, "mailed");
    })
    .await;
}

/// `settings.rate_limit.burst` in `config/test.yaml`, the site-wide bucket.
const BURST: u32 = 20;

/// A refused cross-site post spends a token of the site-wide bucket: the
/// refusal is inside the limiter (src/app.rs), so a page another site
/// sends posting in a loop is slowed like any other.
#[tokio::test]
#[serial]
async fn a_refused_cross_site_post_spends_a_token() {
    request::<App, _, _>(|request, _ctx| async move {
        for attempt in 0..BURST {
            let res = request
                .post("/forgot")
                .add_header("sec-fetch-site", "cross-site")
                .form(&forgot())
                .await;
            assert_eq!(res.status_code(), 403, "post {attempt}");
        }
        let res = request
            .post("/forgot")
            .add_header("sec-fetch-site", "cross-site")
            .form(&forgot())
            .await;
        assert_eq!(res.status_code(), 429, "the refusals spent no token");
        let res = request.get("/robots.txt").await;
        assert_eq!(res.status_code(), 429, "the site-wide bucket not spent");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn the_browsers_word_wins_and_no_header_passes() {
    request::<App, _, _>(|request, _ctx| async move {
        // `Sec-Fetch-Site` decides where it is sent, whatever the `Origin`.
        let res = request
            .post("/forgot")
            .add_header("host", "starter.example")
            .add_header("sec-fetch-site", "cross-site")
            .add_header("origin", "http://starter.example")
            .form(&forgot())
            .await;
        assert_eq!(res.status_code(), 403, "another site's page");
        let res = request
            .post("/forgot")
            .add_header("sec-fetch-site", "same-site")
            .form(&forgot())
            .await;
        assert_eq!(res.status_code(), 403, "a sibling site's page");
        let res = request
            .post("/forgot")
            .add_header("sec-fetch-site", "same-origin")
            .form(&forgot())
            .await;
        assert_ne!(res.status_code(), 403, "our own page");
        // Neither header: no browser sent it, so no forgery to stop; the
        // buckets are the bots' filter.
        let res = request.post("/forgot").form(&forgot()).await;
        assert_ne!(res.status_code(), 403, "no header at all");
        // A safe method, whoever sent it.
        let res = request
            .get("/forgot")
            .add_header("sec-fetch-site", "cross-site")
            .await;
        assert_eq!(res.status_code(), 200, "a link from another site");
    })
    .await;
}
