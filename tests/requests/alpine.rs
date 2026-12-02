//! Alpine's expressions as the browser's Alpine reads them: every Alpine
//! attribute on the site's pages, read from the pages as the server renders
//! them (an expression built with `format!` or from a constant included),
//! and handed to Alpine's own CSP parser in Node (tests/js/alpine.mjs,
//! `@alpinejs/csp` at the vendored version), so an expression the CSP build
//! refuses fails here, not first in a browser when a test clicks it. As an
//! islands app on this stack checks its own.

use std::{
    io::Write,
    process::{Command, Stdio},
};

use app::{app::App, models::roles::Role, sql};
use loco_rs::{TestServer, app::AppContext, testing::prelude::*};
use serial_test::serial;

use super::prepare_data::{PASSWORD, WantsPage, session_cookie, sign_in, user};

/// Every kind of page with Alpine on it, `(path, body)`: the public pages,
/// a reset's and a verification's with their token, the account page
/// signed in, and an admin's code step.
async fn pages_with_alpine(request: &TestServer, ctx: &AppContext) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    for path in [
        "/",
        "/login",
        "/register",
        "/forgot",
        "/reset?token=a-token",
        "/verify",
        "/verify?token=a-token",
    ] {
        let res = request.get(path).wants_page().await;
        assert_eq!(res.status_code(), 200, "{path}");
        pages.push((path.to_string(), res.text()));
    }
    user(ctx, "member@example.com", true).await;
    let cookie = session_cookie(request, "member@example.com", "Firefox").await;
    let res = request
        .get("/account")
        .wants_page()
        .add_header("cookie", cookie)
        .await;
    assert_eq!(res.status_code(), 200, "/account");
    pages.push(("/account".to_string(), res.text()));
    let admin = user(ctx, "admin@example.com", true).await;
    Role::Admin
        .give(sql::pool(ctx), admin.id)
        .await
        .expect("given");
    let res = request
        .post("/login")
        .form(&sign_in("admin@example.com", PASSWORD))
        .await;
    assert_eq!(res.status_code(), 303, "the password step");
    let set = res.header("set-cookie");
    let signin = set
        .to_str()
        .expect("a cookie")
        .split(';')
        .next()
        .expect("the pair")
        .to_string();
    let res = request
        .get("/login/code")
        .wants_page()
        .add_header("cookie", signin)
        .await;
    assert_eq!(res.status_code(), 200, "/login/code");
    pages.push(("/login/code".to_string(), res.text()));
    pages
}

/// Every start tag's text in `body`, from its name to its `>`.
fn start_tags(body: &str) -> impl Iterator<Item = &str> {
    body.split('<')
        .skip(1)
        .map(|tag| tag.split('>').next().unwrap_or_default())
}

/// `value` as the browser reads it, its character references turned back
/// into the characters the server escaped.
fn unescaped(value: &str) -> String {
    value
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Every attribute of a tag's text, `(name, value)`, the value as the
/// browser reads it, empty where it has none; double-quoted as the server
/// writes them, single-quoted or bare read too.
fn attributes(tag: &str) -> Vec<(&str, String)> {
    let mut found = Vec::new();
    let mut rest = tag
        .split_once(char::is_whitespace)
        .map_or("", |(_, attributes)| attributes);
    while let Some(at) = rest.find(|c: char| !c.is_whitespace() && c != '/') {
        rest = &rest[at..];
        let end = rest
            .find(|c: char| c == '=' || c.is_whitespace())
            .unwrap_or(rest.len());
        let name = &rest[..end];
        rest = &rest[end..];
        let value = match rest.strip_prefix('=') {
            Some(after) => {
                let (value, after) = match after.chars().next() {
                    Some(quote @ ('"' | '\'')) => {
                        after[1..].split_once(quote).unwrap_or((&after[1..], ""))
                    }
                    _ => after.split_once(char::is_whitespace).unwrap_or((after, "")),
                };
                rest = after;
                value
            }
            None => "",
        };
        if !name.is_empty() {
            found.push((name, unescaped(value)));
        }
    }
    found
}

/// Every Alpine attribute in `body`'s start tags, `(name, value)`: `x-…`,
/// and the shorthands `@…` and `:…`.
fn alpine_attributes(body: &str) -> Vec<(String, String)> {
    start_tags(body)
        .flat_map(attributes)
        .filter(|(name, _)| {
            name.starts_with("x-") || name.starts_with('@') || name.starts_with(':')
        })
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// Alpine's own parser's answer on `attributes`, `(checked, failed)`.
fn parsed_by_alpine(attributes: &serde_json::Value) -> (u64, Vec<serde_json::Value>) {
    let mut node = Command::new("node")
        .arg("tests/js/alpine.mjs")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("node on the path (docs/prerequisites.md)");
    // Written beside the reading: a node that stops at once (no `npm ci`)
    // says why on its error output, where a write alone met a broken pipe.
    let mut input = node.stdin.take().expect("node's input");
    let attributes = attributes.to_string();
    let writing = std::thread::spawn(move || input.write_all(attributes.as_bytes()));
    let out = node.wait_with_output().expect("node's answer");
    let _ = writing.join();
    assert!(
        out.status.success() && !out.stdout.is_empty(),
        "tests/js/alpine.mjs failed; `npm ci` after a change of package-lock.json:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let answer: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("tests/js/alpine.mjs's JSON");
    let checked = answer["checked"].as_u64().expect("the answer's count");
    let failed = answer["failed"]
        .as_array()
        .cloned()
        .expect("the answer's failed list");
    (checked, failed)
}

/// Every view file's Alpine attribute values written in its source as
/// `x-…="…"`, `(file, values)`; a file whose every value is built is left
/// out, its page found by its other attributes.
fn written_in_the_views() -> Vec<(String, Vec<String>)> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    let mut folders = vec![src];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    let mut written = Vec::new();
    for path in files {
        let source = std::fs::read_to_string(&path).expect("a source file");
        let values: Vec<String> = source
            .split(" x-")
            .skip(1)
            .filter_map(|rest| {
                let (name, after) = rest.split_once("=\"")?;
                if name.contains(char::is_whitespace) {
                    return None;
                }
                Some(after.split('"').next()?.to_owned())
            })
            .filter(|value| !value.is_empty())
            .collect();
        if !values.is_empty() {
            written.push((path.display().to_string(), values));
        }
    }
    written
}

#[tokio::test]
#[serial]
async fn every_alpine_expression_is_one_the_csp_build_reads() {
    request::<App, _, _>(|request, ctx| async move {
        let pages = pages_with_alpine(&request, &ctx).await;
        let attributes: Vec<serde_json::Value> = pages
            .iter()
            .flat_map(|(page, body)| {
                alpine_attributes(body).into_iter().map(move |(name, value)| {
                    serde_json::json!({ "page": page, "name": name, "value": value })
                })
            })
            .collect();
        let (checked, failed) = parsed_by_alpine(&attributes.clone().into());
        assert!(checked > 20, "only {checked} Alpine attributes found");
        assert!(
            failed.is_empty(),
            "Alpine's CSP build refuses these:\n{}",
            failed
                .iter()
                .map(serde_json::Value::to_string)
                .collect::<Vec<_>>()
                .join("\n")
        );
        // Every view file that writes an Alpine attribute's value in its
        // source has at least one of them rendered here, so a page with
        // Alpine on it is not left out of the list.
        let rendered: Vec<String> = attributes
            .iter()
            .filter_map(|attribute| attribute["value"].as_str().map(str::to_owned))
            .collect();
        let missed: Vec<String> = written_in_the_views()
            .into_iter()
            .filter(|(_, written)| !written.iter().any(|value| rendered.contains(value)))
            .map(|(file, written)| format!("{file}: {written:?}"))
            .collect();
        assert!(
            missed.is_empty(),
            "views whose Alpine no page here renders; add their page to \
             `pages_with_alpine`:\n{}",
            missed.join("\n")
        );
    })
    .await;
}

/// The parser is the browser's: `@alpinejs/csp` in package.json at the
/// version of the vendored file the pages load, so an upgrade of the one
/// moves the other.
#[test]
fn the_parser_is_the_vendored_alpines() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let package: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("package.json")).expect("package.json"),
    )
    .expect("package.json's JSON");
    let parser = package["devDependencies"]["@alpinejs/csp"]
        .as_str()
        .expect("@alpinejs/csp in devDependencies");
    let vendored: Vec<String> = std::fs::read_dir(root.join("public/vendor"))
        .expect("public/vendor")
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            Some(
                name.strip_prefix("alpinejs-csp-")?
                    .strip_suffix(".min.js")?
                    .to_owned(),
            )
        })
        .collect();
    assert_eq!(
        vendored,
        [parser],
        "public/vendor's Alpine and package.json's"
    );
}

/// A refused expression is said with its page and why: the check is no
/// check if it passes everything.
#[test]
fn a_refused_expression_is_said() {
    let (checked, failed) = parsed_by_alpine(&serde_json::json!([
        { "page": "/", "name": "x-on:click", "value": "open = " },
        { "page": "/", "name": "x-show", "value": "open" },
    ]));
    assert_eq!(checked, 2);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0]["value"], "open = ");
}
