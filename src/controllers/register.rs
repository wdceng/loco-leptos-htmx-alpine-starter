//! `/register`: the sign-up page and its form's post, which creates the
//! account and mails the link that verifies its address (`/verify`). A
//! plain HTML form, so it works without the islands bundle.
//!
//! The rules come first, so a refusal says the same whether the address is
//! taken or not; past them every sign-up gets the same page, "check your
//! mail", a taken address included: the answer never tells who has an
//! account. The post is on the auth bucket (`settings.rate_limit.auth`):
//! it mails any address.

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
    controllers::signed::Guest,
    hashing::Password,
    mailers::auth::AuthMailer,
    middleware::rate_limit::{self, auth_limited},
    models::users::{self, RegisterParams, sign_up_problem},
    render::render_private_page,
    views::{
        layout::{LANG, PageMeta},
        pages,
        register::{RegisterForm, RegisterSent},
    },
};

/// The page's address and the form's target.
pub const PATH: &str = "/register";

/// What the form posts; empty when a field is missing.
#[derive(Debug, Deserialize)]
pub struct Submitted {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub password: Password,
}

fn meta() -> PageMeta {
    PageMeta {
        lang: LANG,
        title: pages::SIGN_UP.into(),
        description: "Make an account.".into(),
        robots: None,
        canonical: Some(PATH.into()),
        structured: None,
        signed_in: false,
    }
}

/// `GET /register`: the form; signed in already, on to the account
/// (`Guest`).
#[debug_handler]
async fn page(State(ctx): State<AppContext>, _: Guest, req: Request) -> Result<Response> {
    render_private_page(&ctx, req, meta(), StatusCode::OK, || {
        view! { <RegisterForm name=String::new() email=String::new() problem=None /> }
    })
    .await
}

/// `POST /register`: a refused field shows the form again with the name
/// and email typed and the one reason, its title starting "Error: ".
/// Otherwise the account is made and its welcome mail sent, and the page
/// says to check the mail, as it does for a taken address. Signed in
/// already, on to the account (`Guest`), no second account made.
async fn submit(
    State(ctx): State<AppContext>,
    _: Guest,
    parts: Parts,
    Form(form): Form<Submitted>,
) -> Result<Response> {
    let req = Request::from_parts(parts, Body::empty());
    if let Some(problem) = sign_up_problem(&form.name, &form.email, &form.password) {
        let (name, email) = (form.name, form.email);
        return render_private_page(
            &ctx,
            req,
            meta().refused(),
            StatusCode::BAD_REQUEST,
            move || {
                view! {
                    <RegisterForm
                        name=name.clone()
                        email=email.clone()
                        problem=Some(problem.clone())
                    />
                }
            },
        )
        .await;
    }
    let params = RegisterParams {
        name: form.name,
        email: form.email,
        password: form.password,
    };
    match users::Model::create_with_password(&ctx.db, &params).await {
        // The site's mail bucket asked before the link is written: past
        // it, no link the person never got, so a new mail asked later goes.
        Ok(user) if !rate_limit::mail_allowed(&ctx) => {
            tracing::info!(pid = user.pid.to_string(), "signed up, its welcome held");
        }
        Ok(user) => {
            let (user, token) = user
                .into_active_model()
                .set_email_verification_sent(&ctx.db)
                .await?;
            AuthMailer::send_welcome(&ctx, &user, &token).await?;
            tracing::info!(pid = user.pid.to_string(), "signed up through the page");
        }
        // A taken address gets the same page: it is exactly what the
        // answer keeps to itself, and the address stays out of the log.
        Err(ModelError::EntityAlreadyExists) => {
            tracing::info!("sign-up for a taken address");
        }
        // Anything else failed: a 500, which keeps the form to try again,
        // never "check your mail" for a mail that won't come.
        Err(e) => return Err(e.into()),
    }
    render_private_page(&ctx, req, meta(), StatusCode::OK, || {
        view! { <RegisterSent /> }
    })
    .await
}

/// The page, and its post on the auth bucket.
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new().add(PATH, get(page).merge(auth_limited(ctx, post(submit))))
}
