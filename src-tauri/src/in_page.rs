//! The scripts the app runs in the site's page: each a function in a `.js`
//! file of its own (`src-tauri/in-page/`), linted, type-checked and
//! unit-tested as the site's hand-written JS is (`npm run lint`), read in
//! here alone and handed to Android's activity at every page load, never a
//! string in the Kotlin. As an islands app on this stack runs its own. The
//! iPhone runs none.

use std::sync::LazyLock;

/// A script the app runs in the page, by the function its file declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Script {
    ThemeColor,
    Bars,
    BoldText,
}

impl Script {
    /// Every script, as handed to the phones.
    pub(crate) const ALL: [Self; 3] = [Self::ThemeColor, Self::Bars, Self::BoldText];

    /// The function its file declares, the name the phones call it by.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::ThemeColor => "themeColor",
            Self::Bars => "bars",
            Self::BoldText => "boldText",
        }
    }

    /// Its file.
    const fn file(self) -> &'static str {
        match self {
            Self::ThemeColor => include_str!("../in-page/theme-color.js"),
            Self::Bars => include_str!("../in-page/bars.js"),
            Self::BoldText => include_str!("../in-page/bold-text.js"),
        }
    }

    /// The script as an expression whose value is its function, the file's
    /// function kept out of the page's globals: a phone appends its
    /// arguments in parentheses, JSON's.
    pub(crate) fn callable(self) -> String {
        format!("(() => {{\n{}\nreturn {};\n}})()", self.file(), self.name())
    }
}

/// Every script, `{ name: callable }`, as JSON's text: Android's activity
/// handed it at every page load, built once.
pub(crate) static EVERY: LazyLock<String> = LazyLock::new(|| {
    serde_json::Value::Object(
        Script::ALL
            .iter()
            .map(|script| (script.name().to_owned(), script.callable().into()))
            .collect(),
    )
    .to_string()
});

#[cfg(test)]
mod tests {
    use super::{EVERY, Script};

    /// Each file declares the function it is named for here, once, and says
    /// it is called from outside.
    #[test]
    fn each_file_declares_its_function() {
        for script in Script::ALL {
            let (name, file) = (script.name(), script.file());
            assert_eq!(
                file.matches(&format!("function {name}(")).count(),
                1,
                "{name}'s file"
            );
            assert!(
                file.contains(&format!("/* exported {name} */")),
                "{name}'s file does not say it is called from outside"
            );
        }
    }

    /// A script wraps its file, so its function stays out of the page's
    /// globals; the phones get every script by its name.
    #[test]
    fn a_script_wraps_its_file_and_the_phones_get_every_one() {
        let color = Script::ThemeColor.callable();
        assert!(color.starts_with("(() => {\n"), "{color}");
        assert!(color.ends_with("\nreturn themeColor;\n})()"), "{color}");
        let every: serde_json::Value = serde_json::from_str(&EVERY).expect("JSON");
        assert_eq!(
            every.as_object().map(serde_json::Map::len),
            Some(Script::ALL.len())
        );
        assert_eq!(
            every.get("themeColor").and_then(serde_json::Value::as_str),
            Some(color.as_str())
        );
    }

    /// Every `.js` file in the folder is read in here, none left aside.
    #[test]
    fn every_file_in_the_folder_is_read_in() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/in-page");
        let files: Vec<String> = std::fs::read_dir(folder)
            .expect("src-tauri/in-page")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.ends_with(".js"))
            .collect();
        let source = include_str!("in_page.rs");
        for file in &files {
            assert!(
                source.contains(&format!("include_str!(\"../in-page/{file}\")")),
                "{file} is not read in"
            );
        }
        assert_eq!(files.len(), Script::ALL.len(), "{files:?}");
    }

    /// Every name the activity calls a script by is a script's, and every
    /// script is called: a name mistyped in the Kotlin fails here, where on
    /// the phone it ran nothing.
    #[test]
    fn the_phones_call_every_script_by_its_name() {
        let called: Vec<String> =
            include_str!("../gen/android/app/src/main/java/com/example/app/MainActivity.kt")
                .split("inPage(\"")
                .skip(1)
                .filter_map(|rest| rest.split_once('"').map(|(name, _)| name.to_owned()))
                .collect();
        let known: Vec<&str> = Script::ALL.iter().map(|script| script.name()).collect();
        for name in &called {
            assert!(known.contains(&name.as_str()), "no script is called {name}");
        }
        for name in known {
            assert!(
                called.iter().any(|called| called == name),
                "{name} is called by no phone"
            );
        }
    }
}
