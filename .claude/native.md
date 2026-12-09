# Native audit: the starter's own list

Read by `/native-audit`. The app: Tauri 2 around the live site, `src-tauri/`, a crate and lock of its own; the phones' projects are Tauri's, generated into `src-tauri/gen/` (`android/`, `apple/`). The whole description: `docs/architecture.md`, "What Is in the App", the row "The app".

## Native parts

- **The start page** (web, built into the app): `src-tauri/offline/index.html`, handing over to the site once `/up` answers; says whether the internet or the site is down.
- **Links handed to the system** (a bridge in Rust alone): `destination`, `SYSTEM_SCHEMES` and `new_window` in `src-tauri/src/lib.rs`, through `tauri-plugin-opener`.
- **The status bar on Android** (native): `MainActivity.kt` in `src-tauri/gen/android`, `GradientProtection` in the page's `theme-color`, told at each page load by `page_loaded` (`src-tauri/src/lib.rs`), its colour read by `src-tauri/in-page/theme-color.js`; iOS blurs it by itself. The bars' room told to the page by `in-page/bars.js` (`app:bars`, public/js/safe-area.js).
- **The safe areas** (web): `public/js/safe-area.js`, `--safe-area-*` in `style/tailwind.css`.

## The bridge

None: no capabilities file, so the site calls no Tauri command. The app asks the page for its `theme-color` (Android); nothing goes the other way.

## App lanes

- `e2e/run.sh app-android-17` (Android): `e2e/tests/app.rs`, the start page, offline and back.
- `e2e/run.sh app-ios-27` and `app-ipad-27` (the iPhone app, and the same app on an iPad, through Appium): `e2e/tests/app_ios.rs`, the start page handing over, the site paused and back, another site's link going to Safari; first run green, 3 of 3 on each (2026-12-02).
- `e2e/run.sh apps` runs the three one at a time, in a full run's third round on the development Mac (`e2e/full.sh dev`); only on the maintainer's word. What a lane cannot drive: `docs/testing.md`, the checks by hand.

## Calls

- No push, no passkeys, no Web Share in the app yet: each, once wanted, a Tauri plugin plus a capability naming the site's origin (`docs/architecture.md`).
- The plugin's own script for links to a new tab is off (`open_js_links_on_click(false)`): it asked the app over IPC, which the site may not.

## Tried and dropped

`docs/tried-and-dropped.md`.
