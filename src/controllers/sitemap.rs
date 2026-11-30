//! `/sitemap.xml`: the public pages (`PUBLIC_PAGES`), each address absolute
//! on `server.host` (Google's sitemaps guide). No `<lastmod>`, which Google
//! reads only where it is accurate, and the template's pages have no day
//! they changed. Production's `/robots.txt` names it.

use axum::{http::header::CONTENT_TYPE, response::IntoResponse};
use loco_rs::prelude::*;

use crate::{controllers::public_pages::PUBLIC_PAGES, views::layout::absolute};

pub const PATH: &str = "/sitemap.xml";

/// Text as XML writes it: `&` and the brackets as entities.
fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// The sitemap for a site whose public origin is `host`.
#[must_use]
pub fn body_for(host: &str) -> String {
    let urls: String = PUBLIC_PAGES
        .iter()
        .map(|page| {
            format!(
                "<url><loc>{}</loc></url>",
                escaped(&absolute(host, page.path))
            )
        })
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">{urls}</urlset>\n"
    )
}

#[debug_handler]
async fn sitemap(State(ctx): State<AppContext>) -> Result<Response> {
    let body = body_for(&ctx.config.server.host);
    Ok(([(CONTENT_TYPE, "application/xml; charset=utf-8")], body).into_response())
}

pub fn routes() -> Routes {
    Routes::new().add(PATH, get(sitemap))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_public_page_is_listed_absolute() {
        let body = body_for("https://example.com/");
        assert!(body.starts_with("<?xml"), "{body}");
        for page in &PUBLIC_PAGES {
            let loc = format!("<loc>https://example.com{}</loc>", page.path);
            assert!(body.contains(&loc), "{loc}:\n{body}");
        }
        assert!(!body.contains("example.com//"), "{body}");
    }

    #[test]
    fn an_address_is_escaped() {
        assert_eq!(escaped("/?a=1&b=<2>"), "/?a=1&amp;b=&lt;2&gt;");
    }
}
