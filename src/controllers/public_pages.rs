//! The public pages, the ones a visitor can use without signing in and a
//! search should know: the one list `/llms.txt` and `/sitemap.xml` read,
//! each page naming itself as its canonical (tests/requests/home.rs). A
//! new public page gets its line here, or tests/requests/canaries.rs fails.

use crate::{
    controllers::{forgot, home, login, register},
    views::pages::{FORGOT_PASSWORD, SIGN_IN, SIGN_UP},
};

/// A public page: its path, its name (`views/pages.rs`), and what it is
/// for, in a few words.
pub struct PublicPage {
    pub path: &'static str,
    pub name: &'static str,
    pub about: &'static str,
}

/// Every public page, the home page first.
pub const PUBLIC_PAGES: [PublicPage; 4] = [
    PublicPage {
        path: home::PATH,
        name: "Home",
        about: "what the site is",
    },
    PublicPage {
        path: login::PATH,
        name: SIGN_IN,
        about: "sign in to your account",
    },
    PublicPage {
        path: register::PATH,
        name: SIGN_UP,
        about: "make an account",
    },
    PublicPage {
        path: forgot::PATH,
        name: FORGOT_PASSWORD,
        about: "get a link to choose a new one",
    },
];
