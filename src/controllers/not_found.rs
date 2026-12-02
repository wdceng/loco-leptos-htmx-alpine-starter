//! The router's fallback: files from the site folder, and a real 404 for
//! everything else.
//!
//! Loco's `static` middleware serves the site folder as the router's
//! fallback and answers a miss with a static `404.html`, status 200,
//! which a search engine reads as a page and production would cache for a
//! year. [`Site`] takes its place in the middleware stack with the same
//! file serving and cache header plus a miss that renders `NotFoundPage`
//! with status 404 and `Cache-Control: no-store`. It is a Loco middleware,
//! first in the stack, so every middleware after it wraps the fallback too:
//! files and misses get the security headers, a request id, a line in the
//! request log, the request timeout and panic catching, like routes. The
//! `static` block in the config stays the source of the folder, the cache
//! header and the boot-time check that the folder exists. No static 404
//! file: the miss is always rendered.
//!
//! A miss renders the page only for a request that asks for HTML. A
//! scanner probing `/wp-login.php` and friends gets one line of text, so a
//! probe costs a string, not a page render. Misses are also limited per
//! visitor IP with the site-wide numbers, in a bucket of their own
//! (`rate_limit::site_bucket`): the site-wide limiter is a `route_layer`
//! and never sees a miss, so without this one machine could ask for
//! made-up addresses as fast as it liked, every one answered. The files
//! have a generous bucket of their own where `settings.file_rate_limit`
//! switches it on (`rate_limit::files_bucket`): everywhere deployed. One
//! page load fetches several files, so no person reaches it, only a script
//! pulling the same files over and over.
//!
//! The folder is always served at the root, which is what every config
//! has (`static.folder.uri: "/"`, pinned by `tests/config.rs`).

use std::io;

use axum::{
    Router,
    body::Body,
    extract::Request,
    http::{HeaderValue, StatusCode, header::CACHE_CONTROL},
    response::IntoResponse,
};
// Named import on purpose: `leptos::prelude::*` also exports an `Error`
// type that would shadow Loco's.
use leptos::view;
use loco_rs::{controller::middleware::MiddlewareLayer, prelude::*};
use tower::ServiceExt;
use tower_http::{services::ServeDir, set_header::SetResponseHeaderLayer};

use crate::{
    middleware::rate_limit,
    render::{accepts_html, render_page},
    views::{
        layout::{LANG, PageMeta},
        not_found::NotFoundPage,
        pages,
    },
};

/// A miss: the page for a browser, one line for anything else, never cached.
async fn miss(State(ctx): State<AppContext>, req: Request) -> Result<Response> {
    if !accepts_html(req.headers()) {
        return Ok((
            StatusCode::NOT_FOUND,
            [(CACHE_CONTROL, HeaderValue::from_static("no-store"))],
            "Not Found",
        )
            .into_response());
    }
    let meta = PageMeta {
        lang: LANG,
        title: pages::NOT_FOUND.into(),
        description: "The page you asked for does not exist.".into(),
        // The 404 status keeps it out of the index already; the tag says
        // so in the page too.
        robots: Some("noindex"),
        canonical: None,
        structured: None,
        signed_in: false,
    };
    let mut res = render_page(&ctx, req, meta, || view! { <NotFoundPage/> }).await?;
    *res.status_mut() = StatusCode::NOT_FOUND;
    res.headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    Ok(res)
}

/// The miss handler behind its own bucket with the site-wide numbers
/// (`settings.rate_limit`), and unlimited when that block is switched off,
/// like the routes. `Router::layer`, unlike `route_layer`, wraps the
/// fallback too.
fn limited_miss(ctx: &AppContext) -> Result<Router> {
    let miss = Router::<AppContext>::new().fallback(miss);
    let miss = match rate_limit::site_bucket(ctx)? {
        Some(bucket) => miss.layer(bucket),
        None => miss,
    };
    Ok(miss.with_state(ctx.clone()))
}

/// `dir`'s files, a name with no file `miss`'s. `ServeDir` hands its
/// fallback a name with no file, but answers 500 for one the system
/// refuses as too long (ENAMETOOLONG, `io::ErrorKind::InvalidFilename`):
/// tower-http 0.7.1 knows NotFound, PermissionDenied and NotADirectory
/// alone. A scanner's long probe meets it, so it is the same miss, through
/// `try_call`, tower-http's way to choose; any other error is still a 500,
/// logged. As an islands app on this stack answers it (2026-12-01).
fn files(dir: ServeDir, miss: Router) -> Router {
    let dir = dir.fallback(miss.clone());
    Router::new().fallback(move |req: Request| {
        let mut dir = dir.clone();
        let miss = miss.clone();
        async move {
            let (parts, body) = req.into_parts();
            let again = Request::from_parts(parts.clone(), Body::empty());
            match dir.try_call(Request::from_parts(parts, body)).await {
                Ok(res) => res.map(Body::new),
                Err(err) if err.kind() == io::ErrorKind::InvalidFilename => {
                    match miss.oneshot(again).await {
                        Ok(res) => res,
                        Err(never) => match never {},
                    }
                }
                Err(err) => {
                    tracing::error!(error = %err, "a file could not be read");
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
            }
        }
    })
}

/// The fallback itself: the files, and the miss handler behind its bucket.
/// Without a `static` block in the config (the test environment) only the
/// miss handler.
///
/// # Errors
/// The site folder is missing where `must_exist` asks for it (the deploy
/// docs quote the message), `static.cache_control` is not a valid header
/// value, the settings are missing from the shared store, or the limiter
/// cannot be built.
fn site(ctx: &AppContext) -> Result<Router> {
    let miss = limited_miss(ctx)?;
    let Some(assets) = ctx
        .config
        .server
        .middlewares
        .static_assets
        .as_ref()
        .filter(|assets| assets.enable)
    else {
        return Ok(Router::new().fallback_service(miss));
    };
    // Only the folder: Loco's own check also wants its `fallback` file, a
    // static 404 page, but a miss here is answered by `miss` above, so no
    // such file is needed (or served).
    if assets.must_exist && !assets.folder.path.is_dir() {
        return Err(Error::Message(format!(
            "the site folder `{}` is missing (static.folder.path): deploy site/ next to the binary, or run `cargo leptos build --split` locally",
            assets.folder.path.display(),
        )));
    }
    let dir = ServeDir::new(&assets.folder.path);
    let dir = if assets.precompressed {
        dir.precompressed_gzip()
    } else {
        dir
    };
    let mut site = Router::new().fallback_service(files(dir, miss));
    if let Some(cache_control) = &assets.cache_control {
        // Loco falls back to a year on a value that is not a header; this
        // refuses the boot instead.
        let value = HeaderValue::from_str(cache_control).map_err(|e| {
            Error::Message(format!(
                "static.cache_control is not a valid header value: {e}"
            ))
        })?;
        // `if_not_present`: a file carries no Cache-Control of its own and
        // gets the configured one; the miss handler sets `no-store` itself.
        site = site.layer(SetResponseHeaderLayer::if_not_present(CACHE_CONTROL, value));
    }
    // The files behind a generous bucket of their own
    // (`settings.file_rate_limit`, off where the files are rechecked on
    // every view), outside the cache header, so its 429 keeps `no-store`.
    // A miss passes through here on its way to the handler above and
    // spends a token here as well as one of its own.
    if let Some(limit) = rate_limit::files_bucket(ctx)? {
        site = site.layer(limit);
    }
    Ok(site)
}

/// The router's fallback as a Loco middleware, see the module doc.
/// `Hooks::middlewares` (app.rs) deletes Loco's own `static` entry and puts
/// this one first: the stack is applied in order and every middleware
/// wraps what the router holds by then, its fallback included.
pub struct Site {
    ctx: AppContext,
}

impl Site {
    #[must_use]
    pub fn from_context(ctx: &AppContext) -> Self {
        Self { ctx: ctx.clone() }
    }
}

impl MiddlewareLayer for Site {
    fn name(&self) -> &'static str {
        "site"
    }

    /// What `cargo loco middleware -c` prints: the `static` block the
    /// files are served from.
    fn config(&self) -> serde_json::Result<serde_json::Value> {
        serde_json::to_value(&self.ctx.config.server.middlewares.static_assets)
    }

    fn apply(&self, app: Router<AppContext>) -> Result<Router<AppContext>> {
        Ok(app.fallback_service(site(&self.ctx)?))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use axum::{body::to_bytes, http::Request as HttpRequest};

    use super::*;

    /// `files` over a folder of its own, its miss a plain 404 "miss".
    async fn answer(folder: &std::path::Path, path: &str) -> (StatusCode, String) {
        let miss = Router::new().fallback(|| async { (StatusCode::NOT_FOUND, "miss") });
        let res = files(ServeDir::new(folder), miss)
            .oneshot(
                HttpRequest::get(path)
                    .body(Body::empty())
                    .expect("a request"),
            )
            .await
            .unwrap_or_else(|never| match never {});
        let status = res.status();
        let body = to_bytes(res.into_body(), 1024).await.expect("the body");
        (status, String::from_utf8_lossy(&body).into_owned())
    }

    /// A name longer than the system takes (ENAMETOOLONG, a scanner's
    /// probe; `ServeDir` alone answers it 500) is the miss, as a name with
    /// no file is; a file that is there is served.
    #[tokio::test]
    async fn a_name_too_long_for_the_system_is_the_miss() {
        let folder = std::env::temp_dir().join(format!("starter-files-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("the folder");
        fs::write(folder.join("hello.txt"), "hello").expect("hello.txt");
        assert_eq!(
            answer(&folder, "/hello.txt").await,
            (StatusCode::OK, "hello".to_string())
        );
        assert_eq!(
            answer(&folder, "/nothing.txt").await,
            (StatusCode::NOT_FOUND, "miss".to_string())
        );
        assert_eq!(
            answer(&folder, &format!("/{}", "A".repeat(300))).await,
            (StatusCode::NOT_FOUND, "miss".to_string())
        );
        let _ = fs::remove_dir_all(&folder);
    }

    /// The canary: `ServeDir` alone, its fallback a 404, still answers a
    /// name too long with a 500 (tower-http 0.7.1). Once it answers the
    /// fallback, `files` can go.
    #[tokio::test]
    async fn serve_dir_alone_still_answers_a_name_too_long_with_a_500() {
        let folder = std::env::temp_dir().join(format!("starter-canary-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("the folder");
        let miss = Router::new().fallback(|| async { StatusCode::NOT_FOUND });
        let res = ServeDir::new(&folder)
            .fallback(miss)
            .oneshot(
                HttpRequest::get(format!("/{}", "A".repeat(300)))
                    .body(Body::empty())
                    .expect("a request"),
            )
            .await
            .unwrap_or_else(|never| match never {});
        assert_eq!(res.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let _ = fs::remove_dir_all(&folder);
    }
}
