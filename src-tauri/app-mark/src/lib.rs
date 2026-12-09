//! The iOS app's mark: the Swift object in `ios/Sources/AppMarkPlugin.swift`
//! registered with Tauri, which hands it the webview once it is made, and
//! handed the in-page script that reads WebKit's own user agent
//! (`src-tauri/in-page/agent.js`); it adds the apps' word after it. On
//! every other platform the plugin is empty: Android's word is
//! MainActivity.kt's.

use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_app_mark);

/// The plugin, for the app's builder, with `agent`, the in-page script
/// whose value is WebKit's user agent (the app's `in_page::Script::Agent`).
pub fn init<R: Runtime>(agent: String) -> TauriPlugin<R> {
    let builder = Builder::new("app-mark");
    #[cfg(target_os = "ios")]
    let builder = builder.setup(move |_app, api| {
        let plugin = api.register_ios_plugin(init_plugin_app_mark)?;
        plugin.run_mobile_plugin::<serde_json::Value>(
            "mark",
            serde_json::json!({ "script": agent }),
        )?;
        Ok(())
    });
    #[cfg(not(target_os = "ios"))]
    drop(agent);
    builder.build()
}
