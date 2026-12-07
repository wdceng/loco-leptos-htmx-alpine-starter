package com.example.app

import android.content.res.Configuration
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.os.Process
import android.view.View
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.webkit.CookieManager
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.core.graphics.ColorUtils
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.insets.GradientProtection
import androidx.core.view.insets.ProtectionLayout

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

  // Bold text's word on the webview's user agent from its first page, by
  // which the site draws its text a step bolder (BOLD_TEXT_AGENT).
  override fun onWebViewCreate(webView: WebView) {
    this.webView = webView
    webView.settings.userAgentString = boldAgent(webView.settings.userAgentString, resources.configuration)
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
    val protection = GradientProtection(WindowInsetsCompat.Side.TOP, color)
    statusBar = protection
    val layout = ProtectionLayout(this, listOf(protection))
    layout.addView(view, ViewGroup.LayoutParams(MATCH_PARENT, MATCH_PARENT))
    super.setContentView(layout)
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
      view.settings.userAgentString = boldAgent(view.settings.userAgentString, newConfig)
      view.evaluateJavascript(
        "document.documentElement.toggleAttribute('data-bold-text', ${bold(newConfig)})",
        null,
      )
    }
    window.decorView.post { iconsForColor() }
    webView?.postDelayed({ paintStatusBar() }, RESETTLE_MS)
  }

  // Whether the phone's Bold text is on: Android adds 300 to the text's
  // weight then (`fontWeightAdjustment`, Android 12 on), none before.
  private fun bold(config: Configuration): Boolean {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return false
    val adjustment = config.fontWeightAdjustment
    return adjustment != Configuration.FONT_WEIGHT_ADJUSTMENT_UNDEFINED && adjustment >= BOLD_ADJUSTMENT
  }

  // The user agent `agent` with Bold text's word at its end as `config`
  // says, the rest kept (the site's `BOLD_TEXT_AGENT`, src/views/layout.rs).
  private fun boldAgent(agent: String, config: Configuration): String {
    val plain = agent.replace(BOLD_TEXT_AGENT, "")
    return if (bold(config)) plain + BOLD_TEXT_AGENT else plain
  }

  // The clock and icons dark on a light colour and light on a dark one,
  // for the colour the protection shows; none yet, the system's left.
  private fun iconsForColor() {
    if (color == Color.TRANSPARENT) return
    WindowCompat.getInsetsController(window, window.decorView)
      .isAppearanceLightStatusBars = ColorUtils.calculateLuminance(color) > 0.5
  }

  // Called by the app's Rust at every page load (src-tauri/src/lib.rs) and
  // above: the page's `theme-color` tag whose media query matches now, its
  // colour given to the protection. No tag, or anything but #rrggbb, leaves
  // the colour as it was.
  fun paintStatusBar() {
    runOnUiThread {
      webView?.evaluateJavascript(THEME_COLOR) { answer ->
        val hex = answer?.trim('"') ?: return@evaluateJavascript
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
    const val BOLD_TEXT_AGENT = " app-bold-text"
    const val BOLD_ADJUSTMENT = 300
    const val THEME_COLOR =
      "(() => { for (const tag of document.querySelectorAll('meta[name=\"theme-color\"]')) " +
        "{ if (!tag.media || matchMedia(tag.media).matches) return tag.content; } return null; })()"
    val HEX = Regex("^#[0-9a-fA-F]{6}$")
  }
}
