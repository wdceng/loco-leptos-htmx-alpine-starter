// The page's `theme-color` whose media query matches now (the site's two,
// the day's and the night's), for the Android app's status bar
// (MainActivity.kt, `paintStatusBar`). None where no tag matches.

/* exported themeColor */

/**
 * @returns {string | null}
 */
function themeColor() {
  for (const tag of document.querySelectorAll('meta[name="theme-color"]')) {
    if (
      tag instanceof HTMLMetaElement &&
      (!tag.media || matchMedia(tag.media).matches)
    ) {
      return tag.content;
    }
  }
  return null;
}
