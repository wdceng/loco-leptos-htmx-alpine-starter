//! The HTML part of the auth mails, as Leptos components. Loco's starter
//! shipped them as Tera templates (`html.t`); here a misspelled value is a
//! compile error instead of a failed send, and every value is escaped by
//! Leptos, the name a visitor typed at registration included. The subject
//! and the text part are plain `format!` in `mailers/auth.rs`: no markup.
//!
//! The app is named by `APP_NAME`, never Loco's, and a mail says what the
//! site says ("sign in"). Mail clients ignore stylesheets, so these carry
//! no classes; if a mail ever needs styling, inline `style=` is fine here,
//! since the page CSP doesn't apply to mail.

use leptos::prelude::*;

use super::layout::{APP_NAME, LANG};

/// A whole mail document around `body`, ready for `Email::html`.
pub fn document(body: impl IntoView + 'static) -> String {
    let html = view! {
        <html lang=LANG>
            <head>
                <meta charset="utf-8" />
            </head>
            <body>{body}</body>
        </html>
    }
    .to_html();
    format!("<!DOCTYPE html>{html}")
}

/// The welcome mail. No name: whoever registers types it, and the mail goes
/// to any address they give, verified by nobody yet.
#[component]
pub fn WelcomeMail(verify_link: String) -> impl IntoView {
    view! {
        <p>"Hello,"</p>
        <p>
            {format!(
                "Welcome to {APP_NAME}! Verify your address with the link below, then sign in:",
            )}
        </p>
        <p>
            <a href=verify_link>"Verify your address"</a>
        </p>
        <p>"If you didn't sign up, please ignore this email."</p>
        <p>"Best regards," <br /> {format!("The {APP_NAME} team")}</p>
    }
}

/// The reset link's mail. No name, as [`WelcomeMail`]: the account's
/// address may be one nobody verified.
#[component]
pub fn ForgotPasswordMail(reset_link: String) -> impl IntoView {
    view! {
        <p>"Hello,"</p>
        <p>"Forgot your password? No worries! You can reset it by clicking the link below:"</p>
        <p>
            <a href=reset_link>"Reset Your Password"</a>
        </p>
        <p>"If you didn't request a password reset, please ignore this email."</p>
        <p>"Best regards," <br /> {format!("The {APP_NAME} team")}</p>
    }
}

/// The code a sign-in's second step asks for (src/models/sign_ins.rs): six
/// digits, how long they last, and what to do if the sign-in wasn't yours.
#[component]
pub fn SignInCodeMail(code: String, minutes: i64) -> impl IntoView {
    view! {
        <p>"Your sign-in code:"</p>
        <p style="font-size: 1.5em; font-weight: bold; letter-spacing: 0.2em;">{code}</p>
        <p>{format!("It works for {minutes} minutes, on the page that asked for it.")}</p>
        <p>
            "If you didn't just sign in, someone has your password: change it on your account page."
        </p>
    }
}

/// Wrong sign-in codes in a row after a right password
/// (`AuthMailer::code_failures`): how many, in which browser, and what to do
/// if it wasn't the person.
#[component]
pub fn CodeFailuresMail(tries: i64, browser: String) -> impl IntoView {
    view! {
        <p>
            {format!(
                "{tries} wrong sign-in codes in a row were typed for your account, in {browser}. The password was right each time.",
            )}
        </p>
        <p>"If that wasn't you, someone has your password: change it on your account page."</p>
    }
}

/// Wrong passwords asked again in a signed-in browser
/// (`AuthMailer::password_failures`): how many, in which browser, and what
/// to do if it wasn't the person.
#[component]
pub fn PasswordFailuresMail(tries: i64, browser: String) -> impl IntoView {
    view! {
        <p>
            {format!(
                "{tries} wrong tries in a row were typed for your account, the last a password asked again in {browser}, which is signed in to it.",
            )}
        </p>
        <p>
            "If that wasn't you, sign out every other browser and change your password on your account page."
        </p>
    }
}

/// A new password on the account (`AuthMailer::password_changed`): in which
/// browser, and the way to another if it wasn't the person.
#[component]
pub fn PasswordChangedMail(browser: String, forgot_link: String) -> impl IntoView {
    view! {
        <p>
            {format!(
                "The password of your account was changed, in {browser}. Every other browser signed in to the account is signed out.",
            )}
        </p>
        <p>"If that wasn't you, choose a new password now:"</p>
        <p>
            <a href=forgot_link>"Choose a new password"</a>
        </p>
    }
}

#[component]
pub fn MagicLinkMail(login_link: String) -> impl IntoView {
    view! {
        <p>"Magic link example:"</p>
        <p>
            <a href=login_link>"Verify Your Account"</a>
        </p>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The password's mail names the browser and links to a new password.
    #[test]
    fn the_password_mail_links_to_a_new_one() {
        let html = document(view! {
            <PasswordChangedMail browser="Firefox on a Mac".to_string() forgot_link="https://example.com/forgot".to_string() />
        });
        assert!(html.contains("in Firefox on a Mac"), "{html}");
        assert!(
            html.contains("href=\"https://example.com/forgot\""),
            "{html}"
        );
    }

    #[test]
    fn mail_is_a_whole_document_with_the_link() {
        let html = document(view! {
            <WelcomeMail verify_link="https://example.com/api/auth/verify/t0k3n".to_string() />
        });
        assert!(
            html.starts_with("<!DOCTYPE html><html lang=\"en\">"),
            "{html}"
        );
        assert!(
            html.contains("href=\"https://example.com/api/auth/verify/t0k3n\""),
            "{html}"
        );
        assert!(html.contains("Hello,"), "{html}");
        assert!(html.trim_end().ends_with("</html>"), "{html}");
        // One text node per paragraph: no hydration markers in a mail.
        assert!(!html.contains("<!>"), "{html}");
    }

    /// A browser's name comes from its request, so it must arrive as text.
    #[test]
    fn a_visitors_text_is_escaped() {
        let browser = "<script>alert(1)</script> & \"x\"".to_string();
        let html = document(view! { <CodeFailuresMail tries=5 browser=browser /> });
        assert!(!html.contains("<script>"), "{html}");
        assert!(html.contains("&lt;script&gt;"), "{html}");
        assert!(html.contains("&amp;"), "{html}");
    }
}
