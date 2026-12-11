//! `/login`: the sign-in page and its form's post, which opens a session
//! (src/models/sessions.rs) and hands its cookie over; `/logout`, whose
//! post closes it. Plain HTML forms, so they work without the islands
//! bundle. Signed in already, the page sends to the account (`Guest`).
//!
//! Every refusal is the same answer after the same work: an email with no
//! account checks the password against a dummy hash (src/hashing.rs), so
//! neither the answer nor its time tells whether the address is registered.
//! An account whose email isn't verified yet is refused too. The post is on
//! the auth bucket (`settings.rate_limit.auth`), the page's visits never.

use axum::{
    Form,
    body::Body,
    extract::Request,
    http::{HeaderMap, StatusCode, header::LOCATION, request::Parts},
};
use chrono::Utc;
// Named import on purpose: `leptos::prelude::*` also exports an `Error`
// type that would shadow Loco's.
use leptos::view;
use loco_rs::prelude::*;
use serde::Deserialize;

use crate::{
    controllers::{
        home,
        signed::{Guest, signed_in},
    },
    cookies,
    hashing::Password,
    mailers::auth::AuthMailer,
    middleware::rate_limit::{auth_limited, code_limited},
    models::{
        auth_events::{self, Event},
        roles::Role,
        sessions::{Session, label_of},
        sign_ins::{Checked, SignIn},
        users,
    },
    render::render_private_page,
    return_to, sql,
    views::{
        layout::{LANG, PageMeta, seconds},
        login::{CodeForm, CodeProblem, LoginForm},
        pages,
    },
};

/// The page's address and the form's target.
pub const PATH: &str = "/login";

/// The second step's page and form's target: the mailed code.
pub const CODE: &str = "/login/code";

/// The target that mails a new code.
pub const CODE_AGAIN: &str = "/login/code/again";

/// The sign-out's target.
pub const LOGOUT: &str = "/logout";

/// What every refused sign-in is told.
const REFUSED: &str = "That email and password don't match a verified account. Not verified yet? Use the link in the welcome mail.";

/// What the form posts; empty when a field is missing.
#[derive(Debug, Deserialize)]
pub struct Submitted {
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub password: Password,
}

fn meta() -> PageMeta {
    PageMeta {
        lang: LANG,
        title: pages::SIGN_IN.into(),
        description: "Sign in to your account.".into(),
        robots: None,
        canonical: Some(PATH.into()),
        structured: None,
        signed_in: false,
    }
}

/// `GET /login`: the form; signed in already, on to the account (`Guest`).
#[debug_handler]
async fn page(State(ctx): State<AppContext>, _: Guest, req: Request) -> Result<Response> {
    render_private_page(&ctx, req, meta(), StatusCode::OK, || {
        view! { <LoginForm email=String::new() problem=None /> }
    })
    .await
}

/// `POST /login`: the session opened and its cookie handed over, then back
/// to the page kept (src/return_to.rs), else home; refused, the form again
/// with the email typed and the
/// one reason, its title starting "Error: ".
async fn submit(
    State(ctx): State<AppContext>,
    parts: Parts,
    Form(form): Form<Submitted>,
) -> Result<Response> {
    let user = users::Model::find_by_password(&ctx.db, &form.email, &form.password).await?;
    let Some(user) = user.filter(|user| user.email_verified_at.is_some()) else {
        // Which of the three it was stays out of the log: the address is
        // personal data, and the count is what matters.
        tracing::info!("sign-in refused");
        let req = Request::from_parts(parts, Body::empty());
        let email = form.email;
        return render_private_page(
            &ctx,
            req,
            meta().refused(),
            StatusCode::BAD_REQUEST,
            move || view! { <LoginForm email=email.clone() problem=Some(REFUSED.to_string()) /> },
        )
        .await;
    };
    let pool = sql::pool(&ctx);
    // An admin's second step: a code by mail, the session only once it is
    // right (src/models/sign_ins.rs). Within the wait after wrong codes no
    // code goes: the code's page says how long (src/models/auth_events.rs).
    if Role::of(pool, user.id).await.map_err(Error::wrap)? == Role::Admin {
        let mailed = auth_events::waiting(pool, user.id, Utc::now())
            .await
            .map_err(Error::wrap)?
            .is_none();
        let (secret, code, _) = SignIn::open(pool, user.id, mailed)
            .await
            .map_err(Error::wrap)?;
        if mailed {
            AuthMailer::sign_in_code(&ctx, &user, &code).await?;
            tracing::info!(pid = user.pid.to_string(), "sign-in code mailed");
        }
        let mut res = (StatusCode::SEE_OTHER, [(LOCATION, CODE)]).into_response();
        cookies::store(&mut res, &SignIn::cookie(&secret, cookies::secure(&ctx)))?;
        return Ok(res);
    }
    open_session(&ctx, &user, &parts.headers).await
}

/// A session opened for `user`, who passed every step, in the browser that
/// sent `headers`: its cookie handed over, then back to the page kept
/// (src/return_to.rs), else home. The
/// one way a sign-in ends, after the password or after its code; the count
/// of wrong codes starts again from it.
async fn open_session(
    ctx: &AppContext,
    user: &users::Model,
    headers: &HeaderMap,
) -> Result<Response> {
    let pool = sql::pool(ctx);
    let opened = Session::open(pool, user, &label_of(headers))
        .await
        .map_err(Error::wrap)?;
    // A new password since the check: the password step again.
    let Some((secret, _)) = opened else {
        tracing::info!(
            pid = user.pid.to_string(),
            "sign-in outrun by a new password"
        );
        return to_password(ctx);
    };
    auth_events::record(pool, user.id, Event::SignedIn)
        .await
        .map_err(Error::wrap)?;
    tracing::info!(pid = user.pid.to_string(), "signed in");
    // Back to the page that sent here (src/return_to.rs), once; else home.
    let to = return_to::kept(headers).unwrap_or_else(|| home::PATH.to_owned());
    let secure = cookies::secure(ctx);
    let mut res = (StatusCode::SEE_OTHER, [(LOCATION, to)]).into_response();
    cookies::store(&mut res, &Session::cookie(&secret, secure))?;
    if return_to::carried(headers) {
        cookies::store(&mut res, &return_to::cookie_deleted(secure))?;
    }
    Ok(res)
}

/// A sign-out's cookies taken away on `res`: the session's, and the page
/// kept for a sign-in (src/return_to.rs). The sign-out and the account's
/// deletion alike.
///
/// # Errors
/// A cookie could not be added; one `set_cookie` wrote always can.
pub fn signed_out_cookies(res: &mut Response, secure: bool) -> Result<()> {
    cookies::store(res, &Session::cookie_deleted(secure))?;
    cookies::store(res, &return_to::cookie_deleted(secure))
}

/// The sign-in waiting for its code, by the `signin` cookie; none, the
/// password again.
async fn waiting(ctx: &AppContext, headers: &HeaderMap) -> Result<Option<(String, SignIn)>> {
    let Some(secret) = SignIn::secret_from(headers) else {
        return Ok(None);
    };
    Ok(SignIn::find(sql::pool(ctx), &secret)
        .await
        .map_err(Error::wrap)?
        .map(|sign_in| (secret, sign_in)))
}

fn code_meta() -> PageMeta {
    PageMeta {
        title: pages::SIGN_IN_CODE.into(),
        description: "The code we mailed you, to finish signing in.".into(),
        ..meta()
    }
}

/// Back to the password: no sign-in waits, or its tries are spent. The
/// `signin` cookie taken away.
fn to_password(ctx: &AppContext) -> Result<Response> {
    let mut res = (StatusCode::SEE_OTHER, [(LOCATION, PATH)]).into_response();
    cookies::store(&mut res, &SignIn::cookie_deleted(cookies::secure(ctx)))?;
    Ok(res)
}

/// The code's page: `problem` what was refused, `said` what was done,
/// `mailed` whether a code went out at all.
async fn show_code(
    ctx: &AppContext,
    req: Request,
    status: StatusCode,
    problem: Option<CodeProblem>,
    said: Option<&'static str>,
    mailed: bool,
) -> Result<Response> {
    let meta = if problem.is_some() {
        code_meta().refused()
    } else {
        code_meta()
    };
    render_private_page(ctx, req, meta, status, move || {
        view! { <CodeForm problem=problem.clone() said=said mailed=mailed /> }
    })
    .await
}

/// What the code's page says while the account waits after wrong tries.
fn wait_line(left: i64) -> CodeProblem {
    CodeProblem::NotNow(too_many_tries(left))
}

/// The one line of the account's wait after wrong codes and passwords
/// asked again (src/models/auth_events.rs), `left` its whole seconds: the
/// code's page's and the account page's.
pub(crate) fn too_many_tries(left: i64) -> String {
    format!("Too many wrong tries. Try again in {}.", in_words(left))
}

/// A wait's whole seconds in words ([`seconds`]), at least one.
fn in_words(left: i64) -> String {
    seconds(u64::try_from(left).unwrap_or(0).max(1))
}

/// The seconds the account of `sign_in` waits before a code is checked or
/// mailed (src/models/auth_events.rs); none where it doesn't.
async fn code_wait(ctx: &AppContext, sign_in: &SignIn) -> Result<Option<i64>> {
    auth_events::waiting(sql::pool(ctx), sign_in.user_id, Utc::now())
        .await
        .map_err(Error::wrap)
}

/// `GET /login/code`: the code's form, for the sign-in waiting, saying at
/// once how long the account waits, if it does: the password reached it
/// with no code mailed.
#[debug_handler]
async fn code_page(State(ctx): State<AppContext>, req: Request) -> Result<Response> {
    let Some((_, sign_in)) = waiting(&ctx, req.headers()).await? else {
        return to_password(&ctx);
    };
    let problem = code_wait(&ctx, &sign_in).await?.map(wait_line);
    let mailed = sign_in.code_mailed();
    show_code(&ctx, req, StatusCode::OK, problem, None, mailed).await
}

/// What the code's form posts; empty when the field is missing.
#[derive(Deserialize)]
pub struct Code {
    #[serde(default)]
    pub code: String,
}

/// The code never prints.
impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Code").finish_non_exhaustive()
    }
}

/// The user a sign-in is for.
async fn user_of(ctx: &AppContext, sign_in: &SignIn) -> Result<users::Model> {
    users::Entity::find_by_id(sign_in.user_id)
        .one(&ctx.db)
        .await?
        .ok_or_else(|| Error::NotFound)
}

/// `POST /login/code`: within the account's wait, nothing checked; the code
/// right, the session opened (the sign-in closed by its check); wrong, the
/// form again with the tries left; spent, or closed since it was read, the
/// password again. A wrong or spent one counts toward the account's wait.
async fn code_submit(
    State(ctx): State<AppContext>,
    parts: Parts,
    Form(form): Form<Code>,
) -> Result<Response> {
    let Some((secret, sign_in)) = waiting(&ctx, &parts.headers).await? else {
        return to_password(&ctx);
    };
    let pool = sql::pool(&ctx);
    let user = user_of(&ctx, &sign_in).await?;
    match sign_in
        .check(pool, &secret, &form.code)
        .await
        .map_err(Error::wrap)?
    {
        Checked::Waiting(seconds) => {
            tracing::info!(seconds, "sign-in code within the wait");
            let req = Request::from_parts(parts, Body::empty());
            let problem = Some(wait_line(seconds));
            let mailed = sign_in.code_mailed();
            show_code(&ctx, req, StatusCode::BAD_REQUEST, problem, None, mailed).await
        }
        Checked::Right => {
            let mut res = open_session(&ctx, &user, &parts.headers).await?;
            cookies::store(&mut res, &SignIn::cookie_deleted(cookies::secure(&ctx)))?;
            Ok(res)
        }
        Checked::Wrong { left, tell } => {
            if tell {
                tell_of_failures(&ctx, &user, &parts.headers).await?;
            }
            let req = Request::from_parts(parts, Body::empty());
            let problem = format!(
                "That code isn't right. {left} {} left.",
                if left == 1 { "try" } else { "tries" }
            );
            let problem = Some(CodeProblem::Wrong(problem));
            show_code(&ctx, req, StatusCode::BAD_REQUEST, problem, None, true).await
        }
        Checked::Spent { tell } => {
            if tell {
                tell_of_failures(&ctx, &user, &parts.headers).await?;
            }
            tracing::info!("sign-in code tries spent");
            to_password(&ctx)
        }
        Checked::Gone => {
            tracing::info!("sign-in closed before its code was checked");
            to_password(&ctx)
        }
    }
}

/// The person told by mail at the [`auth_events::FREE_TRIES`]th wrong code
/// in a row, once a streak (`SignIn::check` says which post it was): a
/// second step failing after a right password means the password is known
/// (OWASP). The browser named in the mail.
async fn tell_of_failures(
    ctx: &AppContext,
    user: &users::Model,
    headers: &HeaderMap,
) -> Result<()> {
    let failures = auth_events::FREE_TRIES;
    tracing::info!(
        pid = user.pid.to_string(),
        failures,
        "wrong sign-in codes, the person told"
    );
    AuthMailer::code_failures(ctx, user, failures, &label_of(headers)).await
}

/// `POST /login/code/again`: a new code mailed, unless the account waits
/// after wrong codes or one went within the last minute; the form again,
/// saying which.
async fn code_again(State(ctx): State<AppContext>, parts: Parts) -> Result<Response> {
    let Some((secret, sign_in)) = waiting(&ctx, &parts.headers).await? else {
        return to_password(&ctx);
    };
    let req = Request::from_parts(parts, Body::empty());
    if let Some(seconds) = code_wait(&ctx, &sign_in).await? {
        let problem = Some(wait_line(seconds));
        let mailed = sign_in.code_mailed();
        return show_code(&ctx, req, StatusCode::OK, problem, None, mailed).await;
    }
    let renewed = sign_in
        .renew_code(sql::pool(&ctx), &secret)
        .await
        .map_err(Error::wrap)?;
    if let Some(code) = renewed {
        let user = user_of(&ctx, &sign_in).await?;
        AuthMailer::sign_in_code(&ctx, &user, &code).await?;
        let said = if sign_in.code_mailed() {
            "A new code is on its way; the one before no longer works."
        } else {
            "A code is on its way."
        };
        // The cookie's time renewed with the code's, or it would end before
        // the new code does.
        let mut res = show_code(&ctx, req, StatusCode::OK, None, Some(said), true).await?;
        cookies::store(&mut res, &SignIn::cookie(&secret, cookies::secure(&ctx)))?;
        return Ok(res);
    }
    let wait = in_words(sign_in.code_wait().unwrap_or(1));
    let problem = Some(CodeProblem::NotNow(format!(
        "You can ask for a new code in {wait}."
    )));
    let mailed = sign_in.code_mailed();
    show_code(&ctx, req, StatusCode::OK, problem, None, mailed).await
}

/// `POST /logout`: the session closed and the cookie taken away, then the
/// sign-in page. Nobody signed in, the same answer.
async fn logout(State(ctx): State<AppContext>, headers: HeaderMap) -> Result<Response> {
    if let Some(signed) = signed_in(&ctx, &headers).await? {
        Session::close(sql::pool(&ctx), signed.session.id)
            .await
            .map_err(Error::wrap)?;
        tracing::info!(pid = signed.user.pid.to_string(), "signed out");
    }
    let mut res = (StatusCode::SEE_OTHER, [(LOCATION, PATH)]).into_response();
    signed_out_cookies(&mut res, cookies::secure(&ctx))?;
    Ok(res)
}

/// The page, its post on the auth bucket (`auth_limited`), the code's on
/// their own (`code_limited`), and the sign-out.
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new()
        .add(PATH, get(page).merge(auth_limited(ctx, post(submit))))
        .add(
            CODE,
            get(code_page).merge(code_limited(ctx, post(code_submit))),
        )
        .add(CODE_AGAIN, code_limited(ctx, post(code_again)))
        .add(LOGOUT, post(logout))
}
