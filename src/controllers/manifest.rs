//! The web manifest (`/manifest.webmanifest`): what a phone needs to put
//! the site on its home screen. The name under the icon, the large icons,
//! the colours of the splash screen and the bars, and `standalone` (opens
//! without the browser's address bar).
//!
//! A route rather than a static file, so nothing in it is written twice:
//! the name is `APP_NAME`, the description the home page's, the colours the
//! shell's constants, and the icons the versioned constants from
//! `paths::assets`, so a changed icon gets a new URL here as everywhere.
//! `no-cache`: browsers recheck it, and it's tiny.

use axum::{
    http::header::{CACHE_CONTROL, CONTENT_TYPE},
    response::IntoResponse,
};
use loco_rs::prelude::*;
use serde_json::{Value, json};

use crate::{
    controllers::home::DESCRIPTION,
    paths::{self, assets},
    views::layout::{APP_NAME, BRAND_HEX, LANG, SHORT_NAME, SURFACE_HEX},
};

/// The manifest as JSON.
#[must_use]
pub fn body() -> Value {
    json!({
        "id": "/",
        "name": APP_NAME,
        "short_name": SHORT_NAME,
        "description": DESCRIPTION,
        "lang": LANG,
        "start_url": "/",
        "scope": "/",
        "icons": [
            {
                "src": assets::favicon::ANDROID_CHROME_192X192_PNG,
                "sizes": "192x192",
                "type": "image/png"
            },
            {
                "src": assets::favicon::ANDROID_CHROME_512X512_PNG,
                "sizes": "512x512",
                "type": "image/png"
            }
        ],
        "theme_color": BRAND_HEX,
        "background_color": SURFACE_HEX,
        "display": "standalone"
    })
}

#[debug_handler]
async fn manifest() -> Result<Response> {
    Ok((
        [
            (CONTENT_TYPE, "application/manifest+json"),
            (CACHE_CONTROL, "no-cache"),
        ],
        body().to_string(),
    )
        .into_response())
}

pub fn routes() -> Routes {
    Routes::new().add(paths::MANIFEST, get(manifest))
}

#[cfg(test)]
mod tests {
    /// The manifest's icons are `any` alone, never `maskable` (as the
    /// sister projects pin it, 2026-12-09): Chrome draws a maskable icon
    /// larger for "Create shortcut" and smaller for "Install", so no one
    /// file fits both, while an `any` icon goes on Chrome's own white tile,
    /// alike for both.
    #[test]
    fn the_manifests_icons_are_never_maskable() {
        let manifest = super::body();
        let icons = manifest["icons"].as_array().cloned().unwrap_or_default();
        assert!(!icons.is_empty(), "the manifest lists no icon");
        for icon in icons {
            assert!(
                icon.get("purpose").is_none_or(|purpose| purpose == "any"),
                "an icon other than `any`: {icon}"
            );
        }
    }
}
