//! The iOS app's side outside the page (the `app-ios-27` and `app-ipad-27`
//! lanes): the app woken, what iOS shows in front, the lane's
//! site paused, all through Appium (e2e/src/appium.rs) and the Mac. The
//! session starts the app itself (`forceAppLaunch`, e2e/src/browser.rs), so
//! a plain start needs nothing more. The dispatch by platform is
//! e2e/src/device.rs's. As an islands app on this stack drives its own.

use std::process::Command;

use serde_json::json;
use thirtyfour::prelude::{WebDriverError, WebDriverResult};

use crate::{Page, app_package};

/// The session on the app's webview before the test: on the site once the
/// start page has handed over (`on_the_site`), or on the start page itself
/// for a test that starts the app with the site paused. Attached during
/// the hand-over, the session waits on the start page's target, its next
/// script hanging (as an islands app on this stack found).
pub(crate) async fn attached(page: &Page, on_the_site: bool) -> WebDriverResult<()> {
    if on_the_site {
        page.to_webview_on("/").await
    } else {
        page.to_webview().await
    }
}

/// The app, in the background, brought to the front as its icon does, the
/// session back on its webview.
pub(crate) async fn wake(page: &Page) -> WebDriverResult<()> {
    page.to_native().await?;
    page.mobile("activateApp", json!({ "bundleId": app_package() }))
        .await?;
    page.to_webview().await
}

/// The app iOS shows in front, by its bundle id: SpringBoard's on the home
/// screen. Asked within a deadline ([`Page::within_a_deadline`]): an app
/// still launching answers late, its bundle id there all the same.
pub(crate) async fn on_top(page: &Page) -> WebDriverResult<String> {
    let active = page
        .within_a_deadline(async || page.mobile("activeAppInfo", json!({})).await)
        .await?;
    Ok(active["bundleId"].as_str().unwrap_or_default().to_owned())
}

/// A finger's tap at `x`, `y` on the screen, in points, on the native side,
/// so the webview takes it as a person's; the session left there.
pub(crate) async fn tap_at(page: &Page, x: f64, y: f64) -> WebDriverResult<()> {
    use thirtyfour::common::command::{Actions, Command as Driven};
    page.to_native().await?;
    let tap = json!([{
        "type": "pointer",
        "id": "finger",
        "parameters": { "pointerType": "touch" },
        "actions": [
            { "type": "pointerMove", "duration": 0, "origin": "viewport", "x": x.round(), "y": y.round() },
            { "type": "pointerDown", "button": 0 },
            { "type": "pause", "duration": 50 },
            { "type": "pointerUp", "button": 0 },
        ],
    }]);
    page.driver
        .handle()
        .cmd(Driven::PerformActions(Actions::from(tap)))
        .await
        .map(drop)
}

/// The page's button `label` tapped as a finger does, found on the native
/// side by its label: the start page leaves the safe area's margins (no
/// `viewport-fit=cover`), so its points are not the screen's. The session
/// left on the native side.
pub(crate) async fn tap_button(page: &Page, label: &str) -> WebDriverResult<()> {
    page.to_native().await?;
    let button = thirtyfour::By::XPath(format!("//XCUIElementTypeButton[@label={label:?}]"));
    page.driver.find(button).await?.click().await
}

/// The lane's site back from [`SitePaused`] before its guard is dropped,
/// the session on the native side after: no script is sent into the start
/// page's hand-over, and [`Page::app_arrives`] switches to the site's page.
pub(crate) async fn online(page: &Page) -> WebDriverResult<()> {
    site_resumed(&page.dir).map_err(WebDriverError::FatalError)?;
    page.to_native().await
}

/// The lane's own site paused as a server down is (`kill -STOP` on its
/// process, whose id e2e/lib/site.sh writes in the lane's `server.pid`):
/// the Simulator shares the Mac's network, so nothing cuts the app off
/// alone. Resumed when dropped, whatever the test did; the next session
/// resumes it too ([`site_resumed`]).
pub(crate) struct SitePaused {
    pid: String,
}

impl SitePaused {
    /// The site of the lane's folder `dir` paused.
    pub(crate) fn start(dir: &str) -> Result<Self, String> {
        let pid = server_pid(dir)?;
        signal(&pid, "-STOP")?;
        Ok(Self { pid })
    }
}

impl Drop for SitePaused {
    fn drop(&mut self) {
        // Said, never silent: a site left paused fails every later test.
        if let Err(why) = signal(&self.pid, "-CONT") {
            eprintln!("the site not resumed: {why}");
        }
    }
}

/// The lane's site resumed, should a test that paused it have been ended
/// before its guard was dropped; nothing changes where it runs.
pub(crate) fn site_resumed(dir: &str) -> Result<(), String> {
    signal(&server_pid(dir)?, "-CONT")
}

/// The lane's site's process id, from the lane's folder `dir`.
fn server_pid(dir: &str) -> Result<String, String> {
    let pid = std::fs::read_to_string(format!("{dir}/server.pid"))
        .map_err(|e| format!("{dir}/server.pid: {e}"))?;
    let pid = pid.trim().to_owned();
    if pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{dir}/server.pid holds no process id: {pid:?}"));
    }
    Ok(pid)
}

/// `kill <signal> <pid>`, its refusal the error.
fn signal(pid: &str, signal: &str) -> Result<(), String> {
    let out = Command::new("kill")
        .args([signal, pid])
        .output()
        .map_err(|e| format!("kill {signal} {pid}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "kill {signal} {pid}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::server_pid;

    /// The site's process id read from the lane's folder, and nothing but
    /// a number taken, so no `kill` goes to a word.
    #[test]
    fn the_sites_pid_is_a_number_from_the_lanes_folder() {
        let dir = std::env::temp_dir().join(format!("e2e-pid-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let path = dir.to_string_lossy().into_owned();
        assert!(server_pid(&path).is_err(), "no file, no pid");
        std::fs::write(dir.join("server.pid"), "4321\n").expect("the pid written");
        assert_eq!(server_pid(&path), Ok("4321".to_owned()));
        std::fs::write(dir.join("server.pid"), "-1").expect("the pid written");
        assert!(server_pid(&path).is_err(), "a flag is no pid");
        std::fs::remove_dir_all(&dir).expect("the scratch folder removed");
    }
}
