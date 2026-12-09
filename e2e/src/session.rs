//! A test's session: where the run's parts listen, the session opened and
//! closed whatever the test does, its time limit, what a failed test's
//! page showed, and a test that does not apply said and kept.
//!
//! A lane whose driver opens no session any more is marked broken after two
//! different tests in a row could not open one (as an islands app on this
//! stack does it): every later test of the lane fails at once, saying since
//! when and why, where each spent a whole attempt and its retry, and the
//! lane's summary says it once (e2e/run.sh). A failure once a test has its
//! session never counts: only the opening does, so a lane that runs and
//! fails tests is left alone. A session whose page stopped answering, its
//! closing getting no answer, has its browser ended so the next test
//! opens at once; two such tests in a row mark the lane broken too. The
//! tests a broken lane never ran are listed apart from its real failures
//! (`not-run.txt`). Every request to the driver, a session's opening
//! included, is answered within [`REQUEST_WITHIN`]; the lane's first
//! session keeps the engine it really ran on (`engine.txt`). As the
//! sister projects do (2026-12-09).

use std::{future::Future, panic, time::Duration};

use thirtyfour::{Capabilities, prelude::*};

use crate::{Browser, Page};

/// Where the run's parts listen, from `e2e/run.sh`.
#[derive(Debug, Clone)]
pub(crate) struct Run {
    pub(crate) browser: Browser,
    pub(crate) base: String,
    pub(crate) driver: String,
    pub(crate) dir: String,
    pub(crate) headed: bool,
    /// The device a device's lane started (`E2E_DEVICE`): the Simulator's
    /// UDID or the emulator's adb serial; empty for a desktop browser.
    pub(crate) device: String,
    /// The browser a low-bar or beta lane starts instead of the installed
    /// one (`E2E_BINARY`), none for every other lane.
    pub(crate) binary: Option<String>,
    /// The lane's Mailpit's web side (`E2E_MAILPIT`), its API the mails'.
    pub(crate) mailpit: String,
}

impl Run {
    /// Read from the environment `e2e/run.sh` sets; a test run without it
    /// is refused with the way to start one.
    fn from_env() -> Self {
        let var = |name: &str| {
            std::env::var(name).unwrap_or_else(|_| {
                panic!("{name} is not set: run the browser tests with e2e/run.sh <browser>")
            })
        };
        Self {
            browser: Browser::from_name(&var("E2E_BROWSER")),
            base: var("E2E_BASE"),
            driver: var("E2E_DRIVER"),
            dir: var("E2E_DIR"),
            headed: std::env::var_os("E2E_HEADED").is_some(),
            device: std::env::var("E2E_DEVICE").unwrap_or_default(),
            binary: std::env::var("E2E_BINARY")
                .ok()
                .filter(|binary| !binary.is_empty()),
            mailpit: var("E2E_MAILPIT"),
        }
    }
}

/// The running test's name: the runner names a test's thread after it,
/// the thread [`browse`] starts on (its body then runs on a worker's).
fn test_name() -> String {
    std::thread::current().name().unwrap_or("a test").to_owned()
}

/// A skipped test said on its output and kept, its name and `reason`, in
/// `dir`'s `skipped.txt` ([`Page::skip`]).
pub(crate) fn skipped(dir: &str, test: &str, browser: Browser, reason: &str) {
    use std::io::Write;
    eprintln!("{browser:?}: {reason}");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{dir}/skipped.txt"))
    {
        let _ = writeln!(file, "{test}: {reason}");
    }
}

/// An app test (e2e/tests/app.rs, app_ios.rs): in an app's lane the app
/// started afresh, as a person opens it, then [`browse`] on its webview:
/// Android's app started before the session attaches to it, the iOS app by
/// its session (e2e/src/device.rs). Skipped in every browser's lane, and in
/// the other app's.
pub async fn browse_app<F, Fut>(test: F)
where
    F: FnOnce(Page) -> Fut,
    Fut: Future<Output = WebDriverResult<()>> + Send + 'static,
{
    let Some(run) = app_run() else {
        return;
    };
    if let Err(why) = crate::device::before_session(&run).await {
        panic!("the app did not start: {why}");
    }
    in_session(test, true).await;
}

/// [`browse_app`] with the app started offline, as a person opens it with
/// no signal: its way to the site cut first ([`crate::device::CutOff`]:
/// Android's airplane mode, the iOS app's site paused), and put back after
/// the test whatever happened. The session starts on the app's start page;
/// the test may put the way back itself sooner ([`Page::app_online`]).
pub async fn browse_app_offline<F, Fut>(test: F)
where
    F: FnOnce(Page) -> Fut,
    Fut: Future<Output = WebDriverResult<()>> + Send + 'static,
{
    let Some(run) = app_run() else {
        return;
    };
    let _cut = crate::device::before_offline_session(&run)
        .await
        .unwrap_or_else(|why| panic!("the app did not start offline: {why}"));
    in_session(test, false).await;
}

/// The run, in an app's lane running its own app's test; none, the test
/// skipped with its reason, anywhere else.
fn app_run() -> Option<Run> {
    let run = Run::from_env();
    let test = test_name();
    let reason = if run.browser.is_app() {
        the_other_apps(&test, run.browser)
    } else {
        Some("the app's test, this lane a browser's")
    };
    match reason {
        Some(reason) => {
            skipped(&run.dir, &test, run.browser, reason);
            None
        }
        None => Some(run),
    }
}

/// The app's starts before the tests held (`e2e/run.sh`, the lane's
/// `started.txt`): over the last green build and fresh, neither crashed
/// nor gone, the fresh one among them. Skipped where an app test is.
///
/// # Errors
/// The file is missing, or a start crashed, went away or never came.
pub fn app_started() -> Result<(), String> {
    let Some(run) = app_run() else {
        return Ok(());
    };
    let dir = &run.dir;
    let said = std::fs::read_to_string(format!("{dir}/started.txt"))
        .map_err(|error| format!("{dir}/started.txt: {error}"))?;
    starts_held(&said)
}

/// Whether the new build's starts `said` (a line each, `<which>: <how>`)
/// held, over the kept build and fresh, the fresh one among them; the kept
/// build's own start is the kept build's, said and dropped by `run.sh`,
/// never held against the new one.
fn starts_held(said: &str) -> Result<(), String> {
    let fell = said
        .lines()
        .filter(|line| {
            line.starts_with("over the last green build:") || line.starts_with("fresh install:")
        })
        .any(|line| line.contains(": crashed") || line.contains(": did not stay up"));
    let fresh = said.lines().any(|line| line == "fresh install: started");
    if fell || !fresh {
        return Err(format!("the app's starts:\n{said}"));
    }
    Ok(())
}

/// Why `test` is not this app lane's: an `app_ios::` test in Android's
/// lane, an `app::` test in the iOS app's, whatever filter named it.
fn the_other_apps(test: &str, browser: Browser) -> Option<&'static str> {
    if browser.is_ios_app() && test.starts_with("app::") {
        Some("Android's app test, this lane the iOS app's")
    } else if browser == Browser::App && test.starts_with("app_ios::") {
        Some("the iOS app's test, this lane Android's")
    } else {
        None
    }
}

/// Open a session in the run's browser, run `test` with its page, and close
/// the session whatever happened: a failure or a panic is passed on after
/// the session is gone. A test that passed still fails when its page logged
/// an error, a warning or a refused resource, where the browser lets the
/// harness hear them ([`Page::allow_failed_load`] names the expected), and
/// a failure of either kind keeps what the page showed.
pub async fn browse<F, Fut>(test: F)
where
    F: FnOnce(Page) -> Fut,
    Fut: Future<Output = WebDriverResult<()>> + Send + 'static,
{
    in_session(test, true).await;
}

/// [`browse`], the iOS app's session on its webview before `test` runs,
/// every test's and the boot's: on the site once the start page has handed
/// over (`on_the_site`), or on the start page for a test that starts the
/// app offline ([`crate::device::attached`]).
async fn in_session<F, Fut>(test: F, on_the_site: bool)
where
    F: FnOnce(Page) -> Fut,
    Fut: Future<Output = WebDriverResult<()>> + Send + 'static,
{
    let run = Run::from_env();
    let name = test_name();
    // A lane marked broken: at once, saying since when and why, the test
    // kept as one it never ran, unless it is one of those that broke it
    // (its retry ran once).
    if let Ok(since) = std::fs::read_to_string(format!("{}/{NO_SESSION}", run.dir)) {
        if !broke_the_lane(&run.dir, &name) {
            not_run(&run.dir, &name);
        }
        panic!(
            "{:?}: no session on this lane since {}; not run",
            run.browser,
            since.trim()
        );
    }
    // Every request answered within REQUEST_WITHIN, thirtyfour's 120 s a
    // frozen page's cost: one client sends a session's opening and every
    // command.
    let session = || {
        WebDriver::builder(
            run.driver.as_str(),
            run.browser
                .capabilities(run.headed, &run.device, run.binary.as_deref()),
        )
        .request_timeout(REQUEST_WITHIN)
    };
    let opened = match session().await {
        Ok(driver) => Ok(driver),
        // Safari still paired with a session that never closed (its test
        // lost the driver mid-request) refuses every new one. Safari quit,
        // in that Simulator or on the Mac (the run's own, e2e/run.sh
        // refusing to start beside an open one), frees it, and the session
        // is asked again.
        Err(e) if run.browser.is_safari() && e.to_string().contains("already paired") => {
            eprintln!(
                "{:?}: Safari still paired, quit and asked again",
                run.browser
            );
            if run.browser.is_simulator() {
                let _ = std::process::Command::new("xcrun")
                    .args(["simctl", "terminate", &run.device, "com.apple.mobilesafari"])
                    .status();
            } else {
                let _ = std::process::Command::new("osascript")
                    .args(["-e", "quit app \"Safari\""])
                    .status();
                tokio::time::sleep(Duration::from_secs(1)).await;
                let _ = std::process::Command::new("pkill")
                    .args(["-x", "Safari"])
                    .status();
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
            session().await.map_err(|e| e.to_string())
        }
        // An emulator's Chrome gone after a long run of pages ("chrome not
        // reachable"). Chrome stopped on the device starts afresh with the
        // next session.
        Err(e)
            if run.browser.is_android()
                && run.browser != Browser::App
                && e.to_string().contains("chrome not reachable") =>
        {
            eprintln!(
                "{:?}: Chrome not reachable, stopped and asked again",
                run.browser
            );
            let _ = stop_android_chrome(&run);
            tokio::time::sleep(Duration::from_secs(2)).await;
            session().await.map_err(|e| e.to_string())
        }
        // Chrome or Edge not up within its driver's minute
        // ("DevToolsActivePort file doesn't exist"), too slow to start with
        // every lane starting at once. Asked once more after a pause; a
        // browser that cannot start at all fails again.
        Err(e) if run.browser.has_devtools() && e.to_string().contains("DevToolsActivePort") => {
            eprintln!(
                "{:?}: the browser did not start within its driver's wait, asked again",
                run.browser
            );
            tokio::time::sleep(Duration::from_secs(10)).await;
            session().await.map_err(|e| e.to_string())
        }
        Err(e) => Err(e.to_string()),
    };
    let driver = match opened {
        Ok(driver) => {
            session_opened(&run.dir);
            engine_kept(&run.dir, driver.capabilities(), || android_release(&run));
            driver
        }
        Err(reason) => {
            session_failed(&run.dir, &name, &reason);
            panic!("{:?} session: {reason}", run.browser)
        }
    };
    // Chrome and Edge open at their size (`--window-size`), a device's
    // screen is its own; Firefox's and Safari's windows are sized here.
    let sized = if run.browser.has_devtools() || run.browser.screen().is_some() {
        Ok(())
    } else {
        driver.set_window_rect(0, 0, 1280, 900).await
    };
    let page = match sized {
        Ok(()) => Page::start(driver.clone(), &run, &name).await,
        Err(e) => Err(e),
    };
    let page = match page {
        Ok(page) => page,
        Err(e) => {
            let _ = tokio::time::timeout(QUIT_WITHIN, driver.quit()).await;
            panic!("{:?}: the page's watchers: {e}", run.browser);
        }
    };
    let attaching = page.clone();
    let tested = test(page.clone());
    let running = tokio::spawn(async move {
        crate::device::attached(&attaching, on_the_site).await?;
        tested.await
    });
    let stop = running.abort_handle();
    let outcome = match tokio::time::timeout(TEST_WITHIN, running).await {
        Ok(joined) => joined,
        Err(_) => {
            stop.abort();
            Ok(Err(WebDriverError::Timeout(format!(
                "the test ran past {TEST_WITHIN:?}, stopped"
            ))))
        }
    };
    // What failed, said; a panic's payload kept to be passed on.
    let mut failed = match outcome {
        Ok(Ok(())) => None,
        Ok(Err(e)) => Some((e.to_string(), None)),
        Err(join) => {
            let payload = join.into_panic();
            let said = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_else(|| "a panic".to_owned());
            Some((said, Some(payload)))
        }
    };
    // The page's own errors fail the test too, and join a failure's words:
    // a console error is often why the test failed.
    let problems = page.problems();
    if !problems.is_empty() {
        let logged = format!("the page logged:\n{}", problems.join("\n"));
        failed = Some(match failed {
            None => (logged, None),
            Some((said, payload)) => (format!("{said}\n\n{logged}"), payload),
        });
    }
    // Whether the page still answered: a failed test's evidence asks it.
    let page_answered = match &failed {
        Some((said, _)) => evidence(&driver, &run.dir, &name, said).await,
        None => true,
    };
    page.stop();
    // Closed through a clone, so a quit that gets no answer is dropped
    // without thirtyfour's own teardown, which blocks the test's thread on
    // the same dead browser (its `Drop`); the session let go (`leak`) and
    // its browser ended, so the next test opens at once (a sister project's
    // probes, 2026-11-23: an emulator "already in use" after a frozen page,
    // Firefox's next session refused behind geckodriver's wait).
    let quit = tokio::time::timeout(QUIT_WITHIN, driver.clone().quit()).await;
    let ended = match &quit {
        Ok(Ok(())) => false,
        Ok(Err(e)) => {
            eprintln!("closing the {:?} session: {e}", run.browser);
            false
        }
        Err(_) => {
            let ended = end_hung_browser(&run, driver.capabilities());
            let _ = driver.leak();
            eprintln!(
                "closing the {:?} session: no answer{}",
                run.browser,
                if ended { ", its browser ended" } else { "" }
            );
            ended
        }
    };
    quit_counted(
        &run.dir,
        &name,
        matches!(quit, Ok(Ok(()))),
        page_answered,
        ended,
    );
    match failed {
        None => {}
        // The panic's own message is in its payload; the rest said here.
        Some((said, Some(payload))) => {
            eprintln!("{said}");
            panic::resume_unwind(payload)
        }
        Some((said, None)) => panic!("{said}"),
    }
}

/// The lane's file of the tests whose session would not open since the
/// last one that did, one name a line: a file, since nextest runs each test
/// in a process of its own.
const FAILED_SESSIONS: &str = "session-failures";

/// The lane's mark that its driver opens no session any more: the time it
/// was written and the driver's last words. `e2e/run.sh` takes it away when
/// a lane starts, so one run's mark never stops the next.
const NO_SESSION: &str = "no-session";

/// How many different tests in a row may fail to open a session before the
/// lane is marked broken: two, since nextest tries a failed test once more
/// and one test's two tries could be one hiccup of the driver's.
const BROKEN_AFTER: usize = 2;

/// A session opened: the tests that failed to open one before it no longer
/// count.
fn session_opened(dir: &str) {
    let _ = std::fs::remove_file(format!("{dir}/{FAILED_SESSIONS}"));
}

/// `test`'s session would not open, the driver saying `reason`: counted, and
/// the lane marked broken once [`BROKEN_AFTER`] different tests in a row
/// could not.
fn session_failed(dir: &str, test: &str, reason: &str) {
    counted_in_a_row(
        dir,
        FAILED_SESSIONS,
        test,
        reason,
        "this lane opens no session any more: every later test fails at once",
    );
}

/// `test` added to the tests in a row the lane's `file` in `dir` keeps, and
/// the lane marked broken with `reason` once [`BROKEN_AFTER`] different
/// ones are, `said` on the test's output.
fn counted_in_a_row(dir: &str, file: &str, test: &str, reason: &str, said: &str) {
    let path = format!("{dir}/{file}");
    let kept = std::fs::read_to_string(&path).unwrap_or_default();
    let (tests, broken) = failed_in_a_row(&kept, test);
    let _ = std::fs::write(&path, tests);
    if broken {
        let _ = std::fs::write(format!("{dir}/{NO_SESSION}"), mark(&now(), reason));
        eprintln!("{said}");
    }
}

/// The lane's file of the tests in a row whose session would not close,
/// their page no longer answering, one name a line.
const HUNG_SESSIONS: &str = "hung-sessions";

/// How long a session's closing may take before its browser is ended.
const QUIT_WITHIN: Duration = Duration::from_secs(15);

/// How long one request to the driver may take, its session's opening
/// included: the longest a sister project saw were 59 s an app's opening
/// and 42 s an app's drag (2026-11-23).
const REQUEST_WITHIN: Duration = Duration::from_secs(90);

/// A test's session closing, counted: a session closed, or a page that
/// still answered whatever its quit gave, breaks a row of hung ones; a
/// page that stopped answering and whose browser had to be ended is
/// counted, a slow quit after a passing test marks nothing.
fn quit_counted(dir: &str, test: &str, closed: bool, page_answered: bool, ended: bool) {
    if closed || page_answered {
        let _ = std::fs::remove_file(format!("{dir}/{HUNG_SESSIONS}"));
    } else if ended {
        counted_in_a_row(
            dir,
            HUNG_SESSIONS,
            test,
            "the page stopped answering in two tests in a row",
            "this lane's pages stop answering: every later test fails at once",
        );
    }
}

/// The lane's file of the tests it never ran once broken, one name a line,
/// which `e2e/run.sh`'s summary counts. Taken away when a lane starts.
const NOT_RUN: &str = "not-run.txt";

/// Whether `test` is one of those whose session failed or hung in a row,
/// the tests that broke the lane in `dir`.
fn broke_the_lane(dir: &str, test: &str) -> bool {
    [FAILED_SESSIONS, HUNG_SESSIONS].iter().any(|file| {
        std::fs::read_to_string(format!("{dir}/{file}"))
            .is_ok_and(|tests| tests.lines().any(|line| line == test))
    })
}

/// `test` kept as one the broken lane in `dir` never ran.
fn not_run(dir: &str, test: &str) {
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(format!("{dir}/{NOT_RUN}"))
    {
        let _ = writeln!(file, "{test}");
    }
}

/// The browser of a session that would not close, ended at once (`KILL`:
/// its own polite stop is what had hung) so the next test's opens: by the
/// folder its process alone holds ([`hung_browser_folder`]), never another
/// lane's, an emulator's Chrome stopped on its device; whether one was.
/// Safari's sessions keep their own recovery (`already paired`).
fn end_hung_browser(run: &Run, capabilities: &Capabilities) -> bool {
    if let Some(folder) = hung_browser_folder(run.browser, capabilities) {
        std::process::Command::new("pkill")
            .args(["-KILL", "-f", &folder])
            .status()
            .is_ok_and(|status| status.success())
    } else if matches!(run.browser, Browser::Android | Browser::AndroidTablet) {
        stop_android_chrome(run)
    } else {
        false
    }
}

/// The folder only `browser`'s session's own process holds, from the
/// capabilities its driver answered with: Firefox's profile
/// (`moz:profile`), Chrome's and Edge's user data folder; none for any
/// other browser or where the driver gave none.
fn hung_browser_folder(browser: Browser, capabilities: &Capabilities) -> Option<String> {
    let user_data = |key: &str| {
        capabilities
            .get(key)
            .and_then(|value| value.get("userDataDir"))
            .and_then(|value| value.as_str())
    };
    let folder = match browser {
        Browser::Firefox => capabilities
            .get("moz:profile")
            .and_then(|value| value.as_str()),
        Browser::Chrome => user_data("chrome"),
        Browser::Edge => user_data("msedge"),
        _ => None,
    };
    folder
        .filter(|folder| !folder.is_empty())
        .map(str::to_owned)
}

/// The adb the run uses (`E2E_ADB`), else the one on the PATH.
fn adb() -> String {
    std::env::var("E2E_ADB").unwrap_or_else(|_| "adb".to_owned())
}

/// The lane's emulator's Chrome stopped, the next session starting it
/// afresh; whether adb did.
fn stop_android_chrome(run: &Run) -> bool {
    std::process::Command::new(adb())
        .args([
            "-s",
            &run.device,
            "shell",
            "am",
            "force-stop",
            "com.android.chrome",
        ])
        .status()
        .is_ok_and(|status| status.success())
}

/// The file a lane's engine is kept in, `run.sh` emptying it at the lane's
/// start.
const ENGINE: &str = "engine.txt";

/// The lane's engine, as its first session's driver reports it, kept in
/// `dir`'s [`ENGINE`] ([`engine_line`]): what the tests really talked to,
/// which the floors are held against.
fn engine_kept(dir: &str, capabilities: &Capabilities, system: impl FnOnce() -> Option<String>) {
    let path = format!("{dir}/{ENGINE}");
    if std::path::Path::new(&path).exists() {
        return;
    }
    let _ = std::fs::write(
        &path,
        format!("{}\n", engine_line(capabilities, system().as_deref())),
    );
}

/// An Android device's system version, as the device says it (`getprop`),
/// which chromedriver's answer leaves out; none on any other lane.
fn android_release(run: &Run) -> Option<String> {
    if !run.browser.is_android() || run.device.is_empty() {
        return None;
    }
    let said = std::process::Command::new(adb())
        .args([
            "-s",
            &run.device,
            "shell",
            "getprop",
            "ro.build.version.release",
        ])
        .output()
        .ok()?;
    let release = String::from_utf8_lossy(&said.stdout).trim().to_owned();
    (said.status.success() && !release.is_empty()).then_some(release)
}

/// A session's engine in one line, from the capabilities its driver
/// answered with: the browser's name and version, and the system's where
/// the driver gives one (`platformVersion`), else the device's own
/// (`system`, Android's `getprop`); a field left out said as unknown,
/// never guessed.
fn engine_line(capabilities: &Capabilities, system: Option<&str>) -> String {
    let read = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| capabilities.get(key).and_then(|value| value.as_str()))
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
    };
    let unknown = || "unknown".to_owned();
    let browser = read(&["browserName"]).unwrap_or_else(unknown);
    let version = read(&["browserVersion", "version"]).unwrap_or_else(unknown);
    let platform = read(&["platformName", "platform"]).unwrap_or_else(unknown);
    let system = read(&["platformVersion"])
        .or_else(|| system.filter(|said| !said.is_empty()).map(str::to_owned))
        .unwrap_or_else(unknown);
    format!("{browser} {version} on {platform} {system}")
}

/// The tests that failed to open a session in a row, as the file `kept`
/// them, with `test` added once, and whether as many different ones as
/// [`BROKEN_AFTER`] have.
fn failed_in_a_row(kept: &str, test: &str) -> (String, bool) {
    let mut tests: Vec<&str> = kept.lines().filter(|line| !line.is_empty()).collect();
    if !tests.contains(&test) {
        tests.push(test);
    }
    let broken = tests.len() >= BROKEN_AFTER;
    (format!("{}\n", tests.join("\n")), broken)
}

/// What the broken lane's mark says: `at`, and the driver's words, their
/// first line, at most 300 characters.
fn mark(at: &str, reason: &str) -> String {
    let said: String = reason
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(300)
        .collect();
    format!("{at}: {said}")
}

/// The time now, as `date` writes it; nothing where it will not.
fn now() -> String {
    std::process::Command::new("date")
        .arg("+%H:%M:%S")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|out| out.trim().to_owned())
        .unwrap_or_default()
}

/// How long one test may run; the memory tests take about half a minute. A
/// test past it is stopped and fails; `e2e/.config/nextest.toml` ends the
/// process a while after, should even this not come back.
const TEST_WITHIN: Duration = Duration::from_secs(180);

/// How many of the server log's last lines a failure keeps: a test's last
/// few requests, each a few lines.
const SERVER_LINES: usize = 80;

/// What the page showed when its test failed, kept in `dir`'s `failures/`
/// for a look instead of a rerun: a screenshot, the page's HTML, its
/// address with what failed, and the server log's last lines. Each step
/// within a few seconds, the driver perhaps the reason for the failure;
/// whatever it will not give is left out. Whether the page still answered
/// (its address).
async fn evidence(driver: &WebDriver, dir: &str, test: &str, said: &str) -> bool {
    let within = Duration::from_secs(10);
    let url = match tokio::time::timeout(within, driver.current_url()).await {
        Ok(Ok(url)) => Some(url.to_string()),
        _ => None,
    };
    let answered = url.is_some();
    let folder = format!("{dir}/failures");
    if std::fs::create_dir_all(&folder).is_err() {
        return answered;
    }
    // `moves::a_link_moves…` as `moves.a_link_moves…`.
    let base = format!("{folder}/{}", test.replace("::", "."));
    let url = url.unwrap_or_else(|| "(no answer)".to_owned());
    let _ = std::fs::write(format!("{base}.txt"), format!("{url}\n\n{said}\n"));
    if let Ok(Ok(png)) = tokio::time::timeout(within, driver.screenshot_as_png()).await {
        let _ = std::fs::write(format!("{base}.png"), png);
    }
    if let Ok(Ok(html)) = tokio::time::timeout(within, driver.source()).await {
        let _ = std::fs::write(format!("{base}.html"), html);
    }
    if let Ok(log) = std::fs::read_to_string(format!("{dir}/server.log")) {
        let lines: Vec<&str> = log.lines().collect();
        let tail = lines[lines.len().saturating_sub(SERVER_LINES)..].join("\n");
        let _ = std::fs::write(format!("{base}.server.log"), tail);
    }
    eprintln!("what the page showed: {base}.png, .html, .txt, .server.log");
    answered
}

#[cfg(test)]
mod tests {
    use super::{
        HUNG_SESSIONS, NO_SESSION, NOT_RUN, broke_the_lane, engine_line, failed_in_a_row,
        hung_browser_folder, mark, not_run, quit_counted, session_failed, starts_held,
        the_other_apps,
    };
    use crate::Browser;

    /// Every start of the new build holds and the fresh one comes; the kept
    /// build's own failure is not the new one's.
    #[test]
    fn every_start_must_hold_and_the_fresh_one_come() {
        let held = "the last green build: started\nover the last green build: started\nfresh install: started\n";
        assert!(starts_held(held).is_ok());
        let first = "the last green build: none kept yet\nfresh install: started\n";
        assert!(starts_held(first).is_ok());
        let kept_fell = "the last green build: crashed (x)\nover the last green build: started\nfresh install: started\n";
        assert!(starts_held(kept_fell).is_ok());
        let update_fell = "the last green build: started\nover the last green build: did not stay up\nfresh install: started\n";
        assert!(starts_held(update_fell).is_err());
        let fresh_fell = "the last green build: none kept yet\nfresh install: crashed (x)\n";
        assert!(starts_held(fresh_fell).is_err());
        assert!(starts_held("").is_err());
    }
    use thirtyfour::Capabilities;

    fn capabilities(json: serde_json::Value) -> Capabilities {
        serde_json::from_value(json).expect("a capabilities object")
    }

    /// A lane folder of its own under the system's temporary one.
    fn lane(name: &str) -> String {
        let dir = std::env::temp_dir().join(format!("e2e-session-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a lane folder");
        dir.to_string_lossy().into_owned()
    }

    /// A hung browser is found by the folder its own process alone holds.
    #[test]
    fn a_hung_browser_is_found_by_its_own_folder() {
        let firefox = capabilities(serde_json::json!({"moz:profile": "/tmp/rust_mozprofileX"}));
        assert_eq!(
            hung_browser_folder(Browser::Firefox, &firefox).as_deref(),
            Some("/tmp/rust_mozprofileX")
        );
        let chrome =
            capabilities(serde_json::json!({"chrome": {"userDataDir": "/tmp/.org.chromium.X"}}));
        assert_eq!(
            hung_browser_folder(Browser::Chrome, &chrome).as_deref(),
            Some("/tmp/.org.chromium.X")
        );
        let edge =
            capabilities(serde_json::json!({"msedge": {"userDataDir": "/tmp/.com.microsoft.X"}}));
        assert_eq!(
            hung_browser_folder(Browser::Edge, &edge).as_deref(),
            Some("/tmp/.com.microsoft.X")
        );
        // Another browser's key, an empty folder, or Safari: none.
        assert!(hung_browser_folder(Browser::Edge, &chrome).is_none());
        let empty = capabilities(serde_json::json!({"moz:profile": ""}));
        assert!(hung_browser_folder(Browser::Firefox, &empty).is_none());
        assert!(hung_browser_folder(Browser::Safari, &firefox).is_none());
        assert!(hung_browser_folder(Browser::Android, &chrome).is_none());
    }

    /// The engine is said from the driver's answer, a missing field unknown.
    #[test]
    fn the_engine_is_said_from_the_drivers_answer() {
        let safari = capabilities(serde_json::json!({
            "browserName": "Safari", "browserVersion": "18.6",
            "platformName": "iOS", "platformVersion": "18.6"
        }));
        assert_eq!(
            engine_line(&safari, Some("ignored")),
            "Safari 18.6 on iOS 18.6"
        );
        let android = capabilities(serde_json::json!({
            "browserName": "chrome", "browserVersion": "131.0", "platformName": "android"
        }));
        assert_eq!(
            engine_line(&android, Some("15")),
            "chrome 131.0 on android 15"
        );
        assert_eq!(
            engine_line(&capabilities(serde_json::json!({})), None),
            "unknown unknown on unknown unknown"
        );
    }

    /// Two different tests in a row whose page stopped answering mark the
    /// lane; a closed session or an answering page breaks the row.
    #[test]
    fn hung_sessions_in_a_row_mark_the_lane() {
        let dir = lane("hung");
        quit_counted(&dir, "a", false, false, true);
        quit_counted(&dir, "b", false, true, false);
        assert!(!std::path::Path::new(&format!("{dir}/{HUNG_SESSIONS}")).exists());
        quit_counted(&dir, "a", false, false, true);
        // A slow quit whose browser was not ended counts nothing.
        quit_counted(&dir, "b", false, false, false);
        assert!(!std::path::Path::new(&format!("{dir}/{NO_SESSION}")).exists());
        quit_counted(&dir, "c", false, false, true);
        assert!(std::path::Path::new(&format!("{dir}/{NO_SESSION}")).exists());
        assert!(broke_the_lane(&dir, "a") && broke_the_lane(&dir, "c"));
        assert!(!broke_the_lane(&dir, "b"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The tests a broken lane never ran are kept, one a line; those whose
    /// session failed are the ones that broke it.
    #[test]
    fn a_broken_lanes_tests_are_kept_as_not_run() {
        let dir = lane("not-run");
        session_failed(&dir, "a", "no session");
        session_failed(&dir, "b", "no session");
        assert!(broke_the_lane(&dir, "b"));
        for test in ["c", "d"] {
            if !broke_the_lane(&dir, test) {
                not_run(&dir, test);
            }
        }
        assert_eq!(
            std::fs::read_to_string(format!("{dir}/{NOT_RUN}")).expect("the not-run file"),
            "c\nd\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Each app lane runs its own app's tests alone, whatever the filter.
    #[test]
    fn an_app_lane_skips_the_other_apps_tests() {
        let android = "app::the_app_opens_the_site_from_its_start_page";
        let ios = "app_ios::the_app_opens_the_site_from_its_start_page";
        assert!(the_other_apps(android, Browser::App).is_none());
        assert!(the_other_apps(ios, Browser::App).is_some());
        for lane in [Browser::IphoneApp, Browser::IpadApp] {
            assert!(the_other_apps(ios, lane).is_none());
            assert!(the_other_apps(android, lane).is_some());
        }
    }

    #[test]
    fn two_different_tests_in_a_row_mark_the_lane() {
        // One test, both its tries: not yet.
        let (kept, broken) = failed_in_a_row("", "a");
        assert!(!broken);
        let (kept, broken) = failed_in_a_row(&kept, "a");
        assert_eq!(kept, "a\n");
        assert!(!broken, "one test's retry is one hiccup");
        // A second test: broken.
        let (kept, broken) = failed_in_a_row(&kept, "b");
        assert_eq!(kept, "a\nb\n");
        assert!(broken);
    }

    #[test]
    fn the_mark_says_when_and_the_drivers_first_line() {
        assert_eq!(
            mark("14:32:05", "no session hosts\nmore lines"),
            "14:32:05: no session hosts"
        );
        assert_eq!(mark("14:32:05", &"x".repeat(400)).len(), 10 + 300);
    }
}
