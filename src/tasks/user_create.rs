use loco_rs::{config::WorkerMode, prelude::*};

use crate::{
    controllers::{forgot, verify},
    hashing::Password,
    mailers::auth::AuthMailer,
    models::{
        _entities::users,
        roles::Role,
        users::{
            RESET_TOKEN_EXPIRATION_MIN, RegisterParams, name_or_email_problem, password_problem,
        },
    },
    secret, sql,
};

pub struct UserCreate;
#[async_trait]
impl Task for UserCreate {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "user:create".to_string(),
            detail: format!(
                "Create a new user with email and name, and an optional role (member or admin). Without a password (the first admin's way) it prints a one-time link to set one, valid {RESET_TOKEN_EXPIRATION_MIN} minutes, and sends no mail; with one, it sends the welcome email and sets up email verification.\nUsage:\ncargo run task user:create email:admin@example.com name:\"Jane Doe\" role:admin\ncargo run task user:create email:user@example.com name:\"John Doe\" password:\"securepassword\""
            ),
        }
    }
    async fn run(&self, app_context: &AppContext, vars: &task::Vars) -> Result<()> {
        for line in create(app_context, vars).await? {
            println!("{line}");
        }
        Ok(())
    }
}

/// The task's work: the account made from `vars`, and the lines it prints
/// ([`said`]), the one-time link among them: the row keeps only its token's
/// digest, so the printed line is the one place the token is.
///
/// # Errors
/// A value missing or refused, the address taken, or the database or the
/// mail failed.
pub async fn create(app_context: &AppContext, vars: &task::Vars) -> Result<Vec<String>> {
    let email = vars
        .cli_arg("email")
        .map_err(|_| Error::string("email is mandatory"))?;
    let name = vars
        .cli_arg("name")
        .map_err(|_| Error::string("name is mandatory"))?;
    // Optional: without it the account gets a password nobody is shown,
    // and the task prints a one-time link to set one, so no password is
    // typed on the command line, kept in its history (as an islands app
    // on this stack makes its first admin).
    let password = vars.cli_arg("password").ok().map(Password::from);
    // Optional: `role:admin` makes the first admin; a sign-up is a
    // member (src/models/roles.rs).
    let role = match vars.cli_arg("role") {
        Ok(word) => {
            Role::named(word).ok_or_else(|| Error::string(&format!("role:{word} is not a role")))?
        }
        Err(_) => Role::Member,
    };
    // The link's way is the first admin's alone: its mailed code checks
    // the mailbox at every sign-in, which a member's sign-in does not,
    // so a member keeps the welcome mail's check.
    if password.is_none() && role != Role::Admin {
        return Err(Error::string(
            "password is mandatory for a member; leave it out for role:admin alone",
        ));
    }
    // The same rules as the register route.
    if let Some(problem) = password
        .as_ref()
        .and_then(password_problem)
        .or_else(|| name_or_email_problem(name, email))
    {
        return Err(Error::string(&problem));
    }
    let typed = password.is_some();

    let register_params = RegisterParams {
        email: email.to_owned(),
        password: password.unwrap_or_else(|| Password::from(secret::fresh())),
        name: name.to_owned(),
    };

    // Create user with password using the same logic as register controller
    let res = users::Model::create_with_password(&app_context.db, &register_params).await;

    let user = match res {
        Ok(user) => {
            // The pid, never the address: the log is kept on the
            // server, and the address is personal data.
            tracing::info!(
                message = "User created successfully",
                user_pid = user.pid.to_string(),
                "user created via task"
            );
            user
        }
        Err(err) => {
            tracing::error!(message = err.to_string(), "could not create user via task");
            return Err(Error::string(&format!("Failed to create user. err: {err}")));
        }
    };

    let user_pid = user.pid.to_string();
    role.give(sql::pool(app_context), user.id)
        .await
        .map_err(|err| Error::string(&format!("Failed to give the role. err: {err}")))?;

    let (user, link) = if typed {
        (welcomed(app_context, user, &user_pid).await?, None)
    } else {
        let (user, token) = given_a_link(app_context, user, &user_pid).await?;
        (user, Some(token))
    };

    tracing::info!(
        message = "User creation task completed successfully",
        user_pid = user.pid.to_string(),
        "user creation task finished"
    );

    Ok(said(app_context, &user, role, link.as_deref()))
}

/// What the task prints once the account is made: who, its role (said, so
/// a mistyped role shows at once: since Loco 1.3 an argument without its
/// colon, `role admin`, reaches the task unread, and the user is a member),
/// and, made without a password, the one-time link to set one, its reset
/// `token` (the row keeps only its digest).
fn said(ctx: &AppContext, user: &users::Model, role: Role, token: Option<&str>) -> Vec<String> {
    let mut lines = vec![
        "✅ User created successfully!".to_string(),
        format!("   Email: {}", user.email),
        format!("   Name: {}", user.name),
        format!("   PID: {}", user.pid),
        format!("   Role: {}", role.as_str()),
    ];
    if let Some(token) = token {
        lines.push(format!(
            "   Set the password with this link, valid {RESET_TOKEN_EXPIRATION_MIN} minutes, once (a new one from {}):",
            forgot::PATH
        ));
        lines.push(format!("   {}", AuthMailer::reset_link(ctx, token)));
    }
    lines
}

/// The welcome mail and its verification, as the register route does, the
/// mail sent before the task's process ends: Loco's background mode would
/// queue it on a task the process ends before (loco-rs 1.3.1,
/// bgworker/mod.rs), so the account stayed unverified.
async fn welcomed(ctx: &AppContext, user: users::Model, user_pid: &str) -> Result<users::Model> {
    let (user, token) = user
        .into_active_model()
        .set_email_verification_sent(&ctx.db)
        .await
        .map_err(|err| {
            tracing::error!(
                message = err.to_string(),
                user_pid = user_pid,
                "could not set email verification"
            );
            Error::string("Failed to set email verification")
        })?;
    let mut now = ctx.clone();
    now.config.workers.mode = WorkerMode::ForegroundBlocking;
    AuthMailer::send_welcome(&now, &user, &token)
        .await
        .map_err(|err| {
            tracing::error!(
                message = err.to_string(),
                user_pid = user_pid,
                "could not send welcome email"
            );
            Error::string(&format!(
                "The account was made, but its welcome email failed ({err}): send it again from {}",
                verify::PATH
            ))
        })?;
    Ok(user)
}

/// The first admin's way: the address counted as verified (typed by the
/// maintainer on the server; an admin's mailed code checks the mailbox at
/// every sign-in), a reset token given for the printed link: the account
/// and the token. No mail.
async fn given_a_link(
    ctx: &AppContext,
    user: users::Model,
    user_pid: &str,
) -> Result<(users::Model, String)> {
    let user = user.into_active_model().verified(&ctx.db).await?;
    user.into_active_model()
        .set_forgot_password_sent(&ctx.db)
        .await
        .map_err(|err| {
            tracing::error!(
                message = err.to_string(),
                user_pid = user_pid,
                "could not give the link"
            );
            Error::string("Failed to give the link to set the password")
        })
}
