// The room the Android app's bars and a turned phone's camera take on each
// side, in CSS pixels, told to the page (public/js/safe-area.js,
// `app:bars`): a webview under 144 hands the page no
// `env(safe-area-inset-*)`. As an islands app on this stack tells it.

/* exported bars */

/**
 * @param {number} top
 * @param {number} bottom
 * @param {number} left
 * @param {number} right
 */
function bars(top, bottom, left, right) {
  window.dispatchEvent(
    new CustomEvent("app:bars", { detail: { top, bottom, left, right } })
  );
}
