//! The iOS app lanes' own commands, Appium's beside WebDriver's: its
//! contexts, the app's webview, where the page's scripts run, and the
//! native side, the system's (the home screen, the app in front), and its
//! `mobile:` commands. The one place the harness speaks to Appium; the app
//! sent home, woken and asked what is in front through them in
//! e2e/src/device_ios.rs. As an islands app on this stack drives its own.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use serde_json::Value;
use thirtyfour::common::command::{Command, ExtensionCommand};
use thirtyfour::prelude::*;

use crate::Page;

/// The native side's context, the system's and the app's own views.
const NATIVE: &str = "NATIVE_APP";

/// The start of a webview's context's name, `WEBVIEW_<id>`.
const WEBVIEW: &str = "WEBVIEW";

/// How long the app's webview may take to come after a start: a cold
/// start's, the app's own and then its page's.
const WEBVIEW_WITHIN: Duration = Duration::from_secs(30);

/// Appium's contexts, an endpoint of its own beside WebDriver's: the list,
/// or one switched to.
#[derive(Debug)]
enum Contexts {
    List,
    Switch(String),
}

impl ExtensionCommand for Contexts {
    fn parameters_json(&self) -> Option<Value> {
        match self {
            Self::List => None,
            Self::Switch(name) => Some(serde_json::json!({ "name": name })),
        }
    }

    fn method(&self) -> http::Method {
        match self {
            Self::List => http::Method::GET,
            Self::Switch(_) => http::Method::POST,
        }
    }

    fn endpoint(&self) -> Arc<str> {
        match self {
            Self::List => Arc::from("/contexts"),
            Self::Switch(_) => Arc::from("/context"),
        }
    }
}

/// Appium's settings, its endpoint beside WebDriver's: WebDriverAgent's
/// switches for the rest of the session, until set again.
#[derive(Debug)]
struct Settings(Value);

impl ExtensionCommand for Settings {
    fn parameters_json(&self) -> Option<Value> {
        Some(serde_json::json!({ "settings": self.0 }))
    }

    fn method(&self) -> http::Method {
        http::Method::POST
    }

    fn endpoint(&self) -> Arc<str> {
        Arc::from("/appium/settings")
    }
}

/// A context as Appium lists it (`fullContextList`): its name and, for a
/// webview, the page it shows and the app it is in.
#[derive(Debug)]
struct Listed {
    id: String,
    url: Option<String>,
    bundle: Option<String>,
}

impl Listed {
    /// Whether it is a webview of the app `app`, showing an address that
    /// starts with `address` where one is asked for. Safari's webview is
    /// listed too once the app has handed it a link.
    fn is_the_apps(&self, app: &str, address: Option<&str>) -> bool {
        self.id.starts_with(WEBVIEW)
            && self.bundle.as_deref().is_none_or(|bundle| bundle == app)
            && address.is_none_or(|address| {
                self.url
                    .as_deref()
                    .is_some_and(|url| url.starts_with(address))
            })
    }
}

impl Page {
    /// The contexts the app has now: the native side, and its webview once
    /// it is there, with its page's address.
    async fn contexts(&self) -> WebDriverResult<Vec<Listed>> {
        let listed: Vec<Value> = self
            .driver
            .handle()
            .cmd(Command::ExtensionCommand(Box::new(Contexts::List)))
            .await?
            .value()?;
        Ok(listed
            .iter()
            .filter_map(|context| {
                Some(Listed {
                    id: context["id"].as_str()?.to_owned(),
                    url: context["url"].as_str().map(str::to_owned),
                    bundle: context["bundleId"].as_str().map(str::to_owned),
                })
            })
            .collect())
    }

    /// The session's commands sent to the context `name` from now on.
    async fn context(&self, name: &str) -> WebDriverResult<()> {
        self.driver
            .handle()
            .cmd(Command::ExtensionCommand(Box::new(Contexts::Switch(
                name.to_owned(),
            ))))
            .await
            .map(drop)
    }

    /// The native side, where the home screen and the app in front are.
    pub(crate) async fn to_native(&self) -> WebDriverResult<()> {
        self.context(NATIVE).await
    }

    /// The app's webview, its newest once one is there, within
    /// [`WEBVIEW_WITHIN`]: a cold start's comes a moment after the app.
    pub(crate) async fn to_webview(&self) -> WebDriverResult<()> {
        self.to_webview_showing(None).await
    }

    /// The app's webview once it shows the site's `path`, within
    /// [`WEBVIEW_WITHIN`], as Appium lists its page: switched to only then.
    /// The start page's hand-over moves the webview to a new Web Inspector
    /// target, and a session switched to it before waits on the old one,
    /// its next script hanging (as an islands app on this stack found).
    pub(crate) async fn to_webview_on(&self, path: &str) -> WebDriverResult<()> {
        self.to_webview_showing(Some(&self.url(path))).await
    }

    /// The app's own webview, the newest listed, showing `address` where
    /// one is asked for.
    async fn to_webview_showing(&self, address: Option<&str>) -> WebDriverResult<()> {
        let app = crate::app_package();
        let started = Instant::now();
        loop {
            if let Some(webview) = self
                .contexts()
                .await?
                .into_iter()
                .rfind(|context| context.is_the_apps(&app, address))
            {
                return self.context(&webview.id).await;
            }
            if started.elapsed() >= WEBVIEW_WITHIN {
                return Err(WebDriverError::Timeout(format!(
                    "the app's webview not on {} within {WEBVIEW_WITHIN:?}",
                    address.unwrap_or("a page")
                )));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    /// Appium's `mobile: <command>` with `args`, its answer (the XCUITest
    /// driver's execute methods: `pressButton`, `activateApp`,
    /// `activeAppInfo`, `queryAppState`…), in either context.
    pub(crate) async fn mobile(&self, command: &str, args: Value) -> WebDriverResult<Value> {
        let answer = self
            .driver
            .execute(format!("mobile: {command}"), vec![args])
            .await?;
        Ok(answer.json().clone())
    }

    /// `ask` with WebDriverAgent's accessibility deadline at 5 s, off again
    /// after: each snapshot `ask` takes waits at most that long for the app
    /// in front to be idle (`accessibilityDeadline`, off by default and
    /// unbounded). An app still launching held "which app is in front" past
    /// the request's limit in an islands app on this stack. Around that one
    /// question alone: for the whole session it would cut every native
    /// lookup of a busy app short.
    pub(crate) async fn within_a_deadline<T>(
        &self,
        ask: impl AsyncFnOnce() -> WebDriverResult<T>,
    ) -> WebDriverResult<T> {
        self.deadline(5.0).await?;
        let answered = ask().await;
        let back = self.deadline(0.0).await;
        let answered = answered?;
        back.map(|()| answered)
    }

    /// WebDriverAgent's `accessibilityDeadline` set to `seconds`, 0 off.
    async fn deadline(&self, seconds: f64) -> WebDriverResult<()> {
        self.driver
            .handle()
            .cmd(Command::ExtensionCommand(Box::new(Settings(
                serde_json::json!({ "accessibilityDeadline": seconds }),
            ))))
            .await
            .map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::Listed;

    /// The app's own webview alone, on the page asked for: never Safari's,
    /// nor the native side.
    #[test]
    fn the_apps_webview_is_its_own_on_the_page_asked_for() {
        let listed = |id: &str, url: Option<&str>, bundle: Option<&str>| Listed {
            id: id.to_owned(),
            url: url.map(str::to_owned),
            bundle: bundle.map(str::to_owned),
        };
        let app = "com.example.app";
        let site = "http://localhost:5182/";
        let start = listed("WEBVIEW_1", Some("tauri://localhost/"), Some(app));
        let home = listed("WEBVIEW_2", Some(site), Some(app));
        let safari = listed(
            "WEBVIEW_3",
            Some("https://example.com/"),
            Some("com.apple.mobilesafari"),
        );
        let native = listed("NATIVE_APP", None, None);
        assert!(start.is_the_apps(app, None));
        assert!(!start.is_the_apps(app, Some(site)));
        assert!(home.is_the_apps(app, Some(site)));
        assert!(!safari.is_the_apps(app, None));
        assert!(!native.is_the_apps(app, None));
    }
}
