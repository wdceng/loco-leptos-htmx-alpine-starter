//! A refused form, tested one way: the refused field alone marked, focused
//! and pointing at its line, or nothing refused. As an islands app on this
//! stack tests it (2026-12-08); the markup is `ProblemLine` and the forms
//! in `src/views/`.

use std::collections::BTreeSet;

/// Each start tag in `body`, its text between `<` and `>`, a `>` inside
/// quotes kept.
fn start_tags(body: &str) -> impl Iterator<Item = &str> {
    body.split('<').skip(1).filter_map(|rest| {
        if rest.starts_with('/') || rest.starts_with('!') {
            return None;
        }
        let mut quoted = false;
        let end = rest.char_indices().find_map(|(at, c)| match c {
            '"' => {
                quoted = !quoted;
                None
            }
            '>' if !quoted => Some(at),
            _ => None,
        })?;
        Some(&rest[..end])
    })
}

/// The value of `tag`'s attribute `name` (`""` for a bare one), the name
/// whole: `aria-invalid` is not `x-bind:aria-invalid`.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    tag.match_indices(name).find_map(|(at, _)| {
        let before = tag[..at].chars().next_back()?;
        if !before.is_whitespace() {
            return None;
        }
        let after = &tag[at + name.len()..];
        match after.chars().next() {
            None | Some(' ' | '/') => Some(""),
            Some('=') => after[1..].strip_prefix('"')?.split('"').next(),
            Some(_) => None,
        }
    })
}

/// The ids of the fields `body` marks refused (`aria-invalid="true"`).
fn marked_refused(body: &str) -> BTreeSet<String> {
    start_tags(body)
        .filter(|tag| attribute(tag, "aria-invalid") == Some("true"))
        .filter_map(|tag| attribute(tag, "id").map(str::to_owned))
        .collect()
}

/// That `body` refuses the field `id` alone: marked, focused, pointing at
/// the alert `line`, which is there.
pub fn assert_field_refused(body: &str, id: &str, line: &str) {
    assert_eq!(
        marked_refused(body),
        BTreeSet::from([id.to_owned()]),
        "the fields marked refused: {body}"
    );
    let field = start_tags(body)
        .find(|tag| attribute(tag, "id") == Some(id))
        .unwrap_or_else(|| panic!("no field #{id}: {body}"));
    assert!(
        attribute(field, "autofocus").is_some(),
        "#{id} not focused: {field}"
    );
    assert!(
        attribute(field, "aria-describedby").is_some_and(|ids| ids.split(' ').any(|it| it == line)),
        "#{id} not described by #{line}: {field}"
    );
    let shown = start_tags(body)
        .find(|tag| attribute(tag, "id") == Some(line))
        .unwrap_or_else(|| panic!("no line #{line}: {body}"));
    assert_eq!(attribute(shown, "role"), Some("alert"), "#{line}: {shown}");
}

/// That `body` refuses nothing: no field marked, none pointing at a line,
/// no problem line.
pub fn assert_none_refused(body: &str) {
    assert!(
        marked_refused(body).is_empty(),
        "a field marked refused: {body}"
    );
    for tag in start_tags(body) {
        assert!(
            attribute(tag, "aria-describedby").is_none(),
            "a field pointing at a line: {tag}"
        );
        assert!(
            !attribute(tag, "id").is_some_and(|id| id.ends_with("-problem")),
            "a problem line: {tag}"
        );
    }
}

/// A page refusing `email`, `name` left alone.
const REFUSED_PAGE: &str = r#"<p id="sign-up-problem" role="alert" x-show="invalid">Invalid email</p><form x-data="{ a: 1 > 0 }"><input id="name" name="name" x-bind:aria-invalid="invalid"><input id="email" name="email" autofocus aria-invalid="true" aria-describedby="sign-up-problem" x-bind:aria-invalid="invalid"></form>"#;

#[test]
fn the_refusal_is_read_from_the_page() {
    assert_eq!(
        marked_refused(REFUSED_PAGE),
        BTreeSet::from(["email".to_owned()])
    );
    assert_field_refused(REFUSED_PAGE, "email", "sign-up-problem");
}

#[test]
#[should_panic(expected = "the fields marked refused")]
fn another_field_refused_fails() {
    assert_field_refused(REFUSED_PAGE, "name", "sign-up-problem");
}

#[test]
#[should_panic(expected = "not focused")]
fn a_refused_field_without_the_focus_fails() {
    assert_field_refused(
        &REFUSED_PAGE.replace(" autofocus", ""),
        "email",
        "sign-up-problem",
    );
}

#[test]
#[should_panic(expected = "no line")]
fn a_refused_field_without_its_line_fails() {
    let without = REFUSED_PAGE.replace(r#"<p id="sign-up-problem""#, r#"<p id="gone""#);
    assert_field_refused(&without, "email", "sign-up-problem");
}

#[test]
#[should_panic(expected = "a field marked refused")]
fn a_refusing_page_is_not_one_refusing_nothing() {
    assert_none_refused(REFUSED_PAGE);
}

#[test]
fn a_page_refusing_nothing_passes() {
    assert_none_refused(
        r#"<form><input id="email" name="email" x-bind:aria-invalid="invalid"></form>"#,
    );
}
