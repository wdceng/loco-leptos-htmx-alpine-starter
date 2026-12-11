// auth mailer
//
// Loco's starter rendered these mails from Tera templates. Here the HTML part
// is a Leptos component (views/mail.rs), checked at compile time and escaped
// by Leptos; the subject and the text part are plain `format!`. `send_now`
// sends the finished parts through Loco's sender, after the answer in a task
// a stop waits for (`after::answer_first`) where the workers run in the
// background.

use std::{future::Future, time::Duration};

use leptos::{prelude::IntoView, view};
use loco_rs::{config::WorkerMode, prelude::*};

use crate::{
    after,
    app::stored_with,
    models::users,
    settings::Settings,
    views::{
        layout::{APP_NAME, absolute},
        mail::{
            self, CodeFailuresMail, ForgotPasswordMail, MagicLinkMail, PasswordChangedMail,
            PasswordFailuresMail, SignInCodeMail, WelcomeMail,
        },
    },
};

/// How long one mail may take to send: SMTP's own limit is a minute
/// (lettre's), the request's 15 s (`timeout_request`), and a stop waits
/// 15 s (`after::WITHIN`). As an islands app on this stack limits it.
/// Public for the order of the timeouts (tests/config.rs).
pub const SEND_LIMIT: Duration = Duration::from_secs(5);

/// `send` within [`SEND_LIMIT`], a mail that takes longer counted as not
/// sent, its sending dropped.
///
/// # Errors
/// `send`'s own, or the limit passed.
async fn within(send: impl Future<Output = Result<()>>) -> Result<()> {
    cut_after(SEND_LIMIT, send).await
}

/// `send` within `limit`, dropped once it passes.
async fn cut_after(limit: Duration, send: impl Future<Output = Result<()>>) -> Result<()> {
    tokio::time::timeout(limit, send)
        .await
        .map_err(|_| Error::Message(format!("mail not sent within {limit:?}")))?
}

/// `email` sent through the configured sender, its failure told by its kind
/// and code alone: the SMTP server's answer in lettre's text can name the
/// recipient. Not Loco's `deliver_now`, which logs that text itself.
async fn send_now(ctx: &AppContext, email: &mailer::Email) -> Result<()> {
    let Some(sender) = &ctx.mailer else {
        return Err(Error::Message("no mail sender configured".to_string()));
    };
    sender.mail(email).await.map_err(scrubbed)
}

/// A send's error with no address in it ([`send_now`]).
fn scrubbed(e: Error) -> Error {
    match e {
        Error::Smtp(e) => {
            let kind = if e.is_permanent() {
                "permanent"
            } else if e.is_transient() {
                "transient"
            } else if e.is_timeout() {
                "timeout"
            } else {
                "connection"
            };
            let code = e
                .status()
                .map_or_else(|| "none".to_string(), |c| c.to_string());
            Error::Message(format!("smtp: {kind}, code {code}"))
        }
        Error::EmailSender(_) => Error::Message("the mail could not be built".to_string()),
        other => other,
    }
}

pub struct AuthMailer {}
impl Mailer for AuthMailer {}
impl AuthMailer {
    /// The sender, `settings.mail.from`. Without it Loco would send as
    /// `System <system@example.com>`, which most SMTP services refuse.
    fn sender(ctx: &AppContext) -> Result<String> {
        stored_with(ctx, |settings: &Settings| settings.mail.from.clone())
    }

    /// `path` as a mail's link: on `server.host` as configured, not Loco's
    /// `full_url()`, which appends the bind port. Behind a reverse proxy
    /// that port is not the public one; locally the host in the config
    /// carries the port itself.
    fn link(ctx: &AppContext, path: &str) -> String {
        absolute(&ctx.config.server.host, path)
    }

    /// One mail to `user`, from `settings.mail.from`, sent within
    /// [`SEND_LIMIT`]. Where the workers run in the background (every
    /// deployed config), after the answer in a task a stop waits for
    /// (src/after.rs), a failure logged; in the foreground (the tests, the
    /// `user:create` task), awaited, a failure the caller's; with a queue,
    /// on Loco's queue.
    async fn send(
        ctx: &AppContext,
        user: &users::Model,
        subject: String,
        text: String,
        body: impl IntoView + 'static,
    ) -> Result<()> {
        let email = mailer::Email {
            from: Some(Self::sender(ctx)?),
            to: user.email.clone(),
            subject,
            text,
            html: mail::document(body),
            ..Default::default()
        };
        if matches!(ctx.config.workers.mode, WorkerMode::BackgroundQueue) {
            return Self::mail(ctx, &email).await;
        }
        let owned = ctx.clone();
        after::answer_first(ctx, "auth mailer: a mail was not sent", async move {
            within(send_now(&owned, &email)).await
        })
        .await
    }

    /// Sending welcome email the the given user, with the verification
    /// `token` `set_email_verification_sent` gave (the row keeps only its
    /// digest).
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn send_welcome(ctx: &AppContext, user: &users::Model, token: &str) -> Result<()> {
        // A page whose button verifies, not Loco's API route: a scanner
        // that opens the link verifies nothing there (controllers/verify.rs).
        let link = Self::link(
            ctx,
            &format!("{}?token={token}", crate::controllers::verify::PATH),
        );
        Self::send(
            ctx,
            user,
            // Never the name: whoever registers types it, and the mail goes
            // to any address they give.
            format!("Welcome to {APP_NAME}"),
            format!(
                "Welcome. Verify your address with the link below, then sign in:\n\n{link}\n\nIf you didn't sign up, please ignore this email.\n"
            ),
            view! { <WelcomeMail verify_link=link.clone() /> },
        )
        .await
    }

    /// The one-time link to the reset page, with the `token`
    /// `set_forgot_password_sent` gave (the row keeps only its digest): the
    /// forgot mail's, and the first admin's the command line prints
    /// (tasks/user_create.rs). A query, not Loco's `#token`: the reset page
    /// is server-rendered and can't read what follows `#`
    /// (controllers/reset.rs).
    #[must_use]
    pub fn reset_link(ctx: &AppContext, token: &str) -> String {
        Self::link(
            ctx,
            &format!("{}?token={token}", crate::controllers::reset::PATH),
        )
    }

    /// Sending forgot password email, with the reset `token`
    /// ([`Self::reset_link`]).
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn forgot_password(ctx: &AppContext, user: &users::Model, token: &str) -> Result<()> {
        let link = Self::reset_link(ctx, token);
        Self::send(
            ctx,
            user,
            "Your reset password link".to_string(),
            format!("Reset your password with this link:\n\n{link}\n"),
            view! { <ForgotPasswordMail reset_link=link.clone() /> },
        )
        .await
    }

    /// The code a sign-in's second step asks for (src/models/sign_ins.rs).
    /// Its subject says nothing but what it is: never the code, which an
    /// inbox would show on a locked screen.
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn sign_in_code(ctx: &AppContext, user: &users::Model, code: &str) -> Result<()> {
        let minutes = crate::models::sign_ins::CODE_MINUTES;
        Self::send(
            ctx,
            user,
            format!("Your sign-in code for {APP_NAME}"),
            format!(
                "Your sign-in code: {code}\n\nIt works for {minutes} minutes, on the page that asked for it.\n\nIf you didn't just sign in, someone has your password: change it on your account page.\n"
            ),
            view! { <SignInCodeMail code=code.to_string() minutes=minutes /> },
        )
        .await
    }

    /// The person told that `tries` wrong sign-in codes were typed for
    /// their account in a row, in `browser` (`label_of`), after a right
    /// password each time: someone may have it (controllers/login.rs, at
    /// `auth_events::FREE_TRIES`).
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn code_failures(
        ctx: &AppContext,
        user: &users::Model,
        tries: i64,
        browser: &str,
    ) -> Result<()> {
        Self::send(
            ctx,
            user,
            format!("Wrong sign-in codes on your {APP_NAME} account"),
            format!(
                "{tries} wrong sign-in codes in a row were typed for your account, in {browser}. The password was right each time.\n\nIf that wasn't you, someone has your password: change it on your account page.\n"
            ),
            view! { <CodeFailuresMail tries=tries browser=browser.to_string() /> },
        )
        .await
    }

    /// The person told that `tries` wrong passwords and codes in a row were
    /// typed for their account, the last a password asked again in a
    /// browser signed in to it, `browser` (`label_of`): someone may have a
    /// session of theirs (controllers/signed.rs, at
    /// `auth_events::FREE_TRIES`).
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn password_failures(
        ctx: &AppContext,
        user: &users::Model,
        tries: i64,
        browser: &str,
    ) -> Result<()> {
        Self::send(
            ctx,
            user,
            format!("Wrong passwords on your {APP_NAME} account"),
            format!(
                "{tries} wrong tries in a row were typed for your account, the last a password asked again in {browser}, which is signed in to it.\n\nIf that wasn't you, sign out every other browser and change your password on your account page.\n"
            ),
            view! { <PasswordFailuresMail tries=tries browser=browser.to_string() /> },
        )
        .await
    }

    /// The person told their password changed, in `browser` (`label_of`),
    /// on the account page or through the reset link, with the way to a new
    /// one: a change nobody asked for is someone else's (OWASP ASVS 4.0.3,
    /// 2.2.3).
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn password_changed(
        ctx: &AppContext,
        user: &users::Model,
        browser: &str,
    ) -> Result<()> {
        let link = Self::link(ctx, crate::controllers::forgot::PATH);
        Self::send(
            ctx,
            user,
            format!("Your {APP_NAME} password was changed"),
            format!(
                "The password of your account was changed, in {browser}. Every other browser signed in to the account is signed out.\n\nIf that wasn't you, choose a new password now:\n\n{link}\n"
            ),
            view! { <PasswordChangedMail browser=browser.to_string() forgot_link=link.clone() /> },
        )
        .await
    }

    /// Sends a magic link authentication email to the user.
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn send_magic_link(ctx: &AppContext, user: &users::Model) -> Result<()> {
        let token = user
            .magic_link_token
            .as_deref()
            .ok_or_else(|| Error::string("the user has no magic link token"))?;
        let link = Self::link(ctx, &format!("/api/auth/magic-link/{token}"));
        Self::send(
            ctx,
            user,
            "Magic link example".to_string(),
            format!("Magic link with this link:\n{link}\n"),
            view! { <MagicLinkMail login_link=link.clone() /> },
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_mail_that_takes_too_long_is_cut() {
        let cut = cut_after(Duration::from_millis(10), std::future::pending()).await;
        assert!(cut.is_err_and(|e| e.to_string().contains("not sent within 10ms")));
    }

    #[tokio::test]
    async fn a_mail_in_time_keeps_its_own_answer() {
        assert!(cut_after(SEND_LIMIT, async { Ok(()) }).await.is_ok());
        let refused = cut_after(SEND_LIMIT, async { Err(Error::string("refused")) }).await;
        assert!(refused.is_err_and(|e| e.to_string() == "refused"));
    }
}
