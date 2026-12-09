//! Tauri's plugin build: on an iOS build the Swift package in `ios/` is
//! compiled and linked into the app's library; on any other, nothing. No
//! commands to declare.

fn main() {
    tauri_plugin::Builder::new(&[]).ios_path("ios").build();
}
