// WebKit's own user agent, read by the iOS app's mark at its start
// (app-mark/ios/Sources/AppMarkPlugin.swift), which adds the apps' word
// after it: Tauri and wry can only replace the whole agent.

/* exported agent */

/**
 * @returns {string}
 */
function agent() {
  return navigator.userAgent;
}
