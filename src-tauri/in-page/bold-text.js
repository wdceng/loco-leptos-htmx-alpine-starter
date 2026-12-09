// The open page marked for the phone's Bold text, or the mark taken off
// (`data-bold-text` on <html>, style/tailwind.css), at the change itself:
// a move in place keeps <html>, so the user agent's word reaches only the
// next page loaded (MainActivity.kt, `onConfigurationChanged`).

/* exported boldText */

/**
 * @param {boolean} on
 */
function boldText(on) {
  document.documentElement.toggleAttribute("data-bold-text", on);
}
