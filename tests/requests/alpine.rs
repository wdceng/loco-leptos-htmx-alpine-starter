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

use app::app::App;
use loco_rs::testing::prelude::*;
use serial_test::serial;

use super::prepare_data::every_page;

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
    request::<App, _, _>(|_request, ctx| async move {
        let pages = every_page(&ctx).await;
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
             `every_page` (prepare_data.rs):\n{}",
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
    // Byte for byte, not by name alone: the file the pages load is the
    // package's build the check runs (as an islands app on this stack
    // checks it, 2026-12-09).
    let file = |path: &str| {
        std::fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}; `npm ci`"))
    };
    assert!(
        file(&format!("public/vendor/alpinejs-csp-{parser}.min.js"))
            == file("node_modules/@alpinejs/csp/dist/cdn.min.js"),
        "public/vendor's Alpine is not @alpinejs/csp's build, byte for byte"
    );
}

/// The reader finds Alpine's attributes, unescaped, and nothing else, past
/// a bare value and a single-quoted one.
#[test]
fn alpines_attributes_are_read_from_a_page() {
    let page = r#"<div x-data="{ open: false }" class="a" tabindex=0><button x-on:click="open = !open &amp;&amp; ready" hidden>x</button><a href='/' :class="{ &quot;on&quot;: open }" @keydown.escape="open = false"></a></div>"#;
    assert_eq!(
        alpine_attributes(page),
        [
            ("x-data".to_owned(), "{ open: false }".to_owned()),
            ("x-on:click".to_owned(), "open = !open && ready".to_owned()),
            (":class".to_owned(), "{ \"on\": open }".to_owned()),
            ("@keydown.escape".to_owned(), "open = false".to_owned()),
        ]
    );
}

/// Alpine's parser refuses what its CSP build cannot run and reads the
/// rest, each refusal said with its page: the check is no check if it
/// passes everything.
#[test]
fn alpines_parser_refuses_what_the_csp_build_cannot_run() {
    let attributes = serde_json::json!([
        { "page": "read", "name": "x-on:click", "value": "open = !open" },
        { "page": "unfinished", "name": "x-on:click", "value": "open = " },
        { "page": "two statements", "name": "x-show", "value": "a; b" },
        { "page": "an arrow", "name": "x-on:click", "value": "() => open" },
        { "page": "a mangled escape", "name": "x-text", "value": "'\\x41'" },
        { "page": "read", "name": "x-text", "value": "'\\\\b'" },
        { "page": "x-html", "name": "x-html", "value": "words" },
        { "page": "read", "name": "x-ref", "value": "field" },
        { "page": "read", "name": "x-model", "value": "words" },
        { "page": "a model that is no place", "name": "x-model", "value": "a + b" },
        { "page": "read", "name": "x-for", "value": "(post, at) in posts" },
        { "page": "read", "name": "@click", "value": "open = true" },
        { "page": "read", "name": ":class", "value": "{ on: open }" },
        { "page": "read", "name": "x-transition:enter", "value": "duration-200 ease-out" },
    ]);
    let (checked, failed) = parsed_by_alpine(&attributes);
    assert_eq!(checked, 14);
    let pages: Vec<&str> = failed
        .iter()
        .filter_map(|failure| failure["page"].as_str())
        .collect();
    assert_eq!(
        pages,
        [
            "unfinished",
            "two statements",
            "an arrow",
            "a mangled escape",
            "x-html",
            "a model that is no place"
        ]
    );
}
