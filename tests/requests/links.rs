//! Every address the app writes leads somewhere: the links and asset paths
//! in the pages (a `public/` file only with its current `?v=`), the icons in
//! the web manifest, and the links in the mails. Files the stylesheet names
//! are checked in `src/paths.rs`.
//!
//! The test environment serves no files (`config/test.yaml` has no `static`
//! block), so asset paths are checked against `public/` on disk and only
//! routes are requested. `/pkg/…` is cargo-leptos's output, not in
//! `public/`; `home.rs` pins those names.

use std::{fs, path::Path};

use app::{
    app::App,
    middleware::rate_limit,
    paths,
    views::layout::{APP_NAME, BRAND_HEX, SHORT_NAME, SURFACE_HEX},
};
use loco_rs::{app::Hooks, testing::prelude::*};
use regex::Regex;
use serial_test::serial;

use super::{
    mails::unfolded,
    prepare_data::{WantsPage, every_page, page_server},
};

/// A file in `public/`, which cargo-leptos copies to the site root. A
/// `?v=<hash>` (src/paths.rs) is part of the URL, not of the file name.
fn in_public(path: &str) -> bool {
    let file = path.split('?').next().unwrap_or_default();
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("public")
        .join(file.trim_start_matches('/'))
        .is_file()
}

/// Every `href` and `src` value in a page.
fn links(page: &str) -> Vec<String> {
    let re = Regex::new(r#"(?:href|src)="([^"]*)""#).expect("regex");
    re.captures_iter(page).map(|c| c[1].to_string()).collect()
}

/// The files whose addresses no test mounts, each with its reason:
/// `parts.rs`'s pages are mounted in the e2e environment alone
/// (`not_found.rs` checks they are absent here).
const NOT_MOUNTED: [&str; 1] = ["parts.rs"];

/// Where an address constant may be written: `paths.rs`, `uploads.rs` and
/// the controllers.
fn address_files() -> Vec<std::path::PathBuf> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("paths.rs"), src.join("uploads.rs")];
    let controllers = fs::read_dir(src.join("controllers")).expect("src/controllers");
    files.extend(
        controllers
            .map(|entry| entry.expect("an entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs")),
    );
    files.sort();
    files
}

/// Every address constant (`pub const NAME: &str = "/…";`) is a mounted
/// route, exactly, or a prefix ending in `/` with a route under it: a
/// route dropped from `src/app.rs` or a controller's `routes` while its
/// forms still post there fails here. The redirects go to these constants
/// (`tests/one_job.rs`), so they land on a route too.
#[tokio::test]
#[serial]
async fn every_address_constant_is_a_mounted_route() {
    request::<App, _, _>(|_request, ctx| async move {
        let mounted: Vec<String> = App::routes(&ctx)
            .collect()
            .into_iter()
            .map(|route| route.uri)
            .collect();
        // A constant rustfmt split after its `=` is read too.
        let constant =
            Regex::new(r#"(?m)^pub(?:\([a-z]+\))? const ([A-Z0-9_]+): &str =\s*"(/[^"]*)";"#)
                .expect("regex");
        let mut found = 0;
        let mut unrouted = Vec::new();
        for path in address_files() {
            let file = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_owned();
            if NOT_MOUNTED.contains(&file.as_str()) {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{file}: {e}"));
            for captures in constant.captures_iter(&text) {
                found += 1;
                let address = &captures[2];
                let routed = if address.ends_with('/') {
                    mounted.iter().any(|uri| uri.starts_with(address))
                } else {
                    mounted.iter().any(|uri| uri == address)
                };
                if !routed {
                    unrouted.push(format!("{file}: {} = {address}", &captures[1]));
                }
            }
        }
        assert!(
            found >= 20,
            "only {found} address constants found: the scan no longer reads them"
        );
        assert!(
            unrouted.is_empty(),
            "address constants with no mounted route:\n{}",
            unrouted.join("\n")
        );
    })
    .await;
}

#[tokio::test]
#[serial]
async fn every_link_in_the_pages_leads_somewhere() {
    request::<App, _, _>(|request, ctx| async move {
        // Every page (`every_page`), and the three no route draws: the
        // miss, the error page and the 429.
        let mut pages = every_page(&ctx).await;
        pages.extend([
            (
                "not found".to_owned(),
                request.get("/nope").wants_page().await.text(),
            ),
            (
                "error page".to_owned(),
                request.post("/").wants_page().await.text(),
            ),
            ("429".to_owned(), rate_limit::page_for("/pkg/app.css")),
        ]);
        // Asked of the routes alone, each link once, so no bucket answers
        // for them (`page_server`).
        let server = page_server(&ctx);
        let mut asked = std::collections::HashSet::new();

        let mut broken = Vec::new();
        for (name, page) in &pages {
            let found = links(page);
            assert!(!found.is_empty(), "no links found in the {name} page:\n{page}");
            for link in found {
                if let Some(id) = link.strip_prefix('#') {
                    if !page.contains(&format!("id=\"{id}\"")) {
                        broken.push(format!("{name}: {link} has no element with that id"));
                    }
                } else if link.starts_with("/pkg/") || !link.starts_with('/') {
                    // cargo-leptos output (home.rs), or another origin.
                } else if in_public(&link) {
                    // A file in public/ is linked only through its generated
                    // constant (src/paths.rs): the current `?v=`, never a
                    // plain or stale string.
                    let plain = link.split('?').next().unwrap_or_default();
                    let expected = paths::versioned(plain).unwrap_or_default();
                    if link != expected {
                        broken.push(format!(
                            "{name}: {link} is a public/ file linked without its version; use paths::assets ({expected})"
                        ));
                    }
                } else if asked.insert(link.clone()) {
                    // A redirect leads somewhere too: a page that wants a
                    // sign-in sends a link asked signed out to it.
                    let status = server
                        .get(&link)
                        .wants_page()
                        .await
                        .status_code();
                    if !(status.is_success() || status.is_redirection()) {
                        broken.push(format!(
                            "{name}: {link} is neither a file in public/ nor a route (status {status})"
                        ));
                    }
                }
            }
        }
        assert!(broken.is_empty(), "broken links:\n{}", broken.join("\n"));
    })
    .await;
}

/// The web manifest, a route: valid JSON with the app's name and colours,
/// and icons that are versioned files in `public/`.
#[tokio::test]
#[serial]
async fn the_manifest_names_the_app_and_versioned_icons() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get(paths::MANIFEST).await;
        assert_eq!(res.status_code(), 200);
        assert_eq!(res.header("content-type"), "application/manifest+json");
        assert_eq!(res.header("cache-control"), "no-cache");
        let manifest: serde_json::Value = serde_json::from_str(&res.text()).expect("JSON");
        assert_eq!(manifest["id"], "/");
        assert_eq!(manifest["name"], APP_NAME);
        assert_eq!(manifest["short_name"], SHORT_NAME);
        // The label under the icon on an iPhone's home screen, the short
        // name as Android's `short_name`: a full name is cut there.
        let home = request.get("/").await.text();
        assert!(
            home.contains(&format!(
                r#"<meta name="apple-mobile-web-app-title" content="{SHORT_NAME}">"#
            )),
            "{home}"
        );
        assert_eq!(manifest["theme_color"], BRAND_HEX);
        assert_eq!(manifest["background_color"], SURFACE_HEX);
        assert_eq!(manifest["display"], "standalone");
        let icons = manifest["icons"].as_array().expect("icons");
        assert!(!icons.is_empty());
        for icon in icons {
            let src = icon["src"].as_str().expect("icon src");
            let plain = src.split('?').next().unwrap_or_default();
            assert!(in_public(src), "{src} is not a file in public/");
            assert_eq!(
                Some(src),
                paths::versioned(plain),
                "{src} isn't the current version"
            );
        }
    })
    .await;
}

/// The links in the auth mails the pages send, the welcome mail and the
/// reset mail, requested the way a person clicking them would.
#[tokio::test]
#[serial]
async fn every_link_in_the_mails_leads_somewhere() {
    request::<App, _, _>(|request, ctx| async move {
        let email = "links@example.com";
        request
            .post("/register")
            .form(&serde_json::json!({ "name": "Links", "email": email, "password": "12341234" }))
            .await;
        request
            .post("/forgot")
            .form(&serde_json::json!({ "email": email }))
            .await;

        let deliveries = ctx.mailer.unwrap().deliveries();
        assert_eq!(deliveries.count, 2, "the welcome and reset mails");

        // Quoted-printable may wrap a long line and writes "=" itself as
        // "=3D", so both come out before the links are read.
        let link = Regex::new(r"http://localhost:5150(/[A-Za-z0-9_./#?&=%-]+)").expect("regex");
        let mut paths: Vec<String> = deliveries
            .messages
            .iter()
            .map(|mail| unfolded(mail))
            .flat_map(|mail| {
                link.captures_iter(&mail)
                    .map(|c| c[1].to_string())
                    .collect::<Vec<_>>()
            })
            .collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), 2, "one link per mail: {paths:?}");

        for path in paths {
            // The part after `#` never reaches the server.
            let route = path.split('#').next().unwrap_or_default();
            let status = request.get(route).wants_page().await.status_code();
            assert_eq!(status, 200, "mail link {path} answers {status}");
        }
    })
    .await;
}
