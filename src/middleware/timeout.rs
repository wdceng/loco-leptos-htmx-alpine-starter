//! `timeout_request`: Loco's request time limit, with an upload given its
//! own.
//!
//! Loco's own is tower-http's `TimeoutLayer` round the whole router: one
//! limit, the config's 15 s, for every request, its body's upload counted
//! in. A picture sent from a phone on mobile data takes longer (4 MB at
//! Slow 4G's 84 KB/s, about 48 s) and was cut with a 408 at 15 s. A route
//! can't take more from inside a layer round it, so [`TimeLimit`] is that
//! middleware with one change: an upload (`POST /account/avatar`,
//! [`is_upload`]) gets `settings.uploads.upload_seconds`, 110 s, every other
//! request the config's. Under the upload form's own wait in the browser,
//! 115 s (`UPLOAD_CONFIG`, views/layout.rs), so ours answers first. The
//! same answer at the limit, a 408 with no body, which `error_page`
//! dresses (middleware/error_page.rs). `Hooks::middlewares` (app.rs) puts
//! it in Loco's place, under Loco's name and config,
//! `server.middlewares.timeout_request`. As an islands app on this stack
//! does it.

use std::time::Duration;

use axum::{
    Router,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::{Next, from_fn_with_state},
    response::{IntoResponse, Response},
};
use loco_rs::{
    Result,
    app::AppContext,
    controller::middleware::{MiddlewareLayer, timeout::TimeOut},
};

use crate::{app::stored, controllers::account::AVATAR, settings::Settings};

/// The `timeout_request` entry for `Hooks::middlewares`.
pub struct TimeLimit {
    ctx: AppContext,
    config: TimeOut,
}

impl TimeLimit {
    /// Loco's config for its time limit, off as Loco has it when the
    /// block is missing.
    #[must_use]
    pub fn from_context(ctx: &AppContext) -> Self {
        Self {
            ctx: ctx.clone(),
            config: ctx
                .config
                .server
                .middlewares
                .timeout_request
                .clone()
                .unwrap_or_else(|| TimeOut {
                    enable: false,
                    ..TimeOut::default()
                }),
        }
    }
}

/// The two limits: an upload's and every other request's.
#[derive(Clone, Copy)]
struct Limits {
    every: Duration,
    upload: Duration,
}

/// Whether the request sends a file: the one that may take long.
fn is_upload(method: &Method, path: &str) -> bool {
    method == Method::POST && path == AVATAR
}

impl MiddlewareLayer for TimeLimit {
    fn name(&self) -> &'static str {
        "timeout_request"
    }

    fn is_enabled(&self) -> bool {
        self.config.enable
    }

    fn config(&self) -> serde_json::Result<serde_json::Value> {
        let upload = stored::<Settings>(&self.ctx)
            .map(|settings| settings.uploads.upload_seconds)
            .ok();
        Ok(serde_json::json!({
            "timeout": self.config.timeout,
            "upload_seconds": upload,
        }))
    }

    fn apply(&self, app: Router<AppContext>) -> Result<Router<AppContext>> {
        let limits = Limits {
            every: Duration::from_millis(self.config.timeout),
            upload: Duration::from_secs(stored::<Settings>(&self.ctx)?.uploads.upload_seconds),
        };
        Ok(app.layer(from_fn_with_state(limits, limit)))
    }
}

/// The request answered within its limit, or a 408 with no body, as
/// tower-http's.
async fn limit(State(limits): State<Limits>, req: Request, next: Next) -> Response {
    let within = if is_upload(req.method(), req.uri().path()) {
        limits.upload
    } else {
        limits.every
    };
    match tokio::time::timeout(within, next.run(req)).await {
        Ok(res) => res,
        Err(_) => StatusCode::REQUEST_TIMEOUT.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use axum::routing::get;

    use super::*;

    /// A handler past the plain limit and within the upload's.
    async fn slow() -> &'static str {
        tokio::time::sleep(Duration::from_millis(300)).await;
        "done"
    }

    /// The limits scaled down to real milliseconds: a request past its own
    /// is cut with an empty 408, the upload's post has the upload's, the
    /// same address read has the plain one.
    #[tokio::test]
    async fn a_request_past_its_limit_is_answered_408_and_an_upload_has_its_own() {
        let limits = Limits {
            every: Duration::from_millis(50),
            upload: Duration::from_secs(1),
        };
        let app = Router::new()
            .route("/slow", get(slow))
            .route(AVATAR, get(slow).post(slow))
            .layer(from_fn_with_state(limits, limit));
        let server = axum_test::TestServer::new(app).expect("a test server");
        for cut in [server.get("/slow").await, server.get(AVATAR).await] {
            assert_eq!(cut.status_code(), StatusCode::REQUEST_TIMEOUT, "{cut:?}");
            assert!(cut.text().is_empty(), "{}", cut.text());
        }
        let upload = server.post(AVATAR).await;
        assert_eq!(upload.status_code(), StatusCode::OK, "{upload:?}");
        assert_eq!(upload.text(), "done");
    }
}
