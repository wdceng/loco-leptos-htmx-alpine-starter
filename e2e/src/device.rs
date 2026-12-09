//! The apps' side outside the page, one call for either app: the Android
//! app started afresh for a test, what Android shows on top, its Back key,
//! all through adb, as `src-tauri/links.sh` taps; the iOS app's through
//! Appium (e2e/src/device_ios.rs), each call here sent there by platform.
//! As an islands app on this stack drives its own.

use std::{
    process::Command,
    time::{Duration, Instant},
};

use thirtyfour::prelude::{WebDriverError, WebDriverResult};

use crate::{
    Page,
    device_ios::{self, SitePaused},
    session::Run,
};

/// The app's id, Android's package and the iOS bundle id, the same one
/// (`E2E_APP`, `e2e/run.sh`, from `src-tauri/tauri.conf.json`): what
/// [`Page::on_top`] names while the app is in front.
#[must_use]
pub fn app_package() -> String {
    std::env::var("E2E_APP").unwrap_or_default()
}

/// Before the test's session: Android's app started afresh, the session
/// then attaching to it; the iOS app starts with its session, the lane's
/// site resumed first should a test have left it paused.
pub(crate) async fn before_session(run: &Run) -> Result<(), String> {
    if run.browser.is_ios_app() {
        device_ios::site_resumed(&run.dir)
    } else {
        launch(run).await
    }
}

/// The app's way to the site cut for a test that starts it offline, put
/// back when dropped: Android's airplane mode and its `adb reverse`
/// ([`Offline`]); the iOS app's site paused ([`SitePaused`]), as a
/// Simulator shares the Mac's network. Each guard held for its drop alone.
pub(crate) enum CutOff {
    Android { _guard: Offline },
    Ios { _guard: SitePaused },
}

/// Before an offline test's session: the app's way to the site cut, then
/// Android's app started; the iOS app starts with its session.
pub(crate) async fn before_offline_session(run: &Run) -> Result<CutOff, String> {
    if run.browser.is_ios_app() {
        let paused = SitePaused::start(&run.dir)?;
        return Ok(CutOff::Ios { _guard: paused });
    }
    let offline = Offline::start(run)?;
    launch(run).await?;
    Ok(CutOff::Android { _guard: offline })
}

/// Once the session is open, before the test: the iOS app's session on its
/// webview, on the site (`on_the_site`) or on the start page
/// ([`device_ios::attached`]); Android's is on its webview already.
pub(crate) async fn attached(page: &Page, on_the_site: bool) -> WebDriverResult<()> {
    if page.browser.is_ios_app() {
        device_ios::attached(page, on_the_site).await
    } else {
        Ok(())
    }
}

/// The lane's adb (`E2E_ADB`).
fn adb_tool() -> String {
    std::env::var("E2E_ADB").unwrap_or_else(|_| "adb".to_owned())
}

/// `adb -s <device> <args>`'s output, or why it failed. Blocking: called
/// off the async threads, or before a test starts and after it ends
/// ([`Offline`]).
fn adb(tool: &str, device: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(tool)
        .args(["-s", device])
        .args(args)
        .output()
        .map_err(|e| format!("adb {}: {e}", args.join(" ")))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "adb {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// The app stopped and started from its launcher's activity, as a person
/// opens it, then waited for until its webview takes a driver: its process
/// up and its webview's debugging socket open
/// (`webview_devtools_remote_<pid>`, which the driver attaches through),
/// within 30 seconds.
pub(crate) async fn launch(run: &Run) -> Result<(), String> {
    let (tool, device, app) = (adb_tool(), run.device.clone(), app_package());
    tokio::task::spawn_blocking(move || {
        adb(&tool, &device, &["shell", "am", "force-stop", &app])?;
        let activity = format!("{app}/.MainActivity");
        adb(
            &tool,
            &device,
            &["shell", "am", "start", "-W", "-n", &activity],
        )?;
        let started = Instant::now();
        loop {
            let pid = adb(&tool, &device, &["shell", "pidof", &app]).unwrap_or_default();
            let pid = pid.split_whitespace().next().unwrap_or_default().to_owned();
            if !pid.is_empty() {
                let sockets = adb(&tool, &device, &["shell", "cat", "/proc/net/unix"])?;
                if sockets.contains(&format!("webview_devtools_remote_{pid}")) {
                    return Ok(());
                }
            }
            if started.elapsed() >= Duration::from_secs(30) {
                return Err(format!("{app}'s webview not up within 30 s"));
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The `adb reverse` rule of the lane's site at `base`
/// (`http://localhost:5180`): its port, `tcp:5180`.
fn site_rule(base: &str) -> String {
    let port = base
        .trim_end_matches('/')
        .rsplit(':')
        .next()
        .unwrap_or_default();
    format!("tcp:{port}")
}

/// The adb arguments of airplane mode on or off.
fn airplane_args(on: bool) -> [&'static str; 5] {
    let mode = if on { "enable" } else { "disable" };
    ["shell", "cmd", "connectivity", "airplane-mode", mode]
}

/// The lane's device cut off from the site for a test that starts the app
/// offline: airplane mode on and the site's `adb reverse` taken away, which
/// airplane mode leaves up. Both are put back when it is dropped, whatever
/// the test did or how it ended.
pub(crate) struct Offline {
    tool: String,
    device: String,
    rule: String,
}

impl Offline {
    /// The device cut off, blocking: called before the app starts.
    pub(crate) fn start(run: &Run) -> Result<Self, String> {
        let offline = Self {
            tool: adb_tool(),
            device: run.device.clone(),
            rule: site_rule(&run.base),
        };
        adb(&offline.tool, &offline.device, &airplane_args(true))?;
        adb(
            &offline.tool,
            &offline.device,
            &["reverse", "--remove", &offline.rule],
        )?;
        Ok(offline)
    }
}

impl Drop for Offline {
    fn drop(&mut self) {
        let (tool, device) = (&self.tool, &self.device);
        // Said, never silent: a device left cut off fails every later test.
        if let Err(why) = adb(tool, device, &["reverse", &self.rule, &self.rule]) {
            eprintln!("offline: the site's rule not put back: {why}");
        }
        if let Err(why) = adb(tool, device, &airplane_args(false)) {
            eprintln!("offline: airplane mode not turned off: {why}");
        }
    }
}

/// Addresses the app hands to nobody, a page's move to each staying in
/// place: another app's intent, a file, a share (as an islands app on this
/// stack tries them).
const NOWHERE: [&str; 3] = [
    "intent://example.com/#Intent;scheme=https;package=com.android.chrome;end",
    "file:///etc/hosts",
    "smb://example.com/share",
];

/// The pages' addresses in a debugging socket's `/json` list, one space
/// between; empty where the list is no list.
fn listed_addresses(listed: &serde_json::Value) -> String {
    listed
        .as_array()
        .map(|pages| {
            pages
                .iter()
                .filter_map(|page| page["url"].as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

/// Whether one of the addresses `shown` is `page`, whatever its query.
fn shows(shown: &str, page: &str) -> bool {
    shown.split(' ').any(|address| {
        address
            .strip_prefix(page)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('?'))
    })
}

/// Android's crash buffer's lines of the app's own process ending: a
/// `FATAL EXCEPTION` or a native crash naming its package.
fn crashes_of(log: &str, app: &str) -> Vec<String> {
    log.lines()
        .filter(|line| line.contains(app))
        .map(str::to_owned)
        .collect()
}

impl Page {
    /// `args` to adb on the lane's device, off the async threads.
    async fn on_device(&self, args: &[&str]) -> WebDriverResult<String> {
        let (tool, device) = (adb_tool(), self.device.clone());
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        tokio::task::spawn_blocking(move || {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            adb(&tool, &device, &args)
        })
        .await
        .map_err(|e| WebDriverError::RequestFailed(e.to_string()))?
        .map_err(WebDriverError::RequestFailed)
    }

    /// The lane's site reached from the device, or cut off: its port's
    /// `adb reverse` (`e2e/run.sh`) put back or taken away. It rides on
    /// adb, not the device's network, so airplane mode leaves it up.
    pub async fn site_forwarded(&self, on: bool) -> WebDriverResult<()> {
        let rule = site_rule(&self.url(""));
        let args: Vec<&str> = if on {
            vec!["reverse", &rule, &rule]
        } else {
            vec!["reverse", "--remove", &rule]
        };
        self.on_device(&args).await.map(drop)
    }

    /// The device's airplane mode on or off: no network for the app, adb
    /// still reaching the device.
    pub async fn airplane(&self, on: bool) -> WebDriverResult<()> {
        self.on_device(&airplane_args(on)).await.map(drop)
    }

    /// The device's scheme switched to the night's (`night`) or the day's,
    /// as the system's schedule does while the app runs.
    pub async fn night(&self, night: bool) -> WebDriverResult<()> {
        let mode = if night { "yes" } else { "no" };
        self.on_device(&["shell", "cmd", "uimode", "night", mode])
            .await
            .map(drop)
    }

    /// The display's size set to the density `dpi`, as Settings' display
    /// size sets it, which remakes the app's activity; Android's own with
    /// none.
    pub async fn display_size(&self, dpi: Option<&str>) -> WebDriverResult<()> {
        self.on_device(&["shell", "wm", "density", dpi.unwrap_or("reset")])
            .await
            .map(drop)
    }

    /// The system's font scale set to `scale`, as Settings' font size sets
    /// it ("1.0" Android's own).
    pub async fn font_scale(&self, scale: &str) -> WebDriverResult<()> {
        self.on_device(&["shell", "settings", "put", "system", "font_scale", scale])
            .await
            .map(drop)
    }

    /// Bold text on or off, as Settings sets it (`font_weight_adjustment`:
    /// 300 bold, 0 Android's own).
    pub async fn bold_text(&self, on: bool) -> WebDriverResult<()> {
        let added = if on { "300" } else { "0" };
        self.on_device(&[
            "shell",
            "settings",
            "put",
            "secure",
            "font_weight_adjustment",
            added,
        ])
        .await
        .map(drop)
    }

    /// Android's auto-rotation as found, "0", "1" or "null" where never
    /// set, for [`Page::turned`] to put back.
    pub async fn auto_rotation(&self) -> WebDriverResult<String> {
        let said = self
            .on_device(&[
                "shell",
                "settings",
                "get",
                "system",
                "accelerometer_rotation",
            ])
            .await?;
        Ok(said.trim().to_owned())
    }

    /// The screen turned a quarter (`sideways`), auto-rotation off, as a
    /// person holds the phone with the rotation locked; or upright again,
    /// auto-rotation back as it was found (`auto`, [`Page::auto_rotation`]).
    pub async fn turned(&self, sideways: bool, auto: &str) -> WebDriverResult<()> {
        let rotation = if sideways { "1" } else { "0" };
        let put = |name: &'static str, value: String| async move {
            self.on_device(&["shell", "settings", "put", "system", name, &value])
                .await
                .map(drop)
        };
        put("accelerometer_rotation", "0".to_owned()).await?;
        put("user_rotation", rotation.to_owned()).await?;
        match (sideways, auto) {
            (true, _) => Ok(()),
            (false, "null") => self
                .on_device(&[
                    "shell",
                    "settings",
                    "delete",
                    "system",
                    "accelerometer_rotation",
                ])
                .await
                .map(drop),
            (false, auto) => put("accelerometer_rotation", auto.to_owned()).await,
        }
    }

    /// Android's crash buffer emptied, so [`Page::app_crashes`] reads the
    /// test's own.
    pub async fn clear_crashes(&self) -> WebDriverResult<()> {
        self.on_device(&["logcat", "-b", "crash", "-c"])
            .await
            .map(drop)
    }

    /// The app's crashes in Android's crash buffer since it was emptied.
    pub async fn app_crashes(&self) -> WebDriverResult<Vec<String>> {
        let log = self.on_device(&["logcat", "-b", "crash", "-d"]).await?;
        Ok(crashes_of(&log, &app_package()))
    }

    /// The page's renderer crashed (DevTools' `Page.crash`) leaves the app
    /// on its page, started again (src-tauri's `RenderGuard`, MainActivity's
    /// `survived`): its process gone within 20 s, the home page in the app
    /// within a minute, and no crash of the app's own in Android's buffer.
    pub async fn app_survives_its_renderers_crash(&self) -> WebDriverResult<()> {
        self.app_arrives("/").await?;
        let pid = self
            .app_pid()
            .await?
            .ok_or_else(|| WebDriverError::FatalError("the app runs no process".to_owned()))?;
        self.clear_crashes().await?;
        // The renderer ends under the command, which gets no answer.
        let _ = self
            .driver_devtools("Page.crash", serde_json::json!({}))
            .await;
        let started = Instant::now();
        while self.app_pid().await?.as_deref() == Some(pid.as_str()) {
            if started.elapsed() > Duration::from_secs(20) {
                return Err(WebDriverError::FatalError(format!(
                    "the app's process {pid} still there 20 s after its renderer's crash"
                )));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        let back = self.app_started_again().await;
        let crashed = self.app_crashes().await?;
        match (back, crashed.is_empty()) {
            (Ok(()), true) => Ok(()),
            (Err(e), true) => Err(e),
            (_, false) => Err(WebDriverError::FatalError(format!(
                "the app's process {pid} crashed with its renderer:\n{}",
                crashed.join("\n")
            ))),
        }
    }

    /// The app started again by itself, its home page shown within a
    /// minute, read from its new webview's debugging socket: the driver's
    /// page went with the old process.
    async fn app_started_again(&self) -> WebDriverResult<()> {
        let home = self.url("/");
        let started = Instant::now();
        loop {
            let shown = self.webview_addresses().await?;
            if shows(&shown, &home) {
                return Ok(());
            }
            if started.elapsed() > Duration::from_secs(60) {
                return Err(WebDriverError::FatalError(format!(
                    "the app not on its home page a minute after its renderer's crash, its webview on {shown:?}"
                )));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    /// The app's webview's pages' addresses, one space between, from its
    /// process's debugging socket (`webview_devtools_remote_<pid>`, open in
    /// a debug build) forwarded for one read; empty while it runs none.
    async fn webview_addresses(&self) -> WebDriverResult<String> {
        let Some(pid) = self.app_pid().await? else {
            return Ok(String::new());
        };
        let socket = format!("localabstract:webview_devtools_remote_{pid}");
        let port = self.on_device(&["forward", "tcp:0", &socket]).await?;
        let port = port.trim();
        let listed = reqwest::get(format!("http://127.0.0.1:{port}/json")).await;
        let _ = self
            .on_device(&["forward", "--remove", &format!("tcp:{port}")])
            .await;
        let listed: serde_json::Value = match listed {
            Ok(answer) => answer.json().await.unwrap_or_default(),
            Err(_) => return Ok(String::new()),
        };
        Ok(listed_addresses(&listed))
    }

    /// The page sent to a scheme the app hands to nobody stays where it
    /// was (src-tauri/src/lib.rs, `destination`): each of [`NOWHERE`] by the
    /// page's own move, the app in front three seconds on, on the home page
    /// as it was, no other app opened. Both apps' test.
    pub async fn app_opens_no_other_scheme(&self) -> WebDriverResult<()> {
        self.app_arrives("/").await?;
        self.mark().await?;
        for url in NOWHERE {
            self.app_follows_out(&format!("location.href = {url:?}"))
                .await?;
            tokio::time::sleep(Duration::from_secs(3)).await;
            self.app_still_home(&format!("the page sent to {url}"))
                .await?;
        }
        Ok(())
    }

    /// The app in front within 10 s, on the home page marked before
    /// ([`Page::mark`]), or the error says where it is, after `after`.
    async fn app_still_home(&self, after: &str) -> WebDriverResult<()> {
        let app = app_package();
        self.until_on_top("the app", |top| top == app, Duration::from_secs(10))
            .await
            .map_err(|e| WebDriverError::FatalError(format!("{after}: {e}")))?;
        let at = self
            .eval("return [location.origin + location.pathname, window.__e2eMark === true]")
            .await?;
        if at != serde_json::json!([self.url("/"), true]) {
            return Err(WebDriverError::FatalError(format!(
                "{after}: the page at {at}, wanted the home page as it was"
            )));
        }
        Ok(())
    }

    /// The start page's "Try again" (src-tauri/offline/start.js), the app
    /// started with no way to the site ([`crate::browse_app_offline`]): its
    /// message up and kept through the quiet tries for 12 s, never
    /// "Connecting…" between; on Android the network back with the site
    /// still cut, the message then "not reachable"; the site put back and
    /// the button tapped, the site's home page after. A quiet try, every
    /// 5 s, may open it first, so the tap is proven to break nothing, not to
    /// open the site alone (as an islands app on this stack, 2026-12-09).
    pub async fn app_start_page_tries_again_on_its_button(&self) -> WebDriverResult<()> {
        self.until_within(
            "the start page's message",
            "const problem = document.getElementById('problem');
             return !!problem && !problem.hidden",
            Duration::from_secs(30),
        )
        .await?;
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(12) {
            let kept = self
                .eval(
                    "return !document.getElementById('problem').hidden
                        && document.getElementById('connecting').hidden",
                )
                .await?;
            if kept != serde_json::Value::Bool(true) {
                return Err(WebDriverError::FatalError(format!(
                    "the message not kept through the quiet tries, {:.0?} after it",
                    started.elapsed()
                )));
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        if self.browser.is_ios_app() {
            device_ios::site_resumed(&self.dir).map_err(WebDriverError::FatalError)?;
        } else {
            // The network back fires `online`, a check against the cut site.
            self.airplane(false).await?;
            self.until_within(
                "the start page saying the site isn't reachable",
                "return !document.getElementById('problem').hidden
                    && document.getElementById('problem-title').textContent
                        === \"The site isn't reachable right now\"",
                Duration::from_secs(30),
            )
            .await?;
            self.site_forwarded(true).await?;
        }
        let tapped = if self.browser.is_ios_app() {
            device_ios::tap_button(self, "Try again").await
        } else {
            self.press("#retry").await
        };
        self.app_arrives("/").await?;
        // A tap that missed because a quiet try had opened the site already
        // broke nothing: the site is there. Said, for the run's output.
        if let Err(why) = tapped {
            eprintln!("Try again not tapped, a quiet try first: {why}");
        }
        Ok(())
    }

    /// A new tab's link to another site (`target="_blank"`), added to the
    /// home page, which marks it (the site has none of its own,
    /// `no_page_opens_a_new_tab`), tapped as a finger does: another app in
    /// front, then the app woken on the same document. A finger's tap, as a
    /// person's: a new window asks for one.
    pub async fn app_hands_a_new_tab_to_the_phone(&self) -> WebDriverResult<()> {
        const LINK: &str = "#e2e-new-tab";
        self.app_arrives("/").await?;
        self.eval(
            "const a = document.createElement('a');
             a.href = 'https://example.com/'; a.target = '_blank';
             a.id = 'e2e-new-tab'; a.textContent = 'e2e new tab';
             a.style.display = 'block'; a.style.padding = '16px';
             document.querySelector('main').prepend(a);
             a.scrollIntoView({ block: 'center', behavior: 'instant' });
             return true",
        )
        .await?;
        self.mark().await?;
        if self.browser.is_ios_app() {
            self.app_finger_on(&format!("document.querySelector({LINK:?})"))
                .await?;
        } else {
            self.press(LINK).await?;
        }
        let app = app_package();
        self.until_on_top(
            "another app",
            |top| !top.is_empty() && top != app,
            Duration::from_secs(15),
        )
        .await?;
        // The other app's own first screens let open before the app is
        // woken: they came a moment after the hand-over and stood over it.
        tokio::time::sleep(Duration::from_secs(2)).await;
        self.app_back().await?;
        self.until_on_top("the app", |top| top == app, Duration::from_secs(10))
            .await?;
        self.app_arrives("/").await?;
        if !self.in_place().await? {
            return Err(WebDriverError::FatalError(
                "the home page loaded again after the new tab's link".to_owned(),
            ));
        }
        Ok(())
    }

    /// A finger's tap at the centre of `element`, a script's expression, on
    /// the iOS app's native side, so the webview takes it as a person's (a
    /// new window asks for one); the session left on the native side.
    async fn app_finger_on(&self, element: &str) -> WebDriverResult<()> {
        let centre = self
            .eval(&format!(
                "const r = ({element}).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]"
            ))
            .await?;
        match (centre[0].as_f64(), centre[1].as_f64()) {
            (Some(x), Some(y)) => device_ios::tap_at(self, x, y).await,
            _ => Err(WebDriverError::FatalError(format!(
                "the centre of {element}: {centre}"
            ))),
        }
    }

    /// Whether the app's window asks for the system's buttons at the foot
    /// in their day look, dark on light (`dumpsys window`'s `apr`).
    pub async fn light_buttons(&self) -> WebDriverResult<bool> {
        let dump = self
            .on_device(&["shell", "dumpsys", "window", "windows"])
            .await?;
        lit_buttons(&dump, &app_package())
            .ok_or_else(|| WebDriverError::RequestFailed("the app's window not in dumpsys".into()))
    }

    /// Android's Back, as the system's own button or gesture; an iPhone has
    /// none.
    pub async fn system_back(&self) -> WebDriverResult<()> {
        self.on_device(&["shell", "input", "keyevent", "KEYCODE_BACK"])
            .await
            .map(drop)
    }

    /// The app back in front from the app it handed a link to, one call for
    /// both apps: Android's Back; on iOS, which has no Back, the app brought
    /// in front as its icon does, the session back on its webview.
    pub async fn app_back(&self) -> WebDriverResult<()> {
        if self.browser.is_ios_app() {
            device_ios::wake(self).await
        } else {
            self.system_back().await
        }
    }

    /// The app's way to the site put back before [`crate::browse_app_offline`]'s
    /// guard does it: on Android the site's `adb reverse`, then the network;
    /// on iOS the lane's site resumed, the session on the native side until
    /// [`Page::app_arrives`] takes it to the site's page.
    pub async fn app_online(&self) -> WebDriverResult<()> {
        if self.browser.is_ios_app() {
            return device_ios::online(self).await;
        }
        self.site_forwarded(true).await?;
        self.airplane(false).await
    }

    /// The site's page at `path` in the app, its islands awake, within a
    /// minute (on iOS, the app's webview showing it within 30 s first):
    /// where the start page hands over to, or where a move leads.
    /// On iOS the session switched to the app's webview once it shows the
    /// page first. Missed, the error says where the page is and how old.
    pub async fn app_arrives(&self, path: &str) -> WebDriverResult<()> {
        if self.browser.is_ios_app() {
            self.to_webview_on(path).await?;
        }
        let site = self.url(path);
        self.until_saying(
            &format!("the site's {path}"),
            &format!("return location.origin + location.pathname === {site:?}"),
            Some("return { at: location.href, page_age_s: Math.round(performance.now() / 1000) }"),
            Duration::from_secs(60),
        )
        .await?;
        self.ready().await
    }

    /// `follow`, a script that moves the page out of the app (a link's
    /// click, `location.href` set), run a moment after the script has
    /// answered: a driver waits for the load a script starts, which the app
    /// cancels as it hands the address to the system.
    pub async fn app_follows_out(&self, follow: &str) -> WebDriverResult<()> {
        self.eval(&format!(
            "setTimeout(() => {{ {follow}; }}, 200); return true"
        ))
        .await
        .map(drop)
    }

    /// The app's process id, on top or in the background; `None` when it
    /// doesn't run (`pidof` finds none).
    pub async fn app_pid(&self) -> WebDriverResult<Option<String>> {
        let pid = self
            .on_device(&["shell", "pidof", &app_package()])
            .await
            .unwrap_or_default();
        Ok(Some(pid.trim().to_owned()).filter(|pid| !pid.is_empty()))
    }

    /// The app in front, by its id: the package Android shows on top, by
    /// its resumed activity, empty in the moment between two (as
    /// `src-tauri/links.sh` reads it); the bundle id iOS shows in front,
    /// SpringBoard's on the home screen.
    pub async fn on_top(&self) -> WebDriverResult<String> {
        if self.browser.is_ios_app() {
            return device_ios::on_top(self).await;
        }
        let activities = self
            .on_device(&["shell", "dumpsys", "activity", "activities"])
            .await?;
        Ok(top_of(&activities))
    }

    /// Until `wanted` says yes to the package on top, within `within`; the
    /// package then.
    pub async fn until_on_top(
        &self,
        what: &str,
        wanted: impl Fn(&str) -> bool,
        within: Duration,
    ) -> WebDriverResult<String> {
        let started = Instant::now();
        loop {
            let top = self.on_top().await?;
            if wanted(&top) {
                return Ok(top);
            }
            if started.elapsed() >= within {
                return Err(WebDriverError::Timeout(format!(
                    "{what} not on top within {within:?}, {top:?} there"
                )));
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }
}

/// The package of the resumed activity in `dumpsys activity activities`'
/// answer; empty where none is.
fn top_of(activities: &str) -> String {
    activities
        .lines()
        .find(|line| line.contains("topResumedActivity"))
        .and_then(|line| line.split_whitespace().find(|word| word.contains('/')))
        .and_then(|component| component.split('/').next())
        .unwrap_or_default()
        .to_owned()
}

/// Android's `WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS`.
const LIGHT_NAVIGATION_BARS: u32 = 1 << 4;

/// Whether `app`'s main window in `dump` asks for light system buttons: its
/// `apr`, a hex number or the flags' names by Android's version, none
/// printed where it asks for nothing. None where the window isn't there.
fn lit_buttons(dump: &str, app: &str) -> Option<bool> {
    let window = dump
        .split("  Window #")
        .find(|window| window.contains(&format!("{app}/{app}.MainActivity")))?;
    let Some(apr) = window.split("apr=").nth(1) else {
        return Some(false);
    };
    let apr = apr.lines().next().unwrap_or_default();
    let number = apr.split_whitespace().next().unwrap_or_default();
    Some(match u32::from_str_radix(number, 16) {
        Ok(flags) => flags & LIGHT_NAVIGATION_BARS != 0,
        Err(_) => apr.contains("LIGHT_NAVIGATION_BARS"),
    })
}

#[cfg(test)]
mod tests {
    use super::{crashes_of, listed_addresses, lit_buttons, shows, top_of};

    /// The crash buffer's lines naming the app, no other app's.
    #[test]
    fn the_apps_crashes_are_its_own() {
        let log = "--------- beginning of crash\n\
                   E AndroidRuntime: Process: com.other.app, PID: 7\n\
                   E AndroidRuntime: Process: com.example.app, PID: 9\n";
        assert_eq!(
            crashes_of(log, "com.example.app"),
            ["E AndroidRuntime: Process: com.example.app, PID: 9"]
        );
        assert!(crashes_of("", "com.example.app").is_empty());
    }

    /// A webview's pages' addresses from its `/json` list, and a page shown
    /// whatever its query, never a longer path.
    #[test]
    fn the_webviews_addresses_show_a_page() {
        let listed = serde_json::json!([
            { "url": "http://localhost:5150/?from=app" },
            { "type": "service_worker" },
        ]);
        let shown = listed_addresses(&listed);
        assert_eq!(shown, "http://localhost:5150/?from=app");
        assert!(shows(&shown, "http://localhost:5150/"));
        assert!(!shows(
            "http://localhost:5150/login",
            "http://localhost:5150/"
        ));
        assert_eq!(listed_addresses(&serde_json::json!({})), "");
    }

    /// The system's buttons' look read from the app's window alone, as a
    /// number or by the flags' names, none for nothing.
    #[test]
    fn the_buttons_look_is_the_apps_windows() {
        let app = "com.example.app";
        let other = "  Window #3 Window{1 u0 other/other.Main}:\n    mAttrs={ fl=1\n      apr=18\n";
        let numbered = format!(
            "  Window #9 Window{{2 u0 {app}/{app}.MainActivity}}:\n    mAttrs={{ fl=1\n      apr=18\n      bhv=1\n"
        );
        let named = format!(
            "  Window #9 Window{{2 u0 {app}/{app}.MainActivity}}:\n      apr=LIGHT_STATUS_BARS|LIGHT_NAVIGATION_BARS\n"
        );
        let dark = format!("  Window #9 Window{{2 u0 {app}/{app}.MainActivity}}:\n      apr=8\n");
        let none = format!("  Window #9 Window{{2 u0 {app}/{app}.MainActivity}}:\n      bhv=1\n");
        assert_eq!(lit_buttons(other, app), None);
        assert_eq!(lit_buttons(&format!("{other}{numbered}"), app), Some(true));
        assert_eq!(lit_buttons(&named, app), Some(true));
        assert_eq!(lit_buttons(&dark, app), Some(false));
        assert_eq!(lit_buttons(&none, app), Some(false));
    }

    #[test]
    fn the_top_is_the_resumed_activitys_package() {
        let said = "  mFocusedApp=…\n  topResumedActivity=ActivityRecord{1a2b u0 com.example.app/.MainActivity t12}\n";
        assert_eq!(top_of(said), "com.example.app");
        assert_eq!(top_of("nothing resumed"), "");
    }
}
