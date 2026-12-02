//! The browser tests, one binary (Cargo.toml, `autotests`): each file here
//! a module by feature, its tests named `<file>::<test>`.

mod accounts;
mod app;
mod app_ios;
mod blocked;
mod boot;
mod health;
mod limits;
mod memory;
mod moves;
mod parts;
mod waiting;
