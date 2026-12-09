//! The browsers a run drives, as an islands app on this stack drives them:
//! the desktop's four, and the devices', Safari in an iOS Simulator and
//! Chrome in an Android emulator, and the apps' webviews, each device
//! `run.sh` started (`E2E_DEVICE`, its id).

use serde_json::Value;
use thirtyfour::prelude::Capabilities;

/// The browsers the run drives, by the name `e2e/run.sh` takes (its lane's,
/// `E2E_BROWSER`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Browser {
    Chrome,
    Edge,
    Firefox,
    Safari,
    /// Safari on an iPhone Simulator, through safaridriver.
    Iphone,
    /// Safari on an iPad Air Simulator held upright, 820 pixels: the
    /// middle layout, which no other device shows.
    IpadAir,
    /// Chrome on an Android phone emulator, through chromedriver and adb.
    Android,
    /// Chrome on an Android tablet emulator, through chromedriver and adb.
    AndroidTablet,
    /// The Android app itself, its webview attached to by the chromedriver
    /// of the webview's version, the system's side through adb: the app
    /// lane's alone (e2e/tests/app.rs).
    App,
    /// The iOS app on an iPhone Simulator of its own, through Appium's
    /// XCUITest driver: the app's webview its web context, the system's
    /// side (the home screen, Safari on top) its native one
    /// (e2e/src/appium.rs). The `app-ios-27` lane's alone (e2e/tests/app_ios.rs).
    IphoneApp,
    /// The same universal app on an iPad Simulator of its own, in the
    /// iPad's own layout: the `app-ipad-27` lane's alone, the same tests.
    IpadApp,
}

/// A device's screen, which no window resizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// A phone held upright: the phone's layout.
    Phone,
    /// A tablet, a desktop's width or more: the desktop's layout.
    Tablet,
    /// A tablet held upright under the desktop's width: the middle layout.
    Middle,
}

impl Browser {
    /// The browser of a lane's name. A low-bar lane (`chrome-low`,
    /// `iphone-low`…) is its top lane's browser on the oldest version the
    /// site supports, a beta lane (`chrome-beta`…) on the browser's next
    /// release (docs/testing.md): the same browser to the tests, another
    /// binary or device to `run.sh`. An app's lane is named by its
    /// system's major version (`app-ios-27`), its platform's to the tests.
    pub(crate) fn from_name(name: &str) -> Self {
        let top = name
            .strip_suffix("-low")
            .or_else(|| name.strip_suffix("-beta"))
            .unwrap_or(name);
        let top = match top.rsplit_once('-') {
            Some((app, system))
                if app.starts_with("app-") && system.bytes().all(|b| b.is_ascii_digit()) =>
            {
                app
            }
            _ => top,
        };
        match top {
            "chrome" => Self::Chrome,
            "edge" => Self::Edge,
            "firefox" => Self::Firefox,
            "safari" => Self::Safari,
            "iphone" => Self::Iphone,
            "ipad-air" => Self::IpadAir,
            "android" => Self::Android,
            "android-tablet" => Self::AndroidTablet,
            "app-android" => Self::App,
            "app-ios" => Self::IphoneApp,
            "app-ipad" => Self::IpadApp,
            other => panic!("unknown browser {other}: run the browser tests with e2e/run.sh"),
        }
    }

    /// Whether it has Chrome's DevTools: what a test that emulates the
    /// screen or the network, changes an answer or measures memory needs.
    /// The others skip those tests, saying why.
    #[must_use]
    pub fn has_devtools(self) -> bool {
        matches!(self, Self::Chrome | Self::Edge)
    }

    /// Whether safaridriver drives it, the Mac's Safari or a Simulator's.
    #[must_use]
    pub fn is_safari(self) -> bool {
        matches!(self, Self::Safari | Self::Iphone | Self::IpadAir)
    }

    /// Whether it is on an iOS Simulator, Safari or the iOS app: no key
    /// the driver sends reaches a field there (`Page::type_into`).
    #[must_use]
    pub fn is_simulator(self) -> bool {
        matches!(
            self,
            Self::Iphone | Self::IpadAir | Self::IphoneApp | Self::IpadApp
        )
    }

    /// Whether it is one of the apps, not a browser: the app lanes' tests
    /// alone run there ([`crate::browse_app`]).
    #[must_use]
    pub fn is_app(self) -> bool {
        matches!(self, Self::App | Self::IphoneApp | Self::IpadApp)
    }

    /// Whether it is the iOS app, on the iPhone or the iPad, driven
    /// through Appium.
    #[must_use]
    pub fn is_ios_app(self) -> bool {
        matches!(self, Self::IphoneApp | Self::IpadApp)
    }

    /// Whether it is Chrome on an Android emulator, or the app's webview
    /// there.
    #[must_use]
    pub fn is_android(self) -> bool {
        matches!(self, Self::Android | Self::AndroidTablet | Self::App)
    }

    /// The screen a device has, which no window resizes; none for a
    /// desktop browser, whose page a test sizes ([`crate::Page::viewport`]).
    #[must_use]
    pub fn screen(self) -> Option<Screen> {
        match self {
            Self::Iphone | Self::Android | Self::App | Self::IphoneApp => Some(Screen::Phone),
            Self::AndroidTablet => Some(Screen::Tablet),
            // Held upright: the iPad Air's 820 pixels, the iPad Pro 11-inch's 834.
            Self::IpadAir | Self::IpadApp => Some(Screen::Middle),
            _ => None,
        }
    }

    /// The session's capabilities: headless where the browser has it, so a
    /// run takes no window from the desktop, unless `E2E_HEADED` asks to
    /// watch; Safari has no headless mode. A device's session is on the one
    /// `run.sh` started, `device` its id: the Simulator's UDID, the
    /// emulator's adb serial. `binary` the browser a low-bar or beta lane
    /// starts instead of the installed one (`E2E_BINARY`): Chrome's, Edge's
    /// or Firefox's path; for Safari its name, which safaridriver takes
    /// instead ("Safari Technology Preview", the beta lane's).
    pub(crate) fn capabilities(
        self,
        headed: bool,
        device: &str,
        binary: Option<&str>,
    ) -> Capabilities {
        let json = match self {
            Self::Chrome | Self::Edge => {
                let key = if self == Self::Chrome {
                    "goog:chromeOptions"
                } else {
                    "ms:edgeOptions"
                };
                // Never backgrounded: a page Chrome takes for covered goes
                // hidden mid-test and draws no frame, a fade frozen (Chrome
                // 124, in an islands app on this stack); Puppeteer's defaults.
                let mut args = vec![
                    "--window-size=1280,900",
                    "--disable-backgrounding-occluded-windows",
                    "--disable-renderer-backgrounding",
                ];
                if !headed {
                    args.push("--headless=new");
                }
                let mut options = serde_json::json!({ "args": args });
                if let Some(binary) = binary {
                    options["binary"] = binary.into();
                }
                serde_json::json!({
                    "browserName": if self == Self::Chrome { "chrome" } else { "MicrosoftEdge" },
                    key: options,
                })
            }
            // WebDriver BiDi on (`webSocketUrl`): how the page's errors are
            // heard (src/devtools.rs).
            Self::Firefox => {
                let args: &[&str] = if headed { &[] } else { &["-headless"] };
                let mut options = serde_json::json!({ "args": args });
                if let Some(binary) = binary {
                    options["binary"] = binary.into();
                }
                serde_json::json!({
                    "browserName": "firefox",
                    "webSocketUrl": true,
                    "moz:firefoxOptions": options,
                })
            }
            Self::Safari => serde_json::json!({ "browserName": binary.unwrap_or("safari") }),
            Self::Iphone | Self::IpadAir => serde_json::json!({
                "browserName": "Safari",
                "platformName": "iOS",
                "safari:useSimulator": true,
                "safari:deviceUDID": device,
            }),
            Self::Android | Self::AndroidTablet => serde_json::json!({
                "browserName": "chrome",
                "goog:chromeOptions": {
                    "androidPackage": "com.android.chrome",
                    "androidDeviceSerial": device,
                },
            }),
            // The app `run.sh` installed and started (`E2E_APP`, its id),
            // attached to as it runs rather than started afresh with its
            // data wiped (chromedriver's `androidUseRunningApp`, as an
            // islands app on this stack found). Its webview's debugging is
            // on in a debug build.
            Self::App => serde_json::json!({
                "browserName": "chrome",
                "goog:chromeOptions": {
                    "androidPackage": crate::device::app_package(),
                    "androidActivity": ".MainActivity",
                    "androidUseRunningApp": true,
                    "androidDeviceSerial": device,
                },
            }),
            Self::IphoneApp | Self::IpadApp => {
                ios_app(device, &crate::device::app_package(), wda_port())
            }
        };
        match json {
            Value::Object(map) => Capabilities::from(map),
            _ => unreachable!("the capabilities are an object"),
        }
    }
}

/// The lane's WebDriverAgent port (`E2E_WDA_PORT`, `e2e/run.sh`): 8200 and
/// the lane's number, clear of Appium's 8100, the chrome lane's Mailpit.
fn wda_port() -> Option<u16> {
    std::env::var("E2E_WDA_PORT").ok()?.parse().ok()
}

/// The iOS app's session, Appium's XCUITest driver on the lane's Simulator
/// `device`. The app `run.sh` installed (`bundle`, `E2E_APP`) started anew
/// by the session even where it runs (`forceAppLaunch`), its data kept
/// (`noReset`), in its webview from the first command (`autoWebview`; wry
/// marks the webview inspectable in a debug build), each context listed
/// with its page's address and app (`fullContextList`, e2e/src/appium.rs).
/// WebDriverAgent on the lane's own port, Appium's default where none is set.
fn ios_app(device: &str, bundle: &str, wda_port: Option<u16>) -> Value {
    let mut caps = serde_json::json!({
        "platformName": "iOS",
        "appium:automationName": "XCUITest",
        "appium:udid": device,
        "appium:bundleId": bundle,
        "appium:noReset": true,
        "appium:forceAppLaunch": true,
        "appium:autoWebview": true,
        "appium:webviewConnectTimeout": 30_000,
        "appium:fullContextList": true,
        "appium:newCommandTimeout": 180,
    });
    if let Some(port) = wda_port {
        caps["appium:wdaLocalPort"] = port.into();
    }
    caps
}

#[cfg(test)]
mod tests {
    use super::{Browser, Screen, Value};

    #[test]
    fn a_low_or_beta_lane_is_its_top_lanes_browser() {
        assert_eq!(Browser::from_name("chrome-low"), Browser::Chrome);
        assert_eq!(Browser::from_name("firefox-beta"), Browser::Firefox);
        assert_eq!(Browser::from_name("ipad-air-low"), Browser::IpadAir);
        assert_eq!(Browser::from_name("android-tablet"), Browser::AndroidTablet);
        assert_eq!(Browser::from_name("safari-beta"), Browser::Safari);
    }

    #[test]
    fn a_low_or_beta_lane_starts_its_own_binary() {
        let caps = Value::from(Browser::Chrome.capabilities(false, "", Some("/old/chrome")));
        assert_eq!(caps["goog:chromeOptions"]["binary"], "/old/chrome");
        assert_eq!(
            caps["goog:chromeOptions"]["args"],
            serde_json::json!([
                "--window-size=1280,900",
                "--disable-backgrounding-occluded-windows",
                "--disable-renderer-backgrounding",
                "--headless=new"
            ]),
            "never backgrounded, headless unless watched"
        );
        let caps = Value::from(Browser::Firefox.capabilities(true, "", None));
        assert_eq!(caps["webSocketUrl"], true, "BiDi on, to hear the page");
        assert_eq!(caps["moz:firefoxOptions"]["args"], serde_json::json!([]));
        let name = |binary| {
            Value::from(Browser::Safari.capabilities(false, "", binary))["browserName"].clone()
        };
        assert_eq!(
            name(Some("Safari Technology Preview")),
            "Safari Technology Preview"
        );
        assert_eq!(name(None), "safari");
    }

    #[test]
    fn a_device_lane_drives_the_device_it_started() {
        let caps = Value::from(Browser::IpadAir.capabilities(false, "UDID-1", None));
        assert_eq!(caps["safari:deviceUDID"], "UDID-1");
        let caps = Value::from(Browser::Android.capabilities(false, "emulator-5560", None));
        assert_eq!(
            caps["goog:chromeOptions"]["androidDeviceSerial"],
            "emulator-5560"
        );
        assert_eq!(Browser::Android.screen(), Some(Screen::Phone));
        assert_eq!(Browser::IpadAir.screen(), Some(Screen::Middle));
        assert_eq!(Browser::Edge.screen(), None);
    }

    /// The iOS app's lanes: the iPhone's and the iPad's, each an app on a
    /// Simulator, the iPad in its own middle layout.
    #[test]
    fn the_ios_app_lanes_are_the_ios_app() {
        assert_eq!(Browser::from_name("app-ios-27"), Browser::IphoneApp);
        assert_eq!(Browser::from_name("app-ipad-27"), Browser::IpadApp);
        assert_eq!(Browser::from_name("app-android-17"), Browser::App);
        for app in [Browser::App, Browser::IphoneApp, Browser::IpadApp] {
            assert!(app.is_app(), "{app:?} an app");
        }
        assert!(!Browser::Iphone.is_app());
        assert!(Browser::IpadApp.is_ios_app() && !Browser::App.is_ios_app());
        assert!(Browser::IphoneApp.is_simulator() && !Browser::IphoneApp.is_safari());
        assert_eq!(Browser::IphoneApp.screen(), Some(Screen::Phone));
        assert_eq!(Browser::IpadApp.screen(), Some(Screen::Middle));
    }

    /// The iOS app's session is Appium's on the lane's Simulator, the app
    /// started anew in its webview, WebDriverAgent on the lane's port.
    #[test]
    fn the_ios_apps_session_is_appiums_on_the_lanes_port() {
        let caps = super::ios_app("UDID-2", "com.example.app", Some(8222));
        assert_eq!(caps["platformName"], "iOS");
        assert_eq!(caps["appium:automationName"], "XCUITest");
        assert_eq!(caps["appium:udid"], "UDID-2");
        assert_eq!(caps["appium:bundleId"], "com.example.app");
        assert_eq!(caps["appium:forceAppLaunch"], true);
        assert_eq!(caps["appium:autoWebview"], true);
        assert_eq!(caps["appium:fullContextList"], true);
        assert_eq!(caps["appium:wdaLocalPort"], 8222);
        let unset = super::ios_app("UDID-2", "com.example.app", None);
        assert!(unset.get("appium:wdaLocalPort").is_none());
    }
}
