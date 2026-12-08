//! The page a signed-out visitor was sent away from, kept for the sign-in
//! to lead back to, as an islands app on this stack does it.
//!
//! Kept off the address, never a `next=` (OWASP's Unvalidated Redirects
//! cheat sheet; Laravel's `intended` keeps it off the address too): a
//! cookie the server sets, of the site's own shape (src/cookies.rs), plain
//! and unsigned, so checked again as it is read; set only where a page load of a
//! signed-in person's page is refused (`Signed`, controllers/signed.rs),
//! holding the path and its query alone, [`MINUTES`] at most, spent by the
//! sign-in that uses it and taken away at a sign-out. Read back only as
//! the site's own path ([`is_own`]). Every page here is open to every
//! role, so no role is checked; an app with a staff side checks it.

use axum::http::HeaderMap;
use data_encoding::BASE64URL_NOPAD;

use crate::{cookies, models::sign_ins::CODE_MINUTES};

/// The cookie's name.
pub const COOKIE: &str = "return";

/// How long the page waits for its sign-in: the password, an admin's code
/// from a mailbox, which lasts [`CODE_MINUTES`], and a margin.
pub const MINUTES: i64 = CODE_MINUTES + 5;

/// The longest path kept: a page's address with its query; a longer one is
/// not kept, the sign-in leading home.
const LONGEST: usize = 512;

/// Whether `path` is the site's own and short enough to keep: one slash,
/// never two (another host), no backslash (which a browser reads as a
/// slash), nothing but visible ASCII, at most [`LONGEST`].
fn is_own(path: &str) -> bool {
    path.len() <= LONGEST
        && path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && path.bytes().all(|byte| byte.is_ascii_graphic())
}

/// The `Set-Cookie` value keeping `path`, encoded, so a query's `;` or `,`
/// never ends the cookie; none for a path that is not the site's own or is
/// longer than [`LONGEST`].
#[must_use]
pub fn cookie(path: &str, secure: bool) -> Option<String> {
    is_own(path).then(|| {
        let value = BASE64URL_NOPAD.encode(path.as_bytes());
        cookies::set_cookie(COOKIE, &value, MINUTES * 60, secure)
    })
}

/// The `Set-Cookie` value taking the cookie away.
#[must_use]
pub fn cookie_deleted(secure: bool) -> String {
    cookies::set_cookie(COOKIE, "", 0, secure)
}

/// Whether `headers` carry the cookie at all, a path to lead to or not:
/// what the sign-in takes away.
#[must_use]
pub fn carried(headers: &HeaderMap) -> bool {
    cookies::value(headers, COOKIE).is_some()
}

/// The page the cookie in `headers` keeps, checked again as it is read: the
/// site's own path, decoded. None otherwise, the sign-in then leading home.
#[must_use]
pub fn kept(headers: &HeaderMap) -> Option<String> {
    let value = cookies::value(headers, COOKIE)?;
    let path = String::from_utf8(BASE64URL_NOPAD.decode(value.as_bytes()).ok()?).ok()?;
    is_own(&path).then_some(path)
}

#[cfg(test)]
mod tests {
    use axum::http::{HeaderMap, HeaderValue, header::COOKIE as COOKIE_HEADER};

    use super::*;

    /// A request carrying the cookie `set` would set.
    fn carrying(set: &str) -> HeaderMap {
        let pair = set.split(';').next().expect("a pair");
        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE_HEADER,
            HeaderValue::from_str(pair).expect("a header"),
        );
        headers
    }

    #[test]
    fn a_page_and_its_query_come_back_as_they_were_kept() {
        let path = "/account?back=list&status=open,ready;x";
        let set = cookie(path, false).expect("kept");
        assert!(set.contains("Max-Age=900"), "{set}");
        assert!(
            set.contains("HttpOnly") && set.contains("SameSite=Lax"),
            "{set}"
        );
        assert_eq!(kept(&carrying(&set)).as_deref(), Some(path));
        assert!(carried(&carrying(&set)));
    }

    #[test]
    fn only_the_sites_own_short_path_is_kept() {
        for path in [
            "https://evil.example/x",
            "//evil.example/x",
            "/\\evil.example",
            "/a b",
            "/a\tb",
            "",
        ] {
            assert!(cookie(path, false).is_none(), "{path:?}");
        }
        let long = format!("/{}", "a".repeat(LONGEST));
        assert!(cookie(&long, false).is_none());
        assert!(cookie("/account", false).is_some());
    }

    #[test]
    fn a_planted_value_leads_nowhere_else() {
        for planted in ["//evil.example", "https://evil.example", "/\\evil"] {
            let value = BASE64URL_NOPAD.encode(planted.as_bytes());
            let headers = carrying(&format!("{COOKIE}={value}"));
            assert_eq!(kept(&headers), None, "{planted}");
            assert!(carried(&headers));
        }
        let headers = carrying(&format!("{COOKIE}=not-base64!"));
        assert_eq!(kept(&headers), None);
    }

    #[test]
    fn the_cookie_taken_away_is_empty_at_once() {
        let set = cookie_deleted(true);
        assert!(set.starts_with("__Host-return=;"), "{set}");
        assert!(set.contains("Max-Age=0") && set.contains("Secure"), "{set}");
    }
}
