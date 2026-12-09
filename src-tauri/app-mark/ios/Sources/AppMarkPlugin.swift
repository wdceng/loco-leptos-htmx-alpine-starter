import Tauri
import WebKit

/// The iOS app's mark (the maintainer's call, 2026-12-09): the apps' word
/// added to the webview's user agent, by which the site draws itself as the
/// app's (`data-app`, its text following Dynamic Type, no pinch).
/// Android's MainActivity.kt does the same. No Bold text word: WebKit draws
/// the system font's text bolder by itself (decisions.md, 2026-12-07).
///
/// WebKit's own agent is read from the page, the word after it
/// (`customUserAgent`): Apple's `applicationNameForUserAgent` adds a word
/// too, but only before the webview is made, which wry does. Tauri hands
/// the webview here after the start page's load has begun, so the start
/// page waits for the word before it opens the site (offline/start.js,
/// `named`).
class AppMarkPlugin: Plugin {
  /// The apps' word, the site's `APP_AGENT` (src/views/layout.rs; a test in
  /// tests/one_job.rs holds the copies the same).
  private static let appAgent = " oxisle-app"

  /// The webview, once Tauri has made it: named.
  override func load(webview: WKWebView) {
    webview.evaluateJavaScript("navigator.userAgent") { [weak webview] agent, _ in
      guard let webview = webview, let agent = agent as? String,
        !agent.contains(AppMarkPlugin.appAgent)
      else { return }
      webview.customUserAgent = agent + AppMarkPlugin.appAgent
    }
  }
}

@_cdecl("init_plugin_app_mark")
func initPlugin() -> Plugin {
  AppMarkPlugin()
}
