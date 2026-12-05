//! Each page's name, said as its title and its heading, and as a link to
//! it where one names it. A button's words stay the button's.

/// The sign-in (views/login.rs).
pub const SIGN_IN: &str = "Sign in";

/// The sign-in's code step (views/login.rs).
pub const SIGN_IN_CODE: &str = "Your sign-in code";

/// The sign-in page to someone signed in already (views/login.rs).
pub const SIGNED_IN: &str = "You're signed in";

/// The reset link's form (views/reset.rs).
pub const NEW_PASSWORD: &str = "Choose a new password";

/// `/verify` without a token: the welcome mail sent again
/// (views/verify.rs).
pub const RESEND_WELCOME: &str = "Send the welcome mail again";

/// After a deletion (views/account.rs).
pub const ACCOUNT_DELETED: &str = "Your account is deleted";

/// Signing up (views/register.rs).
pub const SIGN_UP: &str = "Sign up";

/// The forgotten password's form (views/forgot.rs), and the sign-in's link
/// to it.
pub const FORGOT_PASSWORD: &str = "Forgot your password?";

/// The page the welcome mail's link opens (views/verify.rs).
pub const VERIFY_EMAIL: &str = "Verify your email";

/// The account page (views/account.rs), and the signed-in page's link to
/// it.
pub const ACCOUNT: &str = "Your account";

/// The page not found (views/not_found.rs).
pub const NOT_FOUND: &str = "Page not found";

/// What the page not found says, its lead and its description alike.
pub const NOT_FOUND_SAYS: &str = "The page you asked for does not exist or has moved.";

/// The 429 page (views/too_many_requests.rs).
pub const TOO_MANY_REQUESTS: &str = "Too many requests";

/// The template's parts, for the browser tests (views/parts.rs).
pub const PARTS: &str = "Parts";
