use app::{
    app::App,
    controllers::{home::DESCRIPTION, public_pages::PUBLIC_PAGES},
    paths::assets::{favicon::ANDROID_CHROME_192X192_PNG, js::SAFE_AREA_JS},
    views::{
        home::TAGLINE,
        layout::{APP_AGENT, APP_NAME, BOLD_TEXT_AGENT, OG_LOCALE},
    },
};
use chrono::Datelike;
use loco_rs::testing::prelude::*;
use serial_test::serial;

#[tokio::test]
#[serial]
async fn home_renders_html() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;

        assert_eq!(res.status_code(), 200);
        let content_type = res.header("content-type");
        assert!(
            content_type.to_str().unwrap_or("").starts_with("text/html"),
            "unexpected content type: {content_type:?}"
        );

        let body = res.text();
        assert!(
            body.starts_with("<!DOCTYPE html>"),
            "not a document:\n{body}"
        );
        assert!(body.contains("<html lang=\"en\">"));
        assert!(
            body.contains(&format!("<title>{TAGLINE} | {APP_NAME}</title>")),
            "the tagline, then the app's name:\n{body}"
        );
        // Footer year is computed at render time, not hardcoded.
        let year = chrono::Utc::now().year();
        assert!(
            body.contains(&format!("© {year} {APP_NAME}")),
            "footer year missing or stale:\n{body}"
        );
        // One <h1> per page, and the skip link points at an element that
        // exists.
        assert_eq!(
            body.matches("<h1").count(),
            1,
            "a page has exactly one <h1>:\n{body}"
        );
        assert!(
            body.contains("href=\"#content\"") && body.contains("id=\"content\""),
            "skip link or its target missing:\n{body}"
        );
        // The shell must wire up the islands bundle and the stylesheet. No
        // hash file sits next to the test binary, so the names are plain.
        assert!(
            body.contains("/pkg/app.js"),
            "hydration scripts missing:\n{body}"
        );
        assert!(
            body.contains(r#"<link rel="stylesheet" href="/pkg/app.css">"#),
            "stylesheet link missing or hashed:\n{body}"
        );
        // The home page is meant to be found: no robots tag.
        assert!(
            !body.contains(r#"name="robots""#),
            "the home page must stay indexable:\n{body}"
        );
        // The manifest is fetched with cookies, or a Cloudflare challenge on
        // staging answers it with an HTML page.
        assert!(
            body.contains(r#"crossorigin="use-credentials""#),
            "manifest link without use-credentials:\n{body}"
        );
        // Leptos names the wasm file at compile time from LEPTOS_OUTPUT_NAME
        // (set in .cargo/config.toml). Without it the loader asks for
        // `app_bg.wasm`, which cargo-leptos never writes. The call's first
        // four arguments: Leptos 0.9 adds a fifth, `defer`.
        assert!(
            body.contains(r#"("", "pkg", "app", "app""#),
            "loader script does not name app.wasm:\n{body}"
        );
    })
    .await;
}

/// The lazy `IslandsCheck` (src/islands.rs) is rendered on the home page,
/// wrapped as an island, in its server state. The browser switches it to
/// "running" once its split chunk has loaded (docs/testing.md, "Islands in
/// the browser").
/// Every page carries its link preview (Open Graph, X's card) from the
/// shell: the title and description the page names, its address absolute
/// from `server.host`, without the query, so a mail link's token never
/// lands in a preview. No picture in the template (`OG_IMAGE`), so the
/// small card; no canonical link unless a page names one (the reset page).
#[tokio::test]
#[serial]
async fn every_page_carries_its_link_preview() {
    request::<App, _, _>(|request, _ctx| async move {
        let home = request.get("/").await.text();
        for wanted in [
            r#"<meta property="og:type" content="website">"#.to_owned(),
            format!(r#"<meta property="og:site_name" content="{APP_NAME}">"#),
            format!(r#"<meta property="og:locale" content="{OG_LOCALE}">"#),
            format!(r#"<meta property="og:title" content="{TAGLINE} | {APP_NAME}">"#),
            format!(r#"<meta property="og:description" content="{DESCRIPTION}">"#),
            r#"<meta property="og:url" content="http://localhost:5150/" data-page-head="">"#
                .to_owned(),
            r#"<meta name="twitter:card" content="summary">"#.to_owned(),
        ] {
            assert!(head(&home).contains(&wanted), "{wanted}:\n{home}");
        }
        assert!(!home.contains("og:image"), "{home}");

        let reset = request.get("/reset?token=s3cret").await.text();
        assert!(!reset.contains(r#"rel="canonical""#), "{reset}");
        assert!(
            head(&reset).contains(
                r#"<meta property="og:url" content="http://localhost:5150/reset" data-page-head="">"#
            ),
            "{reset}"
        );
        assert!(
            reset.contains(&format!(
                r#"<meta property="og:title" content="{} | {APP_NAME}">"#,
                app::views::pages::NEW_PASSWORD
            )),
            "{reset}"
        );
        assert!(
            !reset.contains("token=s3cret"),
            "the address with its token:\n{reset}"
        );
    })
    .await;
}

/// `body`'s `<head>`, up to its end: the tags the page loaded whole shows,
/// apart from the copies its partials carry for a move.
fn head(body: &str) -> &str {
    body.split_once("</head>").map_or(body, |(head, _)| head)
}

/// A GET's page carries its head's address twice more at the body's end,
/// for a move htmx swaps in (`moved_head`, views/layout.rs): one partial
/// taking the first page's address out of the `<head>`, one putting this
/// page's in, its tags alone, no marker a move would add to the head, the
/// token of a mail's link never in it. A post's answer stays at its
/// address and carries none.
#[tokio::test]
#[serial]
async fn a_pages_head_address_goes_with_a_move() {
    request::<App, _, _>(|request, _ctx| async move {
        let taken_out =
            r#"<template hx="" type="partial" hx-target="head [data-page-head]" hx-swap="delete"></template>"#;
        let put_in = r#"<template hx="" type="partial" hx-target="head" hx-swap="beforeend">"#;
        for htmx in [false, true] {
            let mut asked = request.get("/login");
            if htmx {
                asked = asked.add_header("hx-request", "true");
            }
            let body = asked.await.text();
            let (_, tail) = body.split_once("</head>").expect("a head");
            assert!(tail.contains(taken_out), "htmx {htmx}: {tail}");
            let put = tail
                .split_once(put_in)
                .map(|(_, rest)| rest)
                .unwrap_or_else(|| panic!("htmx {htmx}: no partial putting it in: {tail}"));
            let wanted = concat!(
                r#"<link rel="canonical" href="http://localhost:5150/login" data-page-head="">"#,
                r#"<meta property="og:url" content="http://localhost:5150/login" data-page-head="">"#,
                "</template>",
            );
            assert!(put.starts_with(wanted), "htmx {htmx}: {wanted}: {put}");
        }
        // A page with no canonical: its `og:url` alone, nothing beside it.
        let reset = request.get("/reset?token=s3cret").await.text();
        let (_, tail) = reset.split_once("</head>").expect("a head");
        let put = tail
            .split_once(put_in)
            .map(|(_, rest)| rest)
            .unwrap_or_else(|| panic!("no partial putting it in: {tail}"));
        let wanted = concat!(
            r#"<meta property="og:url" content="http://localhost:5150/reset" data-page-head="">"#,
            "</template>",
        );
        assert!(put.starts_with(wanted), "{wanted}: {put}");
        assert!(
            !reset.contains("token=s3cret"),
            "an address with its token: {reset}"
        );
        let refused = request
            .post("/login")
            .form(&super::prepare_data::sign_in(
                "nobody@example.com",
                "wrong-password",
            ))
            .await
            .text();
        assert!(!refused.contains(r#"type="partial""#), "a post's answer: {refused}");
    })
    .await;
}

/// Each public page (`PUBLIC_PAGES`, the sitemap's) names its own address
/// as its canonical, absolute and without the query, so `?utm_source=…`
/// makes no second page in search; the preview's `og:url` is the same
/// address; and none is `noindex`, which a listed page must never be.
#[tokio::test]
#[serial]
async fn each_indexable_page_names_its_own_canonical() {
    request::<App, _, _>(|request, _ctx| async move {
        for path in PUBLIC_PAGES.map(|page| page.path) {
            let body = request.get(&format!("{path}?utm_source=x")).await.text();
            let address = format!("http://localhost:5150{path}");
            for wanted in [
                format!(r#"<link rel="canonical" href="{address}" data-page-head="">"#),
                format!(r#"<meta property="og:url" content="{address}" data-page-head="">"#),
            ] {
                assert!(head(&body).contains(&wanted), "{path}: {wanted}:\n{body}");
            }
            assert!(!body.contains("utm_source"), "{path}:\n{body}");
            assert!(!body.contains("noindex"), "{path}:\n{body}");
        }
    })
    .await;
}

/// A crawler starting at the home page reaches every public page by plain
/// links (Google's link guide: every page linked from another): the
/// header's sign-in from `/`, the rest from the sign-in page.
#[tokio::test]
#[serial]
async fn every_public_page_is_reached_by_links_from_home() {
    request::<App, _, _>(|request, _ctx| async move {
        let wanted: Vec<&str> = PUBLIC_PAGES.iter().map(|page| page.path).collect();
        let href = regex::Regex::new(r##"<a [^>]*href="(/[^"#?]*)""##).expect("regex");
        let mut reached = vec!["/".to_owned()];
        let mut next = 0;
        while next < reached.len() {
            let body = request.get(&reached[next]).await.text();
            next += 1;
            for found in href.captures_iter(&body) {
                let path = found[1].to_owned();
                if wanted.contains(&path.as_str()) && !reached.contains(&path) {
                    reached.push(path);
                }
            }
        }
        for path in wanted {
            assert!(
                reached.iter().any(|seen| seen == path),
                "{path} not reached by links from /: {reached:?}"
            );
        }
    })
    .await;
}

/// The home page alone names the site for search results: a `WebSite`
/// block, its name and its address absolute (Google's site names guide).
#[tokio::test]
#[serial]
async fn the_home_page_names_the_site_in_structured_data() {
    request::<App, _, _>(|request, _ctx| async move {
        let block = |body: &str| {
            let start = body.find(r#"<script type="application/ld+json">"#)?;
            let text = &body[start..];
            let text = &text[text.find('>')? + 1..];
            Some(text[..text.find("</script>")?].to_owned())
        };
        let home = request.get("/").await.text();
        let text = block(&home).unwrap_or_else(|| panic!("no JSON-LD:\n{home}"));
        let data: serde_json::Value = serde_json::from_str(&text).expect("JSON");
        assert_eq!(data["@context"], "https://schema.org", "{data}");
        assert_eq!(data["@type"], "WebSite", "{data}");
        assert_eq!(data["name"], APP_NAME, "{data}");
        assert_eq!(data["url"], "http://localhost:5150/", "{data}");
        for page in &PUBLIC_PAGES[1..] {
            let body = request.get(page.path).await.text();
            assert_eq!(block(&body), None, "{}:\n{body}", page.path);
        }
    })
    .await;
}

/// Search results want an icon larger than 48px (Google's favicon guide):
/// the head links the 192px one.
#[tokio::test]
#[serial]
async fn the_head_links_an_icon_larger_than_48px() {
    request::<App, _, _>(|request, _ctx| async move {
        let body = request.get("/").await.text();
        let wanted = format!(
            r#"<link rel="icon" type="image/png" sizes="192x192" href="{ANDROID_CHROME_192X192_PNG}">"#
        );
        assert!(body.contains(&wanted), "{wanted}:\n{body}");
    })
    .await;
}

#[tokio::test]
#[serial]
async fn home_renders_the_lazy_islands_check() {
    request::<App, _, _>(|request, _ctx| async move {
        let body = request.get("/").await.text();
        let island = body
            .find("<leptos-island")
            .map(|start| &body[start..])
            .unwrap_or_else(|| panic!("no island on the home page:\n{body}"));
        assert!(
            island.contains("IslandsCheck"),
            "the island is not IslandsCheck:\n{island}"
        );
        assert!(
            island.contains("Islands: not running."),
            "the island's server state is missing:\n{island}"
        );
    })
    .await;
}

/// The shell moves between pages in place (src/views/layout.rs): htmx's
/// settings and the scripts in the order they must run, the page's region
/// boosted with every page status, the live region, the `Navigation`
/// island outside the region, and the build's name in the head and the
/// header alike.
#[tokio::test]
#[serial]
async fn the_shell_moves_between_pages_in_place() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/").await;
        let build = res.header("x-build").to_str().expect("ascii").to_string();
        assert_eq!(build.len(), 16, "x-build: {build}");
        let body = res.text();
        assert!(
            body.contains(&format!(r#"<meta name="build" content="{build}">"#)),
            "the head's build differs from the header's:\n{body}"
        );
        assert!(body.contains(r#"<meta name="htmx-config""#), "{body}");

        // htmx first, its extensions and the glue after it, Alpine last.
        let order = [
            "/vendor/htmx-4.0.2.min.js",
            "/vendor/hx-alpine-compat-4.0.2.min.js",
            "/vendor/hx-preload-4.0.2.min.js",
            "/js/htmx-islands.js",
            "/vendor/alpinejs-csp-3.17.5.min.js",
        ];
        let at: Vec<usize> = order
            .iter()
            .map(|script| {
                body.find(&format!(r#"<script src="{script}?v="#))
                    .unwrap_or_else(|| panic!("{script} not loaded:\n{body}"))
            })
            .collect();
        assert!(at.is_sorted(), "scripts out of order: {order:?} at {at:?}");
        // Each the way its author documents it, all in the head, the
        // settings first: htmx and what follows it plain, so htmx sets up
        // the page only after preload is in (htmx #4170); Alpine `defer`.
        let head_end = body.find("</head>").expect("a head");
        let config = body
            .find(r#"<meta name="htmx-config""#)
            .expect("htmx's settings");
        assert!(config < at[0], "htmx's settings after htmx");
        assert!(
            at[order.len() - 1] < head_end,
            "the scripts outside the head:\n{body}"
        );
        for (script, start) in order.iter().zip(&at) {
            let tag = &body[*start
                ..body[*start..]
                    .find('>')
                    .map_or(body.len(), |end| start + end)];
            let alpine = script.contains("alpinejs");
            assert_eq!(tag.contains("defer"), alpine, "{script}: {tag}");
        }

        let region = body
            .find(r#"<div id="page""#)
            .map(|start| {
                &body[start
                    ..body[start..]
                        .find('>')
                        .map_or(body.len(), |end| start + end)]
            })
            .unwrap_or_else(|| panic!("no page region:\n{body}"));
        assert!(region.contains("hx-boost:inherited"), "{region}");
        assert!(region.contains("hx-history-elt"), "{region}");
        // An Alpine root, so the first page's region is let go as it leaves.
        assert!(region.contains(r#"x-data="""#), "{region}");
        for status in [400, 403, 404, 405, 408, 413, 415, 500] {
            assert!(
                region.contains(&format!("hx-status:{status}:inherited")),
                "{status} is not shown in the region: {region}"
            );
        }
        assert!(
            body.contains(r#"<main id="content" tabindex="-1""#),
            "{body}"
        );
        assert!(
            body.contains(r#"<p id="page-announce" role="status""#),
            "{body}"
        );
        let navigation = body
            .find(r#"data-component="Navigation"#)
            .unwrap_or_else(|| panic!("no Navigation island:\n{body}"));
        let region_end = body.rfind("</footer></div>").expect("the region closes");
        // First in the body, before the region and the skip link: Leptos
        // wakes islands in the page's order, waiting on each lazy one.
        let region_start = body.find(r#"<div id="page""#).expect("the region");
        let skip = body.find(r##"href="#content""##).expect("the skip link");
        assert!(
            navigation < skip && skip < region_start,
            "Navigation first in the body, then the skip link, then the region"
        );
        // A failed move's line, hidden with its words, and the loading bar,
        // both outside the region, which a move replaces.
        let announce = body.find(r#"<p id="page-announce""#).expect("checked");
        let line = body
            .find(r#"<p id="page-not-loaded" hidden"#)
            .unwrap_or_else(|| panic!("no hidden line for a failed move:\n{body}"));
        let line_end = body[line..]
            .find("</p>")
            .map_or(body.len(), |end| line + end);
        assert!(
            body[line..line_end]
                .contains("The page didn't load. Check your connection and try again."),
            "the failed move's words: {}",
            &body[line..line_end]
        );
        let bar = body
            .find(r#"<div id="page-loading"></div>"#)
            .unwrap_or_else(|| panic!("no loading bar:\n{body}"));
        assert!(
            region_end < announce && announce < line && line < bar,
            "the line and the bar outside the region, after it"
        );
        // Back's request, sent from <body>, shows the bar: its indicator.
        let body_tag = body
            .find("<body")
            .and_then(|start| body[start..].find('>').map(|end| &body[start..start + end]))
            .unwrap_or_else(|| panic!("no <body>:\n{body}"));
        assert!(
            body_tag.contains(r##"hx-indicator="#page-loading""##),
            "the body names the bar its indicator: {body_tag}"
        );
    })
    .await;
}

/// Leptos's islands loader, inline in every page, waits for the browser to
/// be idle with a timeout, so a browser that never calls it idle still
/// starts the islands (Chrome 114 to 123, fixed in 124, stopped after about
/// 9 to 14 whole loads in one tab): Leptos 0.9's loader has it (#4978),
/// which a fork built in until then. Should this fail after a Leptos
/// update, the loader changed its way: read the new one.
#[tokio::test]
#[serial]
async fn the_islands_loader_waits_for_idle_two_seconds_at_most() {
    request::<App, _, _>(|request, _ctx| async move {
        for path in ["/", "/reset?token=x"] {
            let page = request.get(path).await.text();
            assert!(
                page.contains("window.requestIdleCallback(c, { timeout: 2000 });"),
                "{path}: {page}"
            );
        }
    })
    .await;
}

/// Leptos's islands loader goes on past an island that fails, a lazy one
/// whose chunk did not load, so the islands after it still wake: the
/// vendored `leptos`' (Cargo.toml, [patch.crates-io]), its lazy islands'
/// loader the vendored `leptos_macro`'s, both in the lock with no registry
/// source (the macro's half shows only in a browser, e2e/tests/blocked.rs).
/// Should this fail after a Leptos update, read the new loader: the patch
/// may be gone with the fix upstream (leptos-rs/leptos#5024).
#[tokio::test]
#[serial]
async fn the_islands_loader_goes_on_past_an_island_that_fails() {
    request::<App, _, _>(|request, _ctx| async move {
        let page = request.get("/").await.text();
        assert!(
            page.contains("console.error(`Could not hydrate the island ${id}:`, e);"),
            "{page}"
        );
    })
    .await;
    let lock = std::fs::read_to_string("Cargo.lock").unwrap_or_default();
    for name in ["leptos", "leptos_macro"] {
        let entry = lock
            .split("[[package]]")
            .find(|entry| entry.contains(&format!("\nname = \"{name}\"\n")))
            .unwrap_or_default();
        assert!(
            !entry.is_empty() && !entry.contains("source = "),
            "{name} not from vendor/: {entry}"
        );
    }
}

/// The page reaches the glass (`viewport-fit=cover`), and the safe-area
/// helper marks the camera's side before the stylesheet draws anything:
/// before its link, and without `defer` or `async`, which would run it
/// after the first paint and move the page's sides on load.
#[tokio::test]
#[serial]
async fn the_page_reaches_the_glass_and_marks_its_safe_side_first() {
    request::<App, _, _>(|request, _ctx| async move {
        let page = request.get("/").await.text();
        assert!(
            page.contains(
                r#"<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">"#
            ),
            "{page}"
        );
        let helper = format!(r#"<script src="{SAFE_AREA_JS}"></script>"#);
        let at = page.find(&helper).expect("the safe-area helper, plain");
        let stylesheet = page
            .find(r#"<link rel="stylesheet""#)
            .expect("the stylesheet");
        assert!(at < stylesheet, "the helper after the stylesheet:\n{page}");
    })
    .await;
}

/// The phone apps' word in the user agent marks the page's `<html>`
/// (`data-app`, "android" on Android, empty on iOS) and drops the pinch
/// from its viewport; a browser's page keeps both as they are. Every page
/// says it differs by the user agent (`Vary`).
#[tokio::test]
#[serial]
async fn the_apps_word_marks_the_page_and_its_viewport() {
    request::<App, _, _>(|request, _ctx| async move {
        const ANDROID: &str =
            "Mozilla/5.0 (Linux; Android 17; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/150.0 Mobile Safari/537.36";
        const IPHONE: &str =
            "Mozilla/5.0 (iPhone; CPU iPhone OS 26_2 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Mobile/15E148";
        for (agent, mark) in [
            (format!("{ANDROID}{APP_AGENT}{BOLD_TEXT_AGENT}"), Some("android")),
            (format!("{IPHONE}{APP_AGENT}"), Some("")),
            (ANDROID.to_owned(), None),
            (format!("{IPHONE} not{}", APP_AGENT.trim()), None),
        ] {
            let res = request.get("/").add_header("user-agent", agent.clone()).await;
            let vary = res
                .headers()
                .get_all("vary")
                .iter()
                .filter_map(|value| value.to_str().ok())
                .collect::<Vec<_>>()
                .join(", ");
            assert!(vary.contains("User-Agent"), "{agent}: Vary {vary}");
            let page = res.text();
            let html = page
                .split("<html")
                .nth(1)
                .and_then(|rest| rest.split('>').next())
                .unwrap_or_default();
            let marked = mark.map(|app| format!(r#"data-app="{app}""#));
            assert_eq!(
                html.contains("data-app"),
                marked.is_some(),
                "{agent}: <html{html}>"
            );
            if let Some(marked) = marked {
                assert!(html.contains(&marked), "{agent}: <html{html}>");
            }
            assert_eq!(
                page.contains("user-scalable=no"),
                mark.is_some(),
                "{agent}: the viewport"
            );
        }
    })
    .await;
}

/// The phone app's word for Bold text at the end of its user agent marks
/// the page's `<html>` (`data-bold-text`), its text then a step bolder; a
/// browser's page, or the word anywhere else, carries no mark.
#[tokio::test]
#[serial]
async fn the_apps_bold_text_marks_the_page() {
    request::<App, _, _>(|request, _ctx| async move {
        const ANDROID: &str =
            "Mozilla/5.0 (Linux; Android 17; Pixel 9) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/150.0 Mobile Safari/537.36";
        for (agent, marked) in [
            (format!("{ANDROID}{BOLD_TEXT_AGENT}"), true),
            (ANDROID.to_owned(), false),
            (format!("{ANDROID}{BOLD_TEXT_AGENT} more"), false),
        ] {
            let page = request
                .get("/")
                .add_header("user-agent", agent.clone())
                .await
                .text();
            let html = page
                .split("<html")
                .nth(1)
                .and_then(|rest| rest.split('>').next())
                .unwrap_or_default();
            assert_eq!(
                html.contains(r#"data-bold-text="""#),
                marked,
                "{agent}: <html{html}>"
            );
        }
    })
    .await;
}
