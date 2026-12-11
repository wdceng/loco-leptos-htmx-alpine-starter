//! Who is signed in: the user a request's `session` cookie names
//! (src/models/sessions.rs), read from the database on every request, so a
//! sign-out or a password reset holds at once, where a token would hold
//! until it ran out. [`Signed`] is an extractor: a handler that takes it
//! runs only for a signed-in user, anyone else being sent to the sign-in
//! page (a page request) or answered with one line (a script's request).
//! [`Guest`] is its other side: a page for a visitor alone (the sign-in,
//! the sign-up) sends a signed-in person to their account. Only the
//! sign-out reads [`signed_in`] itself: it answers a visitor the same. Loco's
//! own `auth::JWT` extractor is
//! not used: its 401 would show the error page rather than the sign-in, and
//! its token nothing could cancel. As an islands app on this stack does it.

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, Method, StatusCode, header::LOCATION, request::Parts},
    response::{IntoResponse, Response},
};
use chrono::Utc;
use loco_rs::prelude::*;

use crate::{
    after,
    controllers::{account, login},
    cookies,
    hashing::Password,
    mailers::auth::AuthMailer,
    models::{
        _entities::users,
        auth_events::{self, PasswordTry},
        roles::Role,
        sessions::{Session, label_of},
    },
    render::accepts_html,
    return_to, sql,
};

/// The signed-in user and their session, a handler's proof that someone
/// is signed in.
#[derive(Clone)]
pub struct Signed {
    pub user: users::Model,
    pub session: Session,
}

/// The user's and the session's ids alone: the user's row holds the
/// password's hash and the links' tokens.
impl std::fmt::Debug for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Signed")
            .field("user", &self.user.id)
            .field("session", &self.session.id)
            .finish_non_exhaustive()
    }
}

/// A password asked again in a session, as [`Signed::confirm_password`]
/// found it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirmed {
    /// Right: the session is proven from now.
    Right,
    Wrong,
    /// The account waits after wrong tries, these whole seconds: nothing
    /// checked.
    Waiting(i64),
}

impl Signed {
    /// Whether `typed` is the user's password, for a form that asks it
    /// again (a new password, the account's deletion): every such form's
    /// one way. Counted per account as the sign-in's code is
    /// (`auth_events::password_try`): a session taken from an unlocked
    /// computer guesses no faster, and at the
    /// [`auth_events::FREE_TRIES`]th wrong try in a row the person is
    /// mailed, the browser named. Right, the session is proven from now
    /// (`Session::prove`). The try, the check and what it decides run in a
    /// task of their own (src/after.rs): a request dropped mid-check never
    /// leaves a right password counted wrong.
    ///
    /// # Errors
    /// The database refused the write, the mail could not be sent, or the
    /// task was lost.
    pub async fn confirm_password(
        &mut self,
        ctx: &AppContext,
        headers: &HeaderMap,
        typed: Password,
    ) -> Result<Confirmed> {
        let (ctx, user) = (ctx.clone(), self.user.clone());
        let (session, browser) = (self.session.id, label_of(headers));
        let confirmed =
            after::spawn(async move { check(&ctx, &user, session, &typed, &browser).await })
                .await
                .map_err(|e| Error::Message(format!("signed: a password check was lost: {e}")))??;
        if confirmed == Confirmed::Right {
            self.session.proven_at = Utc::now();
        }
        Ok(confirmed)
    }
}

/// [`Signed::confirm_password`]'s work: the try counted, the password
/// checked, then the try taken back and the session proven, or the person
/// mailed at the [`auth_events::FREE_TRIES`]th wrong one.
async fn check(
    ctx: &AppContext,
    user: &users::Model,
    session: i64,
    typed: &Password,
    browser: &str,
) -> Result<Confirmed> {
    let pool = sql::pool(ctx);
    let (id, failures) = match auth_events::password_try(pool, user.id)
        .await
        .map_err(Error::wrap)?
    {
        PasswordTry::Waiting(seconds) => return Ok(Confirmed::Waiting(seconds)),
        PasswordTry::Counted { id, failures } => (id, failures),
    };
    if user.verify_password(typed).await {
        auth_events::password_right(pool, id)
            .await
            .map_err(Error::wrap)?;
        Session::prove(pool, session).await.map_err(Error::wrap)?;
        return Ok(Confirmed::Right);
    }
    if failures == auth_events::FREE_TRIES {
        tracing::info!(
            pid = user.pid.to_string(),
            failures,
            "wrong passwords asked again, the person told"
        );
        AuthMailer::password_failures(ctx, user, failures, browser).await?;
    }
    Ok(Confirmed::Wrong)
}

/// The user `headers`' cookie signs in, if any: a live session
/// (src/models/sessions.rs) and the user it belongs to.
///
/// # Errors
/// The database could not be read.
pub async fn signed_in(ctx: &AppContext, headers: &HeaderMap) -> Result<Option<Signed>> {
    let Some(secret) = Session::secret_from(headers) else {
        return Ok(None);
    };
    let Some(session) = Session::find(sql::pool(ctx), &secret)
        .await
        .map_err(Error::wrap)?
    else {
        return Ok(None);
    };
    let Some(user) = users::Entity::find_by_id(session.user_id)
        .one(&ctx.db)
        .await?
    else {
        return Ok(None);
    };
    // When it was last used, for the account page's list of browsers: a
    // write once in a while, never one that fails the request.
    if let Err(e) = session.seen(sql::pool(ctx)).await {
        tracing::warn!(error = %e, "signed: the session's last use could not be written");
    }
    Ok(Some(Signed { user, session }))
}

impl FromRequestParts<AppContext> for Signed {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self, Response> {
        match signed_in(ctx, &parts.headers).await {
            Ok(Some(signed)) => Ok(signed),
            Ok(None) => Err(to_sign_in(parts, cookies::secure(ctx))),
            Err(e) => Err(unread(&e)),
        }
    }
}

/// The session could not be read: logged, and a 500.
fn unread(e: &Error) -> Response {
    tracing::error!(error = %e, "signed: the session could not be read");
    StatusCode::INTERNAL_SERVER_ERROR.into_response()
}

/// Nobody signed in, a guest page's proof of it: someone signed in is sent
/// to their account, the one first page every role has, never home, whose
/// header links the sign-in. As an islands app on this stack does it. A
/// plain 303, which htmx follows in place: Back to the sign-in after
/// signing in shows the account under the sign-in's address, as
/// `to_sign_in` accepts for [`Signed`]; `HX-Redirect` would trap Back.
#[derive(Clone, Copy, Debug)]
pub struct Guest;

impl FromRequestParts<AppContext> for Guest {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self, Response> {
        match signed_in(ctx, &parts.headers).await {
            Ok(None) => Ok(Self),
            Ok(Some(_)) => {
                Err((StatusCode::SEE_OTHER, [(LOCATION, account::PATH)]).into_response())
            }
            Err(e) => Err(unread(&e)),
        }
    }
}

/// A signed-in admin (`Role::Admin`, src/models/roles.rs), a handler's
/// proof of it: nobody signed in goes to the sign-in, as with [`Signed`];
/// someone signed in with another role gets a 403, which the error page
/// layer shows as a page to a browser (src/middleware/error_page.rs). An
/// app with more roles writes one such extractor a role. As an islands
/// app on this stack guards its staff's pages.
/// Its field is private, so only the extractor below makes one.
#[derive(Clone, Debug)]
pub struct Admin(Signed);

impl Admin {
    /// The admin's user and session.
    #[must_use]
    pub const fn signed(&self) -> &Signed {
        &self.0
    }
}

impl FromRequestParts<AppContext> for Admin {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, ctx: &AppContext) -> Result<Self, Response> {
        let signed = Signed::from_request_parts(parts, ctx).await?;
        match Role::of(sql::pool(ctx), signed.user.id).await {
            Ok(Role::Admin) => Ok(Self(signed)),
            Ok(_) => {
                tracing::info!(pid = signed.user.pid.to_string(), "admin page refused");
                Err(StatusCode::FORBIDDEN.into_response())
            }
            Err(e) => {
                tracing::error!(error = %e, "signed: the role could not be read");
                Err(StatusCode::INTERNAL_SERVER_ERROR.into_response())
            }
        }
    }
}

/// Where a request with nobody signed in goes: a page asked for, a move
/// between pages in place too (`HX-Boosted`, and Back's
/// `HX-History-Restore-Request`: htmx follows the redirect and puts the
/// sign-in's page in place of the page), is sent to the sign-in. htmx's
/// other requests (a form inside a page, the session run out) get a 401
/// naming the sign-in in `HX-Redirect`, which htmx follows as a page load:
/// followed as a redirect, the sign-in's page would have been swapped into
/// the part. A script's request gets one line. A page load (a GET sent to
/// the sign-in) keeps its address for the sign-in to lead back to
/// (src/return_to.rs); a post's address is not a page to come back to.
fn to_sign_in(parts: &Parts, secure: bool) -> Response {
    let headers = &parts.headers;
    let moves = ["hx-boosted", "hx-history-restore-request"]
        .iter()
        .any(|name| headers.contains_key(*name));
    if headers.contains_key("hx-request") && !moves {
        return (
            StatusCode::UNAUTHORIZED,
            [("hx-redirect", login::PATH)],
            "Unauthorized",
        )
            .into_response();
    }
    if !accepts_html(headers) {
        return (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
    }
    let mut res = (StatusCode::SEE_OTHER, [(LOCATION, login::PATH)]).into_response();
    if parts.method == Method::GET {
        let path = parts
            .uri
            .path_and_query()
            .map_or_else(|| parts.uri.path(), |path| path.as_str());
        if let Some(cookie) = return_to::cookie(path, secure)
            && let Err(e) = cookies::store(&mut res, &cookie)
        {
            tracing::warn!(error = %e, "signed: the page to come back to could not be kept");
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use axum::http::Request;

    use super::*;

    /// A request's parts: `method` on `uri` with the headers `pairs`. The
    /// cookie kept is checked in tests/requests/login.rs, through
    /// src/cookies.rs's one reader.
    fn parts(method: Method, uri: &str, pairs: &[(&'static str, &'static str)]) -> Parts {
        let mut request = Request::builder().method(method).uri(uri);
        for (name, value) in pairs {
            request = request.header(*name, *value);
        }
        request.body(()).expect("a request").into_parts().0
    }

    #[test]
    fn a_page_asked_for_is_sent_to_the_sign_in() {
        let asked = parts(Method::GET, "/account?x=1", &[("accept", "text/html")]);
        let res = to_sign_in(&asked, false);
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[LOCATION], login::PATH);
    }

    #[test]
    fn a_move_in_place_is_sent_there_too() {
        for flag in ["hx-boosted", "hx-history-restore-request"] {
            let asked = parts(
                Method::GET,
                "/account",
                &[
                    ("accept", "text/html"),
                    ("hx-request", "true"),
                    (flag, "true"),
                ],
            );
            let res = to_sign_in(&asked, false);
            assert_eq!(res.status(), StatusCode::SEE_OTHER, "{flag}");
        }
    }

    #[test]
    fn htmx_inside_a_page_is_told_to_load_the_sign_in() {
        let asked = parts(
            Method::GET,
            "/account",
            &[("accept", "text/html"), ("hx-request", "true")],
        );
        let res = to_sign_in(&asked, false);
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert_eq!(res.headers()["hx-redirect"], login::PATH);
    }

    #[test]
    fn a_script_gets_one_line() {
        let asked = parts(Method::GET, "/account", &[("accept", "application/json")]);
        let res = to_sign_in(&asked, false);
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        assert!(!res.headers().contains_key(LOCATION));
    }
}
