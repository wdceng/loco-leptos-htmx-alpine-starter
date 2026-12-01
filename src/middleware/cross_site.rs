//! `cross_site`: a post another site's page sent refused, on every route at
//! once, by tower-http's `CsrfLayer`, the algorithm of Go 1.25's
//! `CrossOriginProtection` (the maintainer's call, 2026-12-01, in place of
//! an extractor each handler took, which read `Sec-Fetch-Site` alone, with
//! no `Origin` fallback; as an islands app on this stack does it). A safe
//! method passes; `Sec-Fetch-Site` `same-origin` or `none` passes; without
//! it the `Origin` must be our own host; with neither header it passes, no
//! browser having sent it. A refusal is a plain 403, which a browser gets
//! as the site's error page (`error_page`, outside this layer, src/app.rs),
//! logged by the route's pattern, never its address, which may hold a
//! token. Its request tests: tests/requests/cross_site.rs.
//!
//! On the routes (`route_layer`), where the matched route's pattern is
//! known: the fallback serves files and misses, never a post.

use axum::{
    Router,
    extract::{MatchedPath, Request},
    middleware::{Next, from_fn},
    response::Response,
};
use loco_rs::{Result, app::AppContext, controller::middleware::MiddlewareLayer};
use tower_http::csrf::{CsrfLayer, ProtectionError};

/// The layer, its place in the stack src/app.rs's: inside `error_page`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CrossSite;

impl MiddlewareLayer for CrossSite {
    fn name(&self) -> &'static str {
        "cross_site"
    }

    /// Nothing to configure: what `cargo loco middleware -c` prints.
    fn config(&self) -> serde_json::Result<serde_json::Value> {
        Ok(serde_json::json!({}))
    }

    fn apply(&self, app: Router<AppContext>) -> Result<Router<AppContext>> {
        Ok(app
            .route_layer(CsrfLayer::new())
            .route_layer(from_fn(logged)))
    }
}

/// A refusal logged once, by the route's pattern and why.
async fn logged(req: Request, next: Next) -> Response {
    let route = req
        .extensions()
        .get::<MatchedPath>()
        .map_or_else(String::new, |path| path.as_str().to_owned());
    let res = next.run(req).await;
    if let Some(refused) = res.extensions().get::<ProtectionError>() {
        tracing::info!(route, why = %refused, "cross-site post refused");
    }
    res
}
