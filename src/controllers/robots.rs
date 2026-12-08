//! `/robots.txt`, decided by environment. Only production may be indexed;
//! dev-server, staging, development and test tell crawlers to stay away, so
//! a test copy never competes with the live site in search results.

use loco_rs::{environment::Environment, prelude::*};

use crate::{controllers::sitemap, views::layout::absolute};

pub const PATH: &str = "/robots.txt";

/// The file body for a given environment, production's naming its sitemap
/// on `host` (Google's sitemaps guide). Kept separate from the handler so
/// both branches can be unit-tested without booting the app.
#[must_use]
pub fn body_for(env: &Environment, host: &str) -> String {
    match env {
        Environment::Production => format!(
            "User-agent: *\nAllow: /\n\nSitemap: {}\n",
            absolute(host, sitemap::PATH)
        ),
        _ => "User-agent: *\nDisallow: /\n".to_string(),
    }
}

#[debug_handler]
async fn robots(State(ctx): State<AppContext>) -> Result<Response> {
    format::text(&body_for(&ctx.environment, &ctx.config.server.host))
}

pub fn routes() -> Routes {
    Routes::new().add(PATH, get(robots))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_is_open_and_names_its_sitemap() {
        assert_eq!(
            body_for(&Environment::Production, "https://example.com/"),
            "User-agent: *\nAllow: /\n\nSitemap: https://example.com/sitemap.xml\n"
        );
    }

    #[test]
    fn everything_else_is_closed() {
        for env in [
            Environment::Development,
            Environment::Test,
            Environment::Any("dev-server".into()),
            Environment::Any("staging".into()),
        ] {
            assert_eq!(
                body_for(&env, "https://example.com"),
                "User-agent: *\nDisallow: /\n",
                "{env:?}"
            );
        }
    }
}
