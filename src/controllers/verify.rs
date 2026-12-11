//! `/verify`: the page the welcome mail links to (`/verify?token=…`,
//! src/mailers/auth.rs), and its button's post, which verifies the address.
//! Opening the link verifies nothing: many inboxes open every link to scan
//! it, and a scanner's GET verified an account someone else had registered
//! with this address and a password of their own (docs/security.md, the
//! review of 2026-10-31, #1). Only the post does, which a person sends.
//!
//! Without a token, `/verify` is the form that sends the welcome mail
//! again, with a fresh link (`RESEND`): every post gets the same page, so
//! the answer never tells who has an account. Its post is on the auth
//! bucket: it mails any account.
//!
//! The token arrives in the address, so both answers go out as every page
//! a mail's token opens (`render_token_page`): `no-referrer` and
//! `no-store`.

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
    after,
    mailers::auth::AuthMailer,
    middleware::rate_limit::{self, auth_limited},
    models::users,
    render::{render_private_page, render_token_page},
    sql,
    views::{
        layout::{LANG, PageMeta},
        pages,
        verify::{ResendForm, ResendSent, VerifyDone, VerifyExpired, VerifyForm},
    },
};

/// The page's address, the form's target and the mail link's start.
pub const PATH: &str = "/verify";

/// The target of the form that sends the welcome mail again.
pub const RESEND: &str = "/verify/resend";

/// The mail link's query, and what the button posts: empty when missing.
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

/// What the form for a new mail posts; empty when the field is missing.
#[derive(Debug, Deserialize)]
pub struct Resend {
    #[serde(default)]
    pub email: String,
}

fn meta() -> PageMeta {
    PageMeta {
        lang: LANG,
        title: pages::VERIFY_EMAIL.into(),
        description: "Finish signing up by verifying your email address.".into(),
        // A page reached from a mail, never from a search.
        robots: Some("noindex"),
        canonical: None,
        structured: None,
        signed_in: false,
    }
}

/// `GET /verify?token=…`: the button. The token isn't checked here: an
/// expired one is said after the press. Without a token, the form for a
/// new mail.
#[debug_handler]
async fn page(
    State(ctx): State<AppContext>,
    Query(link): Query<Link>,
    req: Request,
) -> Result<Response> {
    if link.token.is_empty() {
        let meta = PageMeta {
            title: pages::RESEND_WELCOME.into(),
            ..meta()
        };
        return render_private_page(&ctx, req, meta, StatusCode::OK, || {
            view! { <ResendForm /> }
        })
        .await;
    }
    let token = link.token;
    render_token_page(&ctx, req, meta(), StatusCode::OK, move || {
        view! { <VerifyForm token=token.clone() /> }
    })
    .await
}

/// `POST /verify/resend`: an account with the address and not verified yet
/// gets the welcome mail again, with a fresh link that replaces the old
/// one, unless one went within `LINK_MAIL_MINUTES`; every post gets the
/// same page, at once: the lookup, the write and the mail after the answer
/// (`after::answer_first`), so its time tells nothing.
async fn resend(
    State(ctx): State<AppContext>,
    parts: Parts,
    Form(form): Form<Resend>,
) -> Result<Response> {
    let req = Request::from_parts(parts, Body::empty());
    let owned = ctx.clone();
    after::answer_first(&ctx, "verify: the mail not sent again", async move {
        let unverified = users::Model::find_by_email_if_any(&owned.db, &form.email)
            .await?
            .filter(|user| user.email_verified_at.is_none());
        // The site's mail bucket asked before the link is written: past
        // it, the link mailed before stays the one that works.
        let Some(user) = unverified.filter(|_| rate_limit::mail_allowed(&owned)) else {
            return Ok(());
        };
        let renewed =
            users::Model::renew_link(sql::pool(&owned), user.id, users::Link::Verification)
                .await
                .map_err(Error::wrap)?;
        let pid = user.pid.to_string();
        match renewed {
            Some(token) => {
                AuthMailer::send_welcome(&owned, &user, &token).await?;
                tracing::info!(pid, "verification mail sent again");
            }
            None => tracing::info!(pid, "verification mail sent lately, none again"),
        }
        Ok(())
    })
    .await?;
    render_private_page(&ctx, req, meta(), StatusCode::OK, || {
        view! { <ResendSent /> }
    })
    .await
}

/// `POST /verify`: the token verifies the address, or says it no longer
/// works. An address verified already is said to be verified.
async fn submit(
    State(ctx): State<AppContext>,
    parts: Parts,
    Form(form): Form<Link>,
) -> Result<Response> {
    let req = Request::from_parts(parts, Body::empty());
    // A database error is an error; any other refusal, the link run out.
    let user = match users::Model::find_by_verification_token(&ctx.db, &form.token).await {
        Ok(user) => user,
        Err(e @ ModelError::DbErr(_)) => return Err(e.into()),
        Err(_) => {
            return render_token_page(
                &ctx,
                req,
                meta(),
                StatusCode::BAD_REQUEST,
                || view! { <VerifyExpired /> },
            )
            .await;
        }
    };
    if user.email_verified_at.is_none() {
        let user = user.into_active_model().verified(&ctx.db).await?;
        tracing::info!(pid = user.pid.to_string(), "user verified through the page");
    }
    render_token_page(
        &ctx,
        req,
        meta(),
        StatusCode::OK,
        || view! { <VerifyDone /> },
    )
    .await
}

/// The page and its button's post; the form for a new mail, its post on
/// the auth bucket.
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new()
        .add(PATH, get(page).post(submit))
        .add(RESEND, auth_limited(ctx, post(resend)))
}
