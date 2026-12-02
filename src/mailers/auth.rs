// auth mailer
//
// Loco's starter rendered these mails from Tera templates. Here the HTML part
// is a Leptos component (views/mail.rs), checked at compile time and escaped
// by Leptos; the subject and the text part are plain `format!`. Loco's
// `Mailer::mail` sends the finished parts, the same way `mail_template` does
// after rendering.

use leptos::{prelude::IntoView, view};
use loco_rs::prelude::*;

use crate::{
    app::stored,
    models::users,
    settings::Settings,
    views::{
        layout::{APP_NAME, absolute},
        mail::{
            self, CodeFailuresMail, ForgotPasswordMail, MagicLinkMail, PasswordChangedMail,
            SignInCodeMail, WelcomeMail,
        },
    },
};

#[allow(clippy::module_name_repetitions)]
pub struct AuthMailer {}
impl Mailer for AuthMailer {}
impl AuthMailer {
    /// The sender, `settings.mail.from`. Without it Loco would send as
    /// `System <system@example.com>`, which most SMTP services refuse.
    fn sender(ctx: &AppContext) -> Result<String> {
        Ok(stored::<Settings>(ctx)?.mail.from)
    }

    /// `path` as a mail's link: on `server.host` as configured, not Loco's
    /// `full_url()`, which appends the bind port. Behind a reverse proxy
    /// that port is not the public one; locally the host in the config
    /// carries the port itself.
    fn link(ctx: &AppContext, path: &str) -> String {
        absolute(&ctx.config.server.host, path)
    }

    /// One mail to `user`, from `settings.mail.from`.
    async fn send(
        ctx: &AppContext,
        user: &users::Model,
        subject: String,
        text: String,
        body: impl IntoView + 'static,
    ) -> Result<()> {
        Self::mail(
            ctx,
            &mailer::Email {
                from: Some(Self::sender(ctx)?),
                to: user.email.clone(),
                subject,
                text,
                html: mail::document(body),
                ..Default::default()
            },
        )
        .await
    }

    /// Sending welcome email the the given user
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn send_welcome(ctx: &AppContext, user: &users::Model) -> Result<()> {
        let token = user
            .email_verification_token
            .as_deref()
            .ok_or_else(|| Error::string("the user has no email verification token"))?;
        // A page whose button verifies, not Loco's API route: a scanner
        // that opens the link verifies nothing there (controllers/verify.rs).
        let link = Self::link(
            ctx,
            &format!("{}?token={token}", crate::controllers::verify::PATH),
        );
        Self::send(
            ctx,
            user,
            // Never the name: whoever registers types it, the mail goes to
            // any address they give, and a subject is what an inbox shows.
            format!("Welcome to {APP_NAME}"),
            format!(
                "Welcome {}, you can now log in.\nVerify your account with the link below:\n\n{link}\n\nIf you didn't sign up, please ignore this email.\n",
                user.name
            ),
            view! { <WelcomeMail name=user.name.clone() verify_link=link.clone() /> },
        )
        .await
    }

    /// The one-time link to `user`'s reset page, with the token
    /// `set_forgot_password_sent` gave: the forgot mail's, and the first
    /// admin's the command line prints (tasks/user_create.rs). A query, not
    /// Loco's `#token`: the reset page is server-rendered and can't read
    /// what follows `#` (controllers/reset.rs).
    ///
    /// # Errors
    /// The user has no reset token.
    pub fn reset_link(ctx: &AppContext, user: &users::Model) -> Result<String> {
        let token = user
            .reset_token
            .as_deref()
            .ok_or_else(|| Error::string("the user has no reset token"))?;
        Ok(Self::link(
            ctx,
            &format!("{}?token={token}", crate::controllers::reset::PATH),
        ))
    }

    /// Sending forgot password email
    ///
    /// # Errors
    ///
    /// When email sending is failed
    pub async fn forgot_password(ctx: &AppContext, user: &users::Model) -> Result<()> {
        let link = Self::reset_link(ctx, user)?;
        Self::send(
            ctx,
            user,
            "Your reset password link".to_string(),
            format!("Reset your password with this link:\n\n{link}\n"),
            view! { <ForgotPasswordMail name=user.name.clone() reset_link=link.clone() /> },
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
