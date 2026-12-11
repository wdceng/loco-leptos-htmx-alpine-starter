//! `/forgot`: the page that asks for a password-reset mail, and its form's
//! post, which sends the link to the reset page (`/reset`). A plain HTML
//! form, so it works without the islands bundle.
//!
//! Every post gets the same page, "check your mail", an address with no
//! account included: the answer never tells who has one. The post is on
//! the auth bucket (`settings.rate_limit.auth`): it mails any account.

use axum::{
    Form,
    body::Body,
    extract::Request,
    http::{StatusCode, request::Parts},
};
// Named import on purpose: `leptos::prelude::*` also exports an `Error`
// type that would shadow Loco's.
use leptos::view;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    after,
    mailers::auth::AuthMailer,
    middleware::rate_limit::{self, auth_limited},
    models::users::{self, Link},
    render::render_private_page,
    sql,
    views::{
        forgot::{ForgotForm, ForgotSent},
        layout::{LANG, PageMeta},
        pages,
    },
};

/// The page's address and the form's target.
pub const PATH: &str = "/forgot";

/// What the form posts; empty when the field is missing.
#[derive(Debug, Deserialize)]
pub struct Submitted {
    #[serde(default)]
    pub email: String,
}

fn meta() -> PageMeta {
    PageMeta {
        lang: LANG,
        title: pages::FORGOT_PASSWORD.into(),
        description: "Get a link to choose a new password.".into(),
        robots: None,
        canonical: Some(PATH.into()),
        structured: None,
        signed_in: false,
    }
}

/// `GET /forgot`: the form.
#[debug_handler]
async fn page(State(ctx): State<AppContext>, req: Request) -> Result<Response> {
    render_private_page(&ctx, req, meta(), StatusCode::OK, || {
        view! { <ForgotForm /> }
    })
    .await
}

/// `POST /forgot`: an account with the address gets the reset link, unless
/// one went within `LINK_MAIL_MINUTES`: that one stays the link that
/// works, so nobody who knows the address can replace it before it is used.
/// Every post gets the same page, at once: the lookup, the write and the
/// mail after the answer (`after::answer_first`), so its time tells nothing.
async fn submit(
    State(ctx): State<AppContext>,
    parts: Parts,
    Form(form): Form<Submitted>,
) -> Result<Response> {
    let req = Request::from_parts(parts, Body::empty());
    let owned = ctx.clone();
    after::answer_first(&ctx, "forgot: the reset link not sent", async move {
        let Some(user) = users::Model::find_by_email_if_any(&owned.db, &form.email).await? else {
            return Ok(());
        };
        // An address nobody verified, under the site's mail bucket, asked
        // before the link is written: past it, the live link stays.
        if user.email_verified_at.is_none() && !rate_limit::mail_allowed(&owned) {
            return Ok(());
        }
        let renewed = users::Model::renew_link(sql::pool(&owned), user.id, Link::Reset)
            .await
            .map_err(Error::wrap)?;
        let pid = user.pid.to_string();
        match renewed {
            Some(token) => {
                AuthMailer::forgot_password(&owned, &user, &token).await?;
                tracing::info!(pid, "reset link sent");
            }
            None => tracing::info!(pid, "reset link sent lately, none again"),
        }
        Ok(())
    })
    .await?;
    render_private_page(&ctx, req, meta(), StatusCode::OK, || {
        view! { <ForgotSent /> }
    })
    .await
}

/// The page, and its post on the auth bucket.
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new().add(PATH, get(page).merge(auth_limited(ctx, post(submit))))
}
