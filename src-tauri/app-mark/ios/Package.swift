// swift-tools-version:5.7
// The iOS app's mark, built by Tauri's plugin build into the app's library
// (build.rs).

import PackageDescription

let package = Package(
    name: "tauri-plugin-app-mark",
    // The app's iOS floor, by its string: `.v26` needs a newer swift-tools-version.
    platforms: [
        .iOS("26.0")
    ],
    products: [
        .library(name: "tauri-plugin-app-mark", type: .static, targets: ["tauri-plugin-app-mark"])
    ],
    dependencies: [
        .package(name: "Tauri", path: "../.tauri/tauri-api")
    ],
    targets: [
        .target(
            name: "tauri-plugin-app-mark",
            dependencies: [
                .byName(name: "Tauri")
            ],
            path: "Sources"
        )
    ]
)
