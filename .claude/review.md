# The starter's names for /review

## 1 One-job drift

[docs/one-job.md](../docs/one-job.md), `tests/one_job.rs`; helpers `render_page`, `Notice`, `FIELD`, `TITLE` (`src/views/classes.rs`), `paths::assets`, `sql::pool`, `settings::is_local`, `hashing`, `Page::answer_with`.

## 2: nothing of the starter's own beyond the skill

## 3 Bugs

`hx-sync="this:drop"`, `open = true`; `sqlx::query!` on `sql::pool`, `sql::write`; English; `paths::assets`; `src/islands.rs`, `--split`; `e2e/run.sh`, `ci/*.sh`, `src-tauri/*.sh`, `tools/`.

## 4 Security

[docs/security.md](../docs/security.md); `Signed`, `Admin` (`src/controllers/signed.rs`); the `CrossSite` layer (`src/middleware/cross_site.rs`); `site_bucket`, `auth_bucket`, `files_bucket`.

## 5 Leaks

`Job`, `HELPERS` (`src/islands.rs`); `$$dispose` (`public/js/htmx-islands.js`); `run.sh`, `screens.sh`, `links.sh`, `ci/run.sh`, `ci/watch.sh`.

## 6 Hypermedia (HDA), htmx and Alpine under the CSP

`public/js/htmx-islands.js`, `public/js/safe-area.js`; `hx-boost:inherited` (`src/views/layout.rs`). The data answers: `DATA_ANSWERS` in `tests/one_job.rs` (the web manifest, Loco's unmounted auth API, two files' tests as a JSON caller); no island reads JSON (`DATA_READERS`); both guarded by `data_answers_stay_in_their_homes`. The full loads' home: [docs/architecture.md](../docs/architecture.md), "Moves in place".

## 7 Accessibility

`Navigation`; `tap_target!` (`src/views/classes.rs`, `every_small_link_is_a_tap_target`); `PageMeta::refused`.

## 8 Performance

The WASM budget: [docs/development.md](../docs/development.md), WASM size; the `hydrate` build's dependencies and `web-sys` features; `#[island(lazy)]`.

## 9 Async

[docs/async.md](../docs/async.md); `hashing`; `sql::write`; `uploads::Place`, `in_turn`; spawns at boot: `maintenance.rs`, `rate_limit.rs`, `deploy_checks.rs`.

## 10 Depth and props

`.into_any()` in `src/views/layout.rs`.

## 11 Policy and pages

`tests/config.rs`, `config/dev-server.yaml` beside `config/staging.yaml`; `src/controllers/llms.rs`; `PUBLIC_PAGES` (`src/controllers/public_pages.rs`).

## 12 Docs

`docs/architecture.md`; `docs/dev-server.md`, `docs/staging.md`, `docs/production.md`; `docs/decisions.md`.

## 13 Tests

The `e2e` skill, a browser change's tests in its hash's `ci-lane` note; the app's lanes `app-android-17`, `app-ios-27`, `app-ipad-27`, named by their system (`apps` runs the three); `tests/scripts.rs` for the scripts.

## 14 Rust's own guarantees

`Password` (`src/hashing.rs`), `Role`, `Event`, `PasswordTry`, `Checked`, `Confirmed`, `Admin`; the workspace's lints (`Cargo.toml`, every crate, `every_crate_takes_the_one_list_of_lints`), a silenced warning an `#[expect]` with its reason; the server's modules behind `ssr` (`src/lib.rs`).

## 15 Axum

`uploads.rs` and its limit.

## 16 A framework's own tool

`src/maintenance.rs`, `LazyLock`, `src/uploads.rs`; no background workers.

## 17 One fact drawn twice

`group-data-*`, `aria-busy` with `busy:`, `BUTTON`; `BusyForm`'s `htmx:finally:request`; no `hx-select-oob` yet.

## Incidents

- 2026-11-11: Leptos's `debounce` kept a closure with the root owner each keystroke; `HELPERS` refuses it.
