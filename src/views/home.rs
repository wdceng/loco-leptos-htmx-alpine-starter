//! Home page. Server-rendered: a plain `#[component]`, not an island, so
//! none of it reaches the browser bundle but the `IslandsCheck` island.

use leptos::prelude::*;

use crate::{
    islands::IslandsCheck,
    views::layout::{APP_NAME, LEAD, TITLE},
};

/// What the app does for its visitor, in a line: the line under the home
/// page's heading, and its title before the app's name, as search results
/// show it (controllers/home.rs). A `TODO` left in it refuses production's
/// boot (src/deploy_checks.rs).
pub const TAGLINE: &str = "TODO: what the app does for its visitor, in a line.";

/// Landing page content, rendered inside the shell's <main>.
#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <h1 class=TITLE>{APP_NAME}</h1>
        <p class=LEAD>{TAGLINE}</p>
        <IslandsCheck/>
    }
}
