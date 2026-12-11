//! `/reset`: the page the forgot-password mail links to
//! (`/reset?token=…`, src/mailers/auth.rs), and its form's post. A plain
//! HTML form, so it works without the islands bundle.
//!
//! The token arrives in the address, so both answers go out as every page
//! a mail's token opens (`render_token_page`): `no-referrer` and
//! `no-store`. The token works once, for `RESET_TOKEN_EXPIRATION_MIN`
//! minutes.

use axum::{
    Form,
    body::Body,
    extract::{Query, Request},
    http::{StatusCode, request::Parts},
};
// Named import on purpose: `leptos::prelude::*` also exports an `Error`
// type that would shadow Loco's.
use leptos::view;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    hashing::Password,
    mailers::auth::AuthMailer,
    models::{
        sessions::{NewPassword, Session, label_of},
        users::{self, password_problem},
    },
    render::render_token_page,
    sql,
    views::{
        layout::{LANG, PageMeta},
        pages,
        reset::{ResetDone, ResetExpired, ResetForm},
    },
};

/// The page's address, the form's target and the mail link's start.
pub const PATH: &str = "/reset";

/// The mail link's query.
#[derive(Deserialize)]
pub struct Link {
    #[serde(default)]
    pub token: String,
}

/// The token never prints.
impl std::fmt::Debug for Link {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Link").finish_non_exhaustive()
    }
}

/// What the form posts; empty when a field is missing.
#[derive(Deserialize)]
pub struct Submitted {
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub password: Password,
}

/// Neither the token nor the password prints.
impl std::fmt::Debug for Submitted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Submitted").finish_non_exhaustive()
    }
}

fn meta() -> PageMeta {
    PageMeta {
        lang: LANG,
        title: pages::NEW_PASSWORD.into(),
        description: "Choose a new password for your account.".into(),
        // A page reached from a mail, never from a search.
        robots: Some("noindex"),
        canonical: None,
        structured: None,
        signed_in: false,
    }
}

/// `GET /reset?token=…`: the form. The token isn't checked here: an
/// expired one is said after the post, together with everything else.
#[debug_handler]
async fn page(
    State(ctx): State<AppContext>,
    Query(link): Query<Link>,
    req: Request,
) -> Result<Response> {
    let token = link.token;
    render_token_page(&ctx, req, meta(), StatusCode::OK, move || {
        view! { <ResetForm token=token.clone() problem=None /> }
    })
    .await
}

/// `POST /reset`: the password rule first, then the token. A refused
/// password shows the form again with the reason and the same token, its
/// title starting "Error: ". The new password signs the user out
/// everywhere: whoever knew the old one keeps no session. The person is
/// mailed that the password changed.
async fn submit(
    State(ctx): State<AppContext>,
    parts: Parts,
    Form(form): Form<Submitted>,
) -> Result<Response> {
    let browser = label_of(&parts.headers);
    let req = Request::from_parts(parts, Body::empty());
    if let Some(problem) = password_problem(&form.password) {
        let token = form.token;
        return render_token_page(
            &ctx,
            req,
            meta().refused(),
            StatusCode::BAD_REQUEST,
            move || view! { <ResetForm token=token.clone() problem=Some(problem.clone()) /> },
        )
        .await;
    }
    // A database error is an error; any other refusal, the link run out.
    let user = match users::Model::find_by_reset_token(&ctx.db, &form.token).await {
        Ok(user) => user,
        Err(e @ ModelError::DbErr(_)) => return Err(e.into()),
        Err(_) => {
            return render_token_page(
                &ctx,
                req,
                meta(),
                StatusCode::BAD_REQUEST,
                || view! { <ResetExpired /> },
            )
            .await;
        }
    };
    // The token used up in the same write: of two posts of one link, the
    // second finds it gone.
    let how = NewPassword::Set { token: &form.token };
    if !Session::set_password(sql::pool(&ctx), user.id, &form.password, how).await? {
        return render_token_page(
            &ctx,
            req,
            meta(),
            StatusCode::BAD_REQUEST,
            || view! { <ResetExpired /> },
        )
        .await;
    }
    tracing::info!(
        pid = user.pid.to_string(),
        "password reset through the page"
    );
    // Told by mail, with the way to a new one (OWASP ASVS 4.0.3, 2.2.3).
    AuthMailer::password_changed(&ctx, &user, &browser).await?;
    render_token_page(
        &ctx,
        req,
        meta(),
        StatusCode::OK,
        || view! { <ResetDone /> },
    )
    .await
}

pub fn routes() -> Routes {
    Routes::new().add(PATH, get(page).post(submit))
}
