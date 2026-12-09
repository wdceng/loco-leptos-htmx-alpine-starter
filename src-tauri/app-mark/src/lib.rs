//! The iOS app's mark: the Swift object in `ios/Sources/AppMarkPlugin.swift`
//! registered with Tauri, which hands it the webview once it is made; it
//! adds the apps' word to the webview's user agent. On every other platform
//! the plugin is empty: Android's word is MainActivity.kt's.

use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_app_mark);

/// The plugin, for the app's builder.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    let builder = Builder::new("app-mark");
    #[cfg(target_os = "ios")]
    let builder = builder.setup(|_app, api| {
        api.register_ios_plugin(init_plugin_app_mark)?;
        Ok(())
    });
    builder.build()
}
