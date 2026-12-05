//! Users for the request tests, made through the model: the site's own
//! pages are what the tests exercise, and Loco's JSON auth API that once
//! made them is unmounted (src/app.rs).

use std::{
    net::SocketAddr,
    sync::atomic::{AtomicU32, Ordering},
};

use app::{
    app::App,
    middleware::cross_site::CrossSite,
    models::{
        roles::Role,
        users::{self, RegisterParams},
    },
    sql,
};
use axum::{
    Router,
    extract::{ConnectInfo, Request},
    http::{HeaderValue, Method},
    middleware::{Next, from_fn},
};
use loco_rs::{
    TestServer,
    app::{AppContext, Hooks},
    controller::middleware::MiddlewareLayer,
};
use sea_orm::IntoActiveModel;

/// The next visitor's address, one a request ([`page_server`]).
static VISITOR: AtomicU32 = AtomicU32::new(1);

/// Every route the app mounts, its placeholders filled (`{id}` as `1`),
/// with its methods.
pub fn routes(ctx: &AppContext) -> Vec<(String, Vec<Method>)> {
    App::routes(ctx)
        .collect()
        .into_iter()
        .map(|route| {
            let uri = route
                .uri
                .split('/')
                .map(|part| if part.starts_with('{') { "1" } else { part })
                .collect::<Vec<_>>()
                .join("/");
            (uri, route.actions)
        })
        .collect()
}

/// The app's routes alone, without the site-wide middleware but the
/// cross-site layer (its place in the stack: tests/requests/stack.rs),
/// each request from a visitor of its own: the site's bucket would answer
/// 429 before a walk over every page ends. The forms' own buckets stay,
/// being the routes' (`rate_limit::auth_limited`).
pub fn page_server(ctx: &AppContext) -> TestServer {
    let mut router = Router::new();
    for route in App::routes(ctx).collect() {
        router = router.route(&route.uri, route.method);
    }
    let router = CrossSite.apply(router).expect("the cross-site layer");
    let router =
        router
            .with_state(ctx.clone())
            .layer(from_fn(|mut req: Request, next: Next| async move {
                let [_, _, high, low] = VISITOR.fetch_add(1, Ordering::Relaxed).to_be_bytes();
                req.extensions_mut()
                    .insert(ConnectInfo(SocketAddr::from(([10, 9, high, low], 4321))));
                next.run(req).await
            }));
    TestServer::new(router).expect("the test server")
}

/// Every page the app draws, `(where, body)`, the one list the page-wide
/// checks read (an id twice, a click that flips, Alpine's expressions, the
/// links): every GET route that answers a page, signed out and signed in
/// as a member, a reset's and a verification's page with their token, and
/// an admin's code step. Asked of [`page_server`].
pub async fn every_page(ctx: &AppContext) -> Vec<(String, String)> {
    let server = page_server(ctx);
    let member = user(ctx, "every-page-member@example.com", true).await;
    let cookie = session_cookie(&server, &member.email, "Firefox on a Mac").await;
    let mut pages = Vec::new();
    let is_page = |res: &axum_test::TestResponse| {
        res.maybe_header("content-type").is_some_and(|kind| {
            kind.to_str()
                .is_ok_and(|kind| kind.starts_with("text/html"))
        })
    };
    for (uri, methods) in routes(ctx) {
        if !methods.contains(&Method::GET) {
            continue;
        }
        for signed_in in [false, true] {
            let mut ask = server.get(&uri).wants_page();
            if signed_in {
                ask = ask.add_header("cookie", cookie.clone());
            }
            let res = ask.await;
            if is_page(&res) {
                let who = if signed_in { "signed in" } else { "signed out" };
                pages.push((format!("{uri} ({who})"), res.text()));
            }
        }
    }
    for uri in ["/reset?token=a-token", "/verify?token=a-token"] {
        let res = server.get(uri).wants_page().await;
        assert!(is_page(&res), "{uri}");
        pages.push((uri.to_owned(), res.text()));
    }
    let admin = user(ctx, "every-page-admin@example.com", true).await;
    Role::Admin
        .give(sql::pool(ctx), admin.id)
        .await
        .expect("given");
    let res = server
        .post("/login")
        .form(&sign_in(&admin.email, PASSWORD))
        .await;
    assert_eq!(res.status_code(), 303, "the password step");
    let signin = res
        .header("set-cookie")
        .to_str()
        .expect("a cookie")
        .split(';')
        .next()
        .expect("the pair")
        .to_owned();
    let res = server
        .get("/login/code")
        .wants_page()
        .add_header("cookie", signin)
        .await;
    assert!(is_page(&res), "the code step");
    pages.push(("/login/code".to_owned(), res.text()));
    pages
}

/// A request for a page, as a browser asks for one: `Accept: text/html`,
/// which makes the site answer with a page, not the one line a script's
/// request gets (`render::accepts_html`). Every page request's one way.
pub trait WantsPage {
    #[must_use]
    fn wants_page(self) -> Self;
}

impl WantsPage for axum_test::TestRequest {
    fn wants_page(self) -> Self {
        self.add_header("accept", "text/html")
    }
}

/// That no id stands twice in `body`: a second one makes a label, an
/// `aria-labelledby`, a `commandfor` or a script find the first.
pub fn assert_unique_ids(body: &str) {
    let mut ids: Vec<&str> = body
        .split(r#" id=""#)
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    ids.sort_unstable();
    let twice: Vec<&str> = ids
        .windows(2)
        .filter(|pair| pair[0] == pair[1])
        .map(|pair| pair[0])
        .collect();
    assert!(twice.is_empty(), "ids twice: {twice:?}");
}

/// Every test user's password: at least 8 characters
/// (`users::PASSWORD_MIN`).
pub const PASSWORD: &str = "12341234";

/// A user with `email` and [`PASSWORD`], named Ana, who signed up, verified
/// when `verified`.
pub async fn user(ctx: &AppContext, email: &str, verified: bool) -> users::Model {
    let user = users::Model::create_with_password(
        &ctx.db,
        &RegisterParams {
            email: email.into(),
            password: PASSWORD.into(),
            name: "Ana".into(),
        },
    )
    .await
    .expect("the user is created");
    if !verified {
        return user;
    }
    user.into_active_model()
        .verified(&ctx.db)
        .await
        .expect("verified")
}

/// The sign-in form's fields.
pub fn sign_in(email: &str, password: &str) -> serde_json::Value {
    serde_json::json!({ "email": email, "password": password })
}

/// The header a page's nonce is read from ([`without_nonce`]).
pub const CSP: &str = "content-security-policy";

/// A page with its CSP nonce blanked, read from the answer's own policy:
/// the one thing two answers alike differ in, new on every request
/// (src/render.rs), and stamped by Leptos in more than `nonce=`, its
/// preload links' `crossorigin` too.
pub fn without_nonce(csp: &HeaderValue, page: &str) -> String {
    let nonce = csp
        .to_str()
        .ok()
        .and_then(|csp| csp.split("'nonce-").nth(1))
        .and_then(|rest| rest.split('\'').next())
        .expect("the page's CSP names its nonce");
    page.replace(nonce, "")
}

/// The `Cookie` header of a session `email` and [`PASSWORD`] opened
/// through the sign-in page, in a browser named by `user_agent`.
pub async fn session_cookie(
    request: &loco_rs::TestServer,
    email: &str,
    user_agent: &str,
) -> String {
    let res = request
        .post("/login")
        .add_header("user-agent", user_agent.to_owned())
        .form(&sign_in(email, PASSWORD))
        .await;
    assert_eq!(res.status_code(), 303, "signed in: {}", res.text());
    let set = res.header("set-cookie");
    let set = set.to_str().expect("a cookie");
    set.split(';').next().expect("the pair").to_string()
}

/// Whether `email` and `password` sign in through the page: a 303 with the
/// session's cookie, where a refusal is the form again, a 400.
pub async fn signs_in(request: &loco_rs::TestServer, email: &str, password: &str) -> bool {
    let res = request.post("/login").form(&sign_in(email, password)).await;
    match res.status_code().as_u16() {
        303 => true,
        400 => false,
        other => panic!("the sign-in answered {other}: {}", res.text()),
    }
}
