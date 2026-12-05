//! The project's own Loco middlewares, added to the default stack in
//! `Hooks::middlewares` (src/app.rs). Server only.

pub mod cross_site;
pub mod error_page;
pub mod rate_limit;
pub mod request_log;
pub mod timeout;
