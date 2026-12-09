//! A secret never prints in a `Debug`: a password, a link's token, a
//! mailed code, a user's row. A log line or a panic shows the rest. As an
//! islands app on this stack keeps them (2026-12-08); the guard
//! `no_derived_debug_prints_a_secret` (tests/one_job.rs) keeps new ones out.

use app::{
    controllers::{auth::ResetParams, login, reset, signed::Signed, verify},
    hashing::Password,
    models::{_entities::users, sessions::Session},
    views::auth::LoginResponse,
};
use chrono::{DateTime, Utc};

const SECRET: &str = "a-secret-nobody-sees";

/// `printed` shows none of the secret.
fn hidden(printed: &str) {
    assert!(!printed.contains(SECRET), "printed: {printed}");
}

#[test]
fn a_signed_in_person_prints_their_ids_alone() {
    let now = Utc::now();
    let user = users::Model {
        created_at: now.into(),
        updated_at: now.into(),
        id: 7,
        pid: uuid::Uuid::nil(),
        email: "person@example.com".into(),
        password: SECRET.into(),
        api_key: SECRET.into(),
        name: "Person".into(),
        reset_token: Some(SECRET.into()),
        reset_sent_at: None,
        email_verification_token: Some(SECRET.into()),
        email_verification_sent_at: None,
        email_verified_at: None,
        magic_link_token: Some(SECRET.into()),
        magic_link_expiration: None,
    };
    let session = Session {
        id: 3,
        user_id: 7,
        expires_at: DateTime::<Utc>::MAX_UTC,
        seen_at: now,
        proven_at: now,
    };
    let printed = format!("{:?}", Signed { user, session });
    hidden(&printed);
    assert_eq!(printed, "Signed { user: 7, session: 3, .. }");
}

#[test]
fn a_mailed_code_never_prints() {
    let code = SECRET.to_owned();
    hidden(&format!("{:?}", login::Code { code }));
}

#[test]
fn a_reset_links_token_never_prints() {
    let token = SECRET.to_owned();
    hidden(&format!("{:?}", reset::Link { token }));
}

#[test]
fn a_reset_forms_token_and_password_never_print() {
    let form = reset::Submitted {
        token: SECRET.into(),
        password: Password::from(SECRET),
    };
    hidden(&format!("{form:?}"));
}

#[test]
fn a_verify_links_token_never_prints() {
    let token = SECRET.to_owned();
    hidden(&format!("{:?}", verify::Link { token }));
}

#[test]
fn the_apis_reset_never_prints_its_token_or_password() {
    let params = ResetParams {
        token: SECRET.into(),
        password: Password::from(SECRET),
    };
    hidden(&format!("{params:?}"));
}

#[test]
fn the_apis_sign_in_answer_never_prints_its_token() {
    let answer = LoginResponse {
        token: SECRET.into(),
        pid: "a-pid".into(),
        name: "Person".into(),
        is_verified: true,
    };
    hidden(&format!("{answer:?}"));
}

#[test]
fn a_form_with_a_password_never_prints_it() {
    let form = login::Submitted {
        email: "person@example.com".into(),
        password: Password::from(SECRET),
    };
    hidden(&format!("{form:?}"));
}
