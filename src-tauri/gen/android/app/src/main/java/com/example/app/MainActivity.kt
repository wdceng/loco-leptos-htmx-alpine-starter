package com.example.app

import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.os.Process
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.webkit.CookieManager
import android.webkit.RenderProcessGoneDetail
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.lifecycle.Lifecycle
import androidx.core.graphics.ColorUtils
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.insets.GradientProtection
import androidx.core.view.insets.ProtectionLayout
import org.json.JSONObject

// The page's colour behind the status bar, fading out downwards: Android
// draws the bar see-through over an app (edge-to-edge, SDK 35 on), and the
// page scrolled on under the clock. Google's protection for it, the
// counterpart of the iPhone's own blur there (an islands app on this stack,
// 2026-10-29). The colour is the page's own `theme-color`, never a copy
// here (SURFACE_HEX, src/views/layout.rs).
class MainActivity : TauriActivity() {
  private var webView: WebView? = null
  private var statusBar: GradientProtection? = null

  // Transparent, as Android draws it, until the first page says its colour.
  private var color = Color.TRANSPARENT

  // Once: androidx 1.13 sets the system's bars again at every configuration
  // change, a day-night switch among them (activity 1.13.0's notes).
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  // The apps' word on the webview's user agent from its first page, by
  // which the site draws itself as the app's (APP_AGENT), and Bold text's
  // after it, its text a step bolder (BOLD_TEXT_AGENT).
  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    webView.settings.userAgentString = appAgent(webView.settings.userAgentString, resources.configuration)
  }

  // Back with no page left to go back to: the app goes to the background,
  // as Android 12 and up does for an app's first screen, never ended. While
  // a callback is on, Back goes to androidx's dispatcher, where Tauri's
  // `AppPlugin` takes the page back: Android 7 to 12 call this straight
  // from the key. The plugin calls this again with its own callback off
  // once the page can't go back (tauri 2.12.5, AppPlugin.kt). An override,
  // not a callback of its own: an always-on one took Back from the keyboard
  // and the page (an islands app on this stack, 2026-11-19).
  @Deprecated("Called by the system before Android 13, and by Tauri's AppPlugin")
  override fun onBackPressed() {
    if (onBackPressedDispatcher.hasEnabledCallbacks()) {
      super.onBackPressed()
    } else {
      moveTaskToBack(true)
    }
  }

  // The app out of sight: the cookies written to disk, the session's with
  // them (`CookieManager.flush`). The webview writes them on a timer, and
  // an app ended a few seconds after a sign-in came back signed out.
  override fun onStop() {
    super.onStop()
    CookieManager.getInstance().flush()
  }

  // The activity ended for good: the process ended here at once, as Tauri
  // would end it right after, but never through `exit()`, which on Android
  // runs the system libraries' destructors while their threads still run
  // (the WebView's render thread crashed in `libhwui`, 1 run in 10, an
  // islands app on this stack, 2026-11-19). A change Android remakes the
  // activity for (the display size, kept out of `configChanges`) keeps the
  // process: the old webview taken off and destroyed, which Tauri leaves
  // running, hidden, its page still loaded (tauri #16668, open; the probe
  // of 2026-12-07), so the new activity's page is the one left.
  override fun onDestroy() {
    if (!isChangingConfigurations) Process.killProcess(Process.myPid())
    webView?.let { view ->
      (view.parent as? ViewGroup)?.removeView(view)
      view.destroy()
    }
    webView = null
    super.onDestroy()
  }

  // wry hands its webview to setContentView: it goes inside the layout that
  // draws the protection over it, the webview still getting every inset
  // (the gradient takes none, so the site's `--safe-area-top` stays). A
  // protection of its own each time: one belongs to one layout only.
  override fun setContentView(view: View?) {
    if (view == null) {
      super.setContentView(view)
      return
    }
    (view.parent as? ViewGroup)?.removeView(view)
    (view as? WebView)?.let { guarded(it) }
    val protection = GradientProtection(WindowInsetsCompat.Side.TOP, color)
    statusBar = protection
    val layout = ProtectionLayout(this, listOf(protection))
    layout.addView(view, ViewGroup.LayoutParams(MATCH_PARENT, MATCH_PARENT))
    // The bars' room heard as the layout is handed it, and passed on
    // unchanged (`heardBars`).
    ViewCompat.setOnApplyWindowInsetsListener(layout) { _, insets ->
      heardBars(insets)
      insets
    }
    super.setContentView(layout)
  }

  // wry's client wrapped once its webview is set up (wry sets its client
  // after `onWebViewCreate`, before this), so a dead renderer comes to
  // [survived] (`RenderGuard`).
  private fun guarded(view: WebView) {
    val client = view.webViewClient
    if (client is RenderGuard) return
    view.webViewClient = RenderGuard(client) { gone, detail -> survived(gone, detail) }
  }

  // The page's renderer gone (`onRenderProcessGone`): the dead webview taken
  // off and destroyed, as Android's guide asks, and the app started again on
  // its start page, wry making a webview only at an activity's start; in the
  // background, where Android starts no screen, the app ends quietly. Once a
  // minute at most: a page that crashes again ends the app as before, the
  // guide's warning (developer.android.com, Termination Handling API; as an
  // islands app on this stack, 2026-11-23).
  private fun survived(view: WebView, detail: RenderProcessGoneDetail): Boolean {
    // An earlier activity's webview, should one outlive `onDestroy`: taken
    // off alone, the current activity's guard, told of the same renderer,
    // starting the app again.
    if (isDestroyed || view !== webView) {
      (view.parent as? ViewGroup)?.removeView(view)
      view.destroy()
      return true
    }
    val kept = getSharedPreferences(KEPT, MODE_PRIVATE)
    val now = System.currentTimeMillis()
    if (now - kept.getLong(RESTARTED_AT, 0L) in 0 until RESTART_WITHIN_MS) return false
    kept.edit().putLong(RESTARTED_AT, now).commit()
    Log.w(TAG, "renderer gone, crashed ${detail.didCrash()}: the app starts again")
    CookieManager.getInstance().flush()
    (view.parent as? ViewGroup)?.removeView(view)
    view.destroy()
    webView = null
    if (lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)) {
      packageManager.getLaunchIntentForPackage(packageName)?.let {
        startActivity(it.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK))
      }
    }
    Process.killProcess(Process.myPid())
    return true
  }

  // The room the webview's page keeps clear on each side, in CSS pixels, as
  // the layout is handed it: the bars' and, on a phone on its side, the
  // camera's.
  private data class Room(val top: Float, val bottom: Float, val left: Float, val right: Float)

  private var bars: Room? = null

  private fun heardBars(insets: WindowInsetsCompat) {
    val room = insets.getInsets(
      WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
    )
    val density = resources.displayMetrics.density
    val now = Room(
      top = room.top / density,
      bottom = room.bottom / density,
      left = room.left / density,
      right = room.right / density,
    )
    if (now == bars) return
    bars = now
    tellBars()
  }

  // The bars told to the page (public/js/safe-area.js, `app:bars`), at every
  // change and every page load: a webview under 144 hands the page no
  // `env(safe-area-inset-*)`, and a phone that never updates its webview
  // still keeps clear of its bars, the sides too, a turned phone's camera
  // (as an islands app on this stack, 2026-11-23).
  private fun tellBars() {
    val (top, bottom, left, right) = bars ?: return
    runOnUiThread {
      inPage("bars", "$top", "$bottom", "$left", "$right")
    }
  }

  // A turn, a day-night switch, the text's size or Bold text: androidx sets
  // the system's bars for the scheme, the status bar's icons too. Those are
  // set back from the colour already shown at once (a turn at night left
  // light icons on the white page), then from the page once the webview has
  // taken its new size and scheme.
  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    // The text's size followed in place (the manifest's `fontScale`): the
    // webview reads it only at its making (Chromium's `AwSettings`). Bold
    // text it never reads: its word on the user agent for the next pages,
    // and the open page marked at once, since a move in place keeps <html>.
    webView?.let { view ->
      view.settings.textZoom = (newConfig.fontScale * 100).toInt()
      view.settings.userAgentString = appAgent(view.settings.userAgentString, newConfig)
      inPage("boldText", "${bold(newConfig)}")
    }
    window.decorView.post { iconsForColor() }
    webView?.postDelayed({ paintStatusBar() }, RESETTLE_MS)
  }

  // Whether the phone's Bold text is on: Android adds 300 to the text's
  // weight then (`fontWeightAdjustment`).
  private fun bold(config: Configuration): Boolean {
    val adjustment = config.fontWeightAdjustment
    return adjustment != Configuration.FONT_WEIGHT_ADJUSTMENT_UNDEFINED && adjustment >= BOLD_ADJUSTMENT
  }

  // The user agent `agent` with the apps' word, then Bold text's at its end
  // as `config` says, the rest kept (the site's `APP_AGENT` and
  // `BOLD_TEXT_AGENT`, src/views/layout.rs).
  private fun appAgent(agent: String, config: Configuration): String {
    val plain = agent.replace(BOLD_TEXT_AGENT, "").replace(APP_AGENT, "")
    return plain + APP_AGENT + if (bold(config)) BOLD_TEXT_AGENT else ""
  }

  // The clock and icons dark on a light colour and light on a dark one,
  // for the colour the protection shows; none yet, the system's left.
  private fun iconsForColor() {
    if (color == Color.TRANSPARENT) return
    WindowCompat.getInsetsController(window, window.decorView)
      .isAppearanceLightStatusBars = ColorUtils.calculateLuminance(color) > 0.5
  }

  // Called by the app's Rust at every page load (src-tauri/src/lib.rs,
  // `page_loaded`), handed the scripts run in the page (src-tauri/in-page/).
  fun pageLoaded(handed: String) {
    val json = JSONObject(handed)
    scripts = json.keys().asSequence().associateWith { json.getString(it) }
    paintStatusBar()
    tellBars()
  }

  // The scripts run in the page, by name, each an expression whose value is
  // its function, handed by the app's Rust at every page load.
  private var scripts: Map<String, String> = emptyMap()

  // The page's script `name` called with `args`, each already JSON, its
  // answer, JSON's, handed to `then`. Nothing run before the Rust handed the
  // scripts, nor with no webview. On the UI thread, as the webview asks.
  private fun inPage(name: String, vararg args: String, then: ((String?) -> Unit)? = null) {
    val view = webView ?: return
    val script = scripts[name] ?: return
    view.evaluateJavascript("$script(${args.joinToString(", ")})", then)
  }

  // At every page load and above: the page's `theme-color` tag whose media
  // query matches now, its colour given to the protection. No tag, or
  // anything but #rrggbb, leaves the colour as it was.
  private fun paintStatusBar() {
    runOnUiThread {
      inPage("themeColor") { answer ->
        val hex = answer?.trim('"') ?: return@inPage
        if (HEX.matches(hex)) {
          color = Color.parseColor(hex)
          statusBar?.setColor(color)
          // Android sets the icons by the system's scheme, not the page's.
          iconsForColor()
        }
      }
    }
  }

  private companion object {
    const val RESETTLE_MS = 300L
    const val APP_AGENT = " oxisle-app"
    const val BOLD_TEXT_AGENT = " app-bold-text"
    const val BOLD_ADJUSTMENT = 300
    // When the app last started again over a dead renderer, and how long
    // before it may again (`survived`), in the app's own preferences.
    const val KEPT = "kept"
    const val RESTARTED_AT = "restartedAt"
    const val RESTART_WITHIN_MS = 60_000L
    // The app's own lines in Android's log.
    const val TAG = "app"
    val HEX = Regex("^#[0-9a-fA-F]{6}$")
  }
}
