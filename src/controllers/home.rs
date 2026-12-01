//! Home page. Loco owns the URL; Leptos renders the document.

use axum::extract::Request;
// Named import on purpose: `leptos::prelude::*` also exports an `Error`
// type that would shadow Loco's.
use leptos::view;
use loco_rs::prelude::*;

use crate::{
    render::render_page,
    views::{
        home::{HomePage, TAGLINE},
        layout::{APP_NAME, JsonLd, LANG, PageMeta, absolute, json_ld},
    },
};

pub const PATH: &str = "/";

/// The site in one sentence: the home page's meta description, the link
/// preview's, the manifest's, and the summary line of `/llms.txt`
/// (controllers/llms.rs). A `TODO` left in it refuses production's boot
/// (src/deploy_checks.rs).
pub const DESCRIPTION: &str = "TODO: what the site is, in one sentence.";

/// The site's name for search results: `WebSite` on the home page, its
/// `name` and `url` (Google's site names guide).
fn website(host: &str) -> JsonLd {
    json_ld(&serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": APP_NAME,
        "url": absolute(host, PATH),
    }))
}

#[debug_handler]
async fn index(State(ctx): State<AppContext>, req: Request) -> Result<Response> {
    let meta = PageMeta {
        lang: LANG,
        // The tagline, then the app's name (`full_title`): what search
        // results show for the home page (Google's title links guide).
        title: TAGLINE.into(),
        description: DESCRIPTION.into(),
        robots: None,
        canonical: Some(PATH.into()),
        structured: Some(website(&ctx.config.server.host)),
        signed_in: false,
    };
    render_page(&ctx, req, meta, || view! { <HomePage/> }).await
}

pub fn routes() -> Routes {
    Routes::new().add(PATH, get(index))
}
