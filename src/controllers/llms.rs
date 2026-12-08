//! `/llms.txt`: the site described for language models (llmstxt.org): a
//! title, one sentence, and links to the pages that matter, in Markdown.
//! A route rather than a file under `public/`, like `robots.txt`, so it's
//! never cached for a year and the links follow the environment's host.
//! Its pages are the public ones (`PUBLIC_PAGES`,
//! controllers/public_pages.rs).

use axum::{http::header::CONTENT_TYPE, response::IntoResponse};
use loco_rs::prelude::*;

use crate::{
    controllers::{home::DESCRIPTION, public_pages::PUBLIC_PAGES},
    views::layout::{APP_NAME, absolute},
};

pub const PATH: &str = "/llms.txt";

/// The Markdown for a site whose public origin is `host`, each page by its
/// own name (`views/pages.rs`).
#[must_use]
pub fn body_for(host: &str) -> String {
    let pages: String = PUBLIC_PAGES
        .iter()
        .map(|page| {
            format!(
                "- [{}]({}): {}\n",
                page.name,
                absolute(host, page.path),
                page.about
            )
        })
        .collect();
    format!(
        "# {APP_NAME}\n\n\
         > {DESCRIPTION}\n\n\
         ## Pages\n\n\
         {pages}"
    )
}

#[debug_handler]
async fn llms(State(ctx): State<AppContext>) -> Result<Response> {
    let body = body_for(&ctx.config.server.host);
    Ok(([(CONTENT_TYPE, "text/markdown; charset=utf-8")], body).into_response())
}

pub fn routes() -> Routes {
    Routes::new().add(PATH, get(llms))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_start_with_the_host_without_a_double_slash() {
        let body = body_for("https://example.com/");
        assert!(body.starts_with(&format!("# {APP_NAME}\n")), "{body}");
        assert!(body.contains(&format!("> {DESCRIPTION}")), "{body}");
        assert!(body.contains("(https://example.com/)"), "{body}");
        assert!(!body.contains("example.com//"), "{body}");
    }
}
