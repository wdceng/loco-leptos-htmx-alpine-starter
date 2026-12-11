//! `/account`: the signed-in user's own page. Who they are, the browsers
//! they are signed in on (src/models/sessions.rs), each signed out on its
//! own or all but this one, a new password, and the account deleted. Plain
//! HTML forms, so they work without the islands bundle; nobody signed in is
//! sent to the sign-in (`Signed`).
//!
//! Deleting the account asks for the password, unless the person proved
//! who they are in this session within the last fifteen minutes
//! (`Session::proven`): a session taken from an unlocked computer later
//! deletes nothing. A new password needs the current one, and signs out
//! every other browser. A password asked again goes through
//! `Signed::confirm_password` alone (controllers/signed.rs), counted per
//! account with a wait after five wrong tries and the person mailed. The
//! posts that take a password are on the auth bucket
//! (`settings.rate_limit.auth`). As an islands app on this stack has its
//! account page.

use axum::{
    Form,
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Request, multipart::MultipartError},
    http::{StatusCode, header::LOCATION, request::Parts},
};
// Named import on purpose: `leptos::prelude::*` also exports an `Error`
// type that would shadow Loco's.
use leptos::view;
use loco_rs::prelude::*;
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::{
    app::stored,
    controllers::{
        login,
        signed::{Confirmed, Signed},
    },
    cookies,
    hashing::Password,
    mailers::auth::AuthMailer,
    middleware::rate_limit::auth_limited,
    models::{
        avatars::{self, Avatars},
        sessions::{self, Session, label_of},
        users::{self, password_problem},
    },
    render::render_private_page,
    sql, uploads,
    views::{
        account::{AccountDeleted, AccountPage, Browsers, Problem},
        layout::{LANG, PageMeta},
        pages,
    },
};

/// The page's address.
pub const PATH: &str = "/account";

/// The target that signs out every other browser.
pub const CLOSE_OTHERS: &str = "/account/browsers/close-others";

/// The target that signs out one browser, `{id}` its session's row.
pub const CLOSE_ONE: &str = "/account/browsers/{id}/close";

/// The new password's target.
pub const PASSWORD: &str = "/account/password";

/// The avatar's target.
pub const AVATAR: &str = "/account/avatar";

/// The deletion's target.
pub const DELETE: &str = "/account/delete";

/// Where a deleted account ends.
pub const DELETED: &str = "/account/deleted";

/// What is said when the password given isn't the account's.
const WRONG_PASSWORD: &str = "That isn't your current password.";

/// What is said when the delete was posted with no password, its session's
/// proof run out since the page was drawn.
const TYPE_PASSWORD: &str = "Type your password to delete the account.";

/// The address that signs out the browser of session `id`.
#[must_use]
pub fn close_one(id: i64) -> String {
    CLOSE_ONE.replace("{id}", &id.to_string())
}

/// The new password's form; empty when a field is missing.
#[derive(Debug, Deserialize)]
pub struct NewPassword {
    #[serde(default)]
    pub current: Password,
    #[serde(default)]
    pub password: Password,
}

/// The deletion's form: the password, unless the session is proven.
#[derive(Debug, Deserialize)]
pub struct Deletion {
    #[serde(default)]
    pub password: Password,
}

fn meta() -> PageMeta {
    PageMeta {
        lang: LANG,
        title: pages::ACCOUNT.into(),
        description: "Your account: where you are signed in, your password.".into(),
        // A page of one signed-in person, never a search's.
        robots: Some("noindex"),
        canonical: None,
        structured: None,
        // Behind `Signed`: only a signed-in person sees it.
        signed_in: true,
    }
}

/// The page for `signed`, with what was refused or done, if anything.
async fn answer(
    ctx: &AppContext,
    req: Request,
    signed: Signed,
    status: StatusCode,
    problem: Option<Problem>,
    said: Option<&'static str>,
) -> Result<Response> {
    let pool = sql::pool(ctx);
    let (listed, all) = Session::browsers(pool, signed.user.id, signed.session.id)
        .await
        .map_err(Error::wrap)?;
    let browsers = Browsers::of(listed, all, signed.session.id);
    let avatar = avatars::of(pool, signed.user.id)
        .await
        .map_err(Error::wrap)?
        .map(|name| format!("{}{name}", uploads::PREFIX));
    let meta = if problem.is_some() {
        meta().refused()
    } else {
        meta()
    };
    let (name, email, proven) = (
        signed.user.name.clone(),
        signed.user.email.clone(),
        signed.session.proven(),
    );
    render_private_page(ctx, req, meta, status, move || {
        view! {
            <AccountPage
                name=name.clone()
                email=email.clone()
                browsers=browsers.clone()
                avatar=avatar.clone()
                proven=proven
                problem=problem.clone()
                said=said
            />
        }
    })
    .await
}

/// `GET /account`.
#[debug_handler]
async fn page(State(ctx): State<AppContext>, signed: Signed, req: Request) -> Result<Response> {
    answer(&ctx, req, signed, StatusCode::OK, None, None).await
}

/// `POST /account/avatar`: the picture sent made into the avatar
/// (src/uploads.rs), off the async threads, a few at a time
/// (`uploads::Place`), kept and named in the uploads' turn
/// (`uploads::in_turn`), then the page again; the one
/// it replaces gone once nobody shows it. Refused, the page with the
/// reason, its title starting "Error: ".
async fn avatar(
    State(ctx): State<AppContext>,
    signed: Signed,
    parts: Parts,
    mut form: Multipart,
) -> Result<Response> {
    let req = Request::from_parts(parts, Body::empty());
    // A place among the uploads at once, taken before the body is read.
    let place = uploads::Place::wait().await?;
    let made = match avatar_field(&mut form).await {
        Ok(upload) if !upload.is_empty() => uploads::make_avatar(place, upload).await?,
        // Refused: the place given back before the page is drawn.
        refused => {
            drop(place);
            refused.and(Err("Choose a picture first."))
        }
    };
    let made = match made {
        Ok(made) => made,
        Err(reason) => {
            let problem = Problem::Avatar(reason.to_string());
            return answer(
                &ctx,
                req,
                signed,
                StatusCode::BAD_REQUEST,
                Some(problem),
                None,
            )
            .await;
        }
    };
    let Avatars(folder) = stored(&ctx)?;
    let (pool, user_id) = (sql::pool(&ctx).clone(), signed.user.id);
    uploads::in_turn(async move { replace_avatar(&pool, &folder, user_id, &made).await }).await??;
    tracing::info!(pid = signed.user.pid.to_string(), "avatar changed");
    let said = "Your picture is changed.";
    answer(&ctx, req, signed, StatusCode::OK, None, Some(said)).await
}

/// The bytes of the form's `avatar` field, empty where none came. Refused
/// where the body ran over the route's limit ([`uploads::TOO_LARGE`]) or
/// broke off ([`uploads::NOT_A_PICTURE`]), never read as no picture.
async fn avatar_field(form: &mut Multipart) -> std::result::Result<Vec<u8>, &'static str> {
    let refusal = |e: MultipartError| {
        if e.status() == StatusCode::PAYLOAD_TOO_LARGE {
            uploads::TOO_LARGE
        } else {
            uploads::NOT_A_PICTURE
        }
    };
    let mut upload = Vec::new();
    while let Some(field) = form.next_field().await.map_err(refusal)? {
        if field.name() == Some("avatar") {
            upload = field.bytes().await.map_err(refusal)?.to_vec();
        }
    }
    Ok(upload)
}

/// `avatar` kept and made `user_id`'s, the one it replaced taken away
/// once nobody shows it. Run in the uploads' turn (`uploads::in_turn`). The
/// file kept goes too where no row names it after all: the write refused,
/// or the account deleted meanwhile.
async fn replace_avatar(
    pool: &SqlitePool,
    folder: &std::path::Path,
    user_id: i64,
    avatar: &uploads::Avatar,
) -> Result<()> {
    uploads::keep(folder, avatar).await.map_err(Error::wrap)?;
    let name = &avatar.name;
    let before = match avatars::set(pool, user_id, name).await {
        Ok(before) => before,
        Err(e) => {
            forget_unused(pool, folder, name).await?;
            return Err(Error::wrap(e));
        }
    };
    if let Some(before) = before.filter(|before| before != name) {
        forget_unused(pool, folder, &before).await?;
    }
    forget_unused(pool, folder, name).await
}

/// The avatar `name` taken away from `folder` once no user shows it. Run in
/// the uploads' turn.
async fn forget_unused(pool: &SqlitePool, folder: &std::path::Path, name: &str) -> Result<()> {
    if !avatars::in_use(pool, name).await.map_err(Error::wrap)? {
        uploads::forget(folder, name).await.map_err(Error::wrap)?;
    }
    Ok(())
}

/// `POST /account/browsers/{id}/close`: that browser signed out, if it is
/// one of the user's, then the page again.
async fn close(
    State(ctx): State<AppContext>,
    signed: Signed,
    Path(id): Path<i64>,
) -> Result<Response> {
    if Session::close_of(sql::pool(&ctx), signed.user.id, id)
        .await
        .map_err(Error::wrap)?
    {
        tracing::info!(pid = signed.user.pid.to_string(), "a browser signed out");
    }
    Ok((StatusCode::SEE_OTHER, [(LOCATION, PATH)]).into_response())
}

/// `POST /account/browsers/close-others`: every browser but this one
/// signed out, a sign-in waiting for its code too, then the page again.
async fn close_others(State(ctx): State<AppContext>, signed: Signed) -> Result<Response> {
    Session::close_other_ways_in(sql::pool(&ctx), signed.user.id, signed.session.id)
        .await
        .map_err(Error::wrap)?;
    tracing::info!(
        pid = signed.user.pid.to_string(),
        "the other browsers signed out"
    );
    Ok((StatusCode::SEE_OTHER, [(LOCATION, PATH)]).into_response())
}

/// `POST /account/password`: the current password, then the new one's
/// rule; a new password signs out every other browser and proves this
/// session. Refused, the page again with the reason, its title starting
/// "Error: ".
async fn password(
    State(ctx): State<AppContext>,
    mut signed: Signed,
    parts: Parts,
    Form(form): Form<NewPassword>,
) -> Result<Response> {
    let browser = label_of(&parts.headers);
    let confirmed = signed
        .confirm_password(&ctx, &parts.headers, form.current)
        .await?;
    let req = Request::from_parts(parts, Body::empty());
    let refused = match confirmed {
        Confirmed::Right => password_problem(&form.password).map(Problem::New),
        Confirmed::Wrong => Some(Problem::Current(WRONG_PASSWORD.to_string())),
        Confirmed::Waiting(left) => Some(Problem::Current(login::too_many_tries(left))),
    };
    if let Some(problem) = refused {
        return answer(
            &ctx,
            req,
            signed,
            StatusCode::BAD_REQUEST,
            Some(problem),
            None,
        )
        .await;
    }
    let user = signed.user.clone();
    let kept = signed.session.id;
    let how = sessions::NewPassword::Changed { kept };
    if !Session::set_password(sql::pool(&ctx), user.id, &form.password, how).await? {
        return closed_meanwhile(&ctx, &user, "password not changed");
    }
    signed.session.proven_at = chrono::Utc::now();
    tracing::info!(
        pid = user.pid.to_string(),
        "password changed on the account page"
    );
    // Told by mail, with the way to a new one (OWASP ASVS 4.0.3, 2.2.3).
    AuthMailer::password_changed(&ctx, &user, &browser).await?;
    let said = "Your password is changed, and every other browser is signed out.";
    answer(&ctx, req, signed, StatusCode::OK, None, Some(said)).await
}

/// `POST /account/delete`: the password, unless the session is proven;
/// then the user is gone, the cookie with them, and the browser goes to
/// [`DELETED`]. The account's sessions, sign-ins and events go with its
/// row, by the database's cascade (`ON DELETE CASCADE`, foreign keys on
/// for every connection of the pool).
async fn delete(
    State(ctx): State<AppContext>,
    mut signed: Signed,
    parts: Parts,
    Form(form): Form<Deletion>,
) -> Result<Response> {
    // None typed: the dialog was drawn while the session was proven, and
    // its minutes ran out before the post; asked for, never counted.
    let refused = if signed.session.proven() {
        None
    } else if form.password.is_empty() {
        Some(TYPE_PASSWORD.to_string())
    } else {
        match signed
            .confirm_password(&ctx, &parts.headers, form.password)
            .await?
        {
            Confirmed::Right => None,
            Confirmed::Wrong => Some(WRONG_PASSWORD.to_string()),
            Confirmed::Waiting(left) => Some(login::too_many_tries(left)),
        }
    };
    if let Some(refused) = refused {
        let req = Request::from_parts(parts, Body::empty());
        let problem = Problem::Delete(refused);
        return answer(
            &ctx,
            req,
            signed,
            StatusCode::BAD_REQUEST,
            Some(problem),
            None,
        )
        .await;
    }
    let Avatars(folder) = stored(&ctx)?;
    let (pool, user_id, kept) = (sql::pool(&ctx).clone(), signed.user.id, signed.session.id);
    // In the uploads' turn: no save of the same picture keeps its file meanwhile.
    let deleted = uploads::in_turn(async move {
        let avatar = avatars::of(&pool, user_id).await.map_err(Error::wrap)?;
        if !Session::delete_account(&pool, user_id, kept)
            .await
            .map_err(Error::wrap)?
        {
            return Ok(false);
        }
        // The picture with the account, once nobody else shows it.
        if let Some(avatar) = avatar {
            forget_unused(&pool, &folder, &avatar).await?;
        }
        Ok::<_, Error>(true)
    })
    .await??;
    if !deleted {
        return closed_meanwhile(&ctx, &signed.user, "account not deleted");
    }
    tracing::info!(pid = signed.user.pid.to_string(), "account deleted");
    let mut res = (StatusCode::SEE_OTHER, [(LOCATION, DELETED)]).into_response();
    login::signed_out_cookies(&mut res, cookies::secure(&ctx))?;
    Ok(res)
}

/// The session was closed between its read and the write (a reset, or a
/// new password in another browser): nothing changed, and the browser is
/// signed out to the sign-in, as the next request would find it.
fn closed_meanwhile(ctx: &AppContext, user: &users::Model, what: &str) -> Result<Response> {
    tracing::info!(
        pid = user.pid.to_string(),
        "{what}: the session was closed meanwhile"
    );
    let mut res = (StatusCode::SEE_OTHER, [(LOCATION, login::PATH)]).into_response();
    login::signed_out_cookies(&mut res, cookies::secure(ctx))?;
    Ok(res)
}

/// `GET /account/deleted`: the account is gone; nobody is signed in.
#[debug_handler]
async fn deleted(State(ctx): State<AppContext>, req: Request) -> Result<Response> {
    let meta = PageMeta {
        title: pages::ACCOUNT_DELETED.into(),
        signed_in: false,
        ..meta()
    };
    render_private_page(&ctx, req, meta, StatusCode::OK, || {
        view! { <AccountDeleted /> }
    })
    .await
}

/// The page and its posts, the ones that take a password on the auth
/// bucket.
pub fn routes(ctx: &AppContext) -> Routes {
    Routes::new()
        .add(PATH, get(page))
        .add(CLOSE_ONE, post(close))
        .add(CLOSE_OTHERS, post(close_others))
        .add(PASSWORD, auth_limited(ctx, post(password)))
        // The upload's own body limit, over the site's 64 KB: axum's
        // `DefaultBodyLimit`, which Loco's `limit_payload` sets for every
        // route and this route's layer, the inner one, overrides.
        .add(
            AVATAR,
            auth_limited(ctx, post(avatar)).route_layer(DefaultBodyLimit::max(uploads::MAX_BYTES)),
        )
        .add(DELETE, auth_limited(ctx, post(delete)))
        .add(DELETED, get(deleted))
}
