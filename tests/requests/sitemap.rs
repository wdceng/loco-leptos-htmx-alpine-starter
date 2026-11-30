//! `/sitemap.xml` over HTTP: XML, every address absolute on `server.host`,
//! and the public pages, which name themselves as their canonical
//! (tests/requests/home.rs).

use app::{app::App, controllers::public_pages::PUBLIC_PAGES};
use loco_rs::testing::prelude::*;
use regex::Regex;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn the_sitemap_lists_the_public_pages_on_the_host() {
    request::<App, _, _>(|request, _ctx| async move {
        let response = request.get("/sitemap.xml").await;
        assert_eq!(response.status_code(), 200);
        assert!(
            response
                .header("content-type")
                .to_str()
                .unwrap_or("")
                .starts_with("application/xml"),
            "served as XML"
        );
        let body = response.text();
        let loc = Regex::new(r"<loc>http://localhost:5150(/[^<]*)</loc>").expect("regex");
        let paths: Vec<String> = loc.captures_iter(&body).map(|c| c[1].to_string()).collect();
        assert_eq!(
            paths.len(),
            body.matches("<loc>").count(),
            "an address not on server.host:\n{body}"
        );
        assert_eq!(paths, PUBLIC_PAGES.map(|page| page.path), "{body}");
    })
    .await;
}
