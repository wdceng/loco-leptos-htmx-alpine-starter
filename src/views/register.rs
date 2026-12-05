//! The sign-up page (controllers/register.rs): the form, and what it says
//! after. Plain HTML, no island: the form posts and the server answers with
//! a page, as the sign-in page's does.

use leptos::prelude::*;

use crate::{
    controllers::{login, register::PATH},
    models::users::{EMAIL_VERIFICATION_EXPIRATION_HOURS, PASSWORD_MAX, PASSWORD_MIN, SignUpField},
    views::{
        layout::{
            BUTTON, BusyForm, CLEARS, FIELD, LABEL, LEAD, NextSteps, Notice, ProblemLine, TITLE,
        },
        pages,
    },
};

/// The `id` of the line saying why the sign-up was refused.
const SIGN_UP_PROBLEM: &str = "sign-up-problem";

/// The form: the name, the email and the password. `problem` is what the
/// server refused last time, if anything, and in which field; then the
/// name and email typed come back and the line is above the form, an
/// alert. The refused field is `aria-invalid`, points at the line and has
/// the focus (`autofocus`); as the visitor leaves it changed, Alpine marks
/// it from the browser's own check and clears the mark and the line once it
/// passes, as the reset page's field does. Sent as every form is
/// (`BusyForm`).
#[component]
pub fn RegisterForm(
    name: String,
    email: String,
    problem: Option<(SignUpField, String)>,
) -> impl IntoView {
    let refused_field = problem.as_ref().map(|(field, _)| *field);
    let refused = |field: SignUpField| refused_field == Some(field);
    // The refused field's attributes: its mark, its line, the focus, and
    // Alpine's pair; none on the others.
    let marked = move |field: SignUpField| {
        let is = refused(field);
        (
            is.then_some("true"),
            is.then_some(SIGN_UP_PROBLEM),
            is,
            is.then_some(CLEARS),
            is.then_some("invalid"),
        )
    };
    let (name_invalid, name_described, name_focus, name_change, name_bind) =
        marked(SignUpField::Name);
    let (email_invalid, email_described, email_focus, email_change, email_bind) =
        marked(SignUpField::Email);
    let (password_invalid, password_described, password_focus, password_change, password_bind) =
        marked(SignUpField::Password);
    let problem = problem.map(|(_, line)| line);
    view! {
        <h1 class=TITLE>{pages::SIGN_UP}</h1>
        <p class=LEAD>
            {format!("A password of {PASSWORD_MIN} to {PASSWORD_MAX} characters. Any characters work.")}
        </p>
        <div x-data=if refused_field.is_some() {
            "{ invalid: true }"
        } else {
            "{ invalid: false }"
        }>
            <ProblemLine id=SIGN_UP_PROBLEM problem shown="invalid" />
            <BusyForm action=PATH>
                <label for="name" class=LABEL>"Name"</label>
                <input
                    id="name"
                    name="name"
                    type="text"
                    autocomplete="name"
                    autofocus=name_focus
                    required
                    value=name
                    aria-invalid=name_invalid
                    aria-describedby=name_described
                    x-on:change=name_change
                    x-bind:aria-invalid=name_bind
                    class=FIELD
                />
                <label for="email" class=format!("mt-6 {LABEL}")>"Email"</label>
                <input
                    id="email"
                    name="email"
                    type="email"
                    autocomplete="email"
                    autofocus=email_focus
                    required
                    value=email
                    aria-invalid=email_invalid
                    aria-describedby=email_described
                    x-on:change=email_change
                    x-bind:aria-invalid=email_bind
                    class=FIELD
                />
                <label for="password" class=format!("mt-6 {LABEL}")>"Password"</label>
                <input
                    id="password"
                    name="password"
                    type="password"
                    autocomplete="new-password"
                    autofocus=password_focus
                    required
                    minlength=PASSWORD_MIN
                    maxlength=PASSWORD_MAX
                    aria-invalid=password_invalid
                    aria-describedby=password_described
                    x-on:change=password_change
                    x-bind:aria-invalid=password_bind
                    class=FIELD
                />
                <button type="submit" class=BUTTON>
                    "Sign up"
                </button>
            </BusyForm>
        </div>
        <NextSteps links=vec![(login::PATH, "Have an account? Sign in")] />
    }
}

/// After a sign-up the rules took: the same words whether the address was
/// new or taken.
#[component]
pub fn RegisterSent() -> impl IntoView {
    let lead = format!(
        "We sent a link to the address you gave. Open it within {EMAIL_VERIFICATION_EXPIRATION_HOURS} hours to finish signing up. No mail? Look in the spam folder.",
    );
    view! { <Notice heading="Check your mail" lead /> }
}
