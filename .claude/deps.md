# Dependency check: the starter's own list

Read by `/deps-check`. Three workspaces, each with its own lock: the root (`Cargo.lock`), the app (`src-tauri/Cargo.lock`), the browser tests (`e2e/Cargo.lock`). The update rules: `docs/prerequisites.md`, "Updates".

## Stacks

- `/loco-deps-check`: Loco with SQLite alone (no `db-postgres`, no `compression`), its mailer, sessions of the app's own (no JWT mounted).
- `/leptos-deps-check`: Leptos islands, `--split`, `leptos_axum`; cargo-leptos.
- `/htmx-deps-check`: `public/vendor/htmx-*.min.js`, with `hx-alpine-compat` and `hx-preload`.
- `/alpine-deps-check`: `public/vendor/alpinejs-csp-*.min.js`, no plugin.
- `/tauri-deps-check`: `src-tauri/`, with `tauri-plugin-opener`; the Android and iOS projects in `src-tauri/gen/`.

## Watched

- `sqlx`: the app's own queries (`sqlx::query!` on `sql::pool`), beside Sea-ORM's; its version is the one Sea-ORM asks for.
- `lettre`: the mail's boot checks (`src/settings.rs`, `src/deploy_checks.rs`) and Loco's mailer.
- `image`: the avatar (`src/uploads.rs`), its decoding limits.
- `icu_normalizer`, `idna`: a name in NFC (`users::composed`), an address's domain in ASCII (`users::normalized_email`); both already built for validator, lettre and url.
- `tower_governor`, `governor`: the rate limits (`src/middleware/rate_limit.rs`).
- `thirtyfour`: the browser tests (`e2e/`).
- **leptos-rs/leptos#4907** (WebKit never uses `HydrationScripts`' `.wasm` preload, so Safari and the iOS app download it twice on a cold load): closed as not planned 2026-12-06, no workaround here (`src/views/layout.rs`). Ends when WebKit fixes bug 236009.

## Accepted advisories

One `###` part a kind; `security/advisories.mjs` reads `### npm` alone.

### Cargo

In `.cargo/audit.toml`, each with its reason:

- RUSTSEC-2024-0436, `paste` (via Leptos): unmaintained, compile-time only. Ends with a Leptos release that drops it.

### npm

npm has no ignore file: `security/advisories.mjs` reads the ids below, green while only these remain:

- GHSA-ghv9-86vm-4v8m, GHSA-m6qr-m48x-3xhh and GHSA-w3gc-668g-rf8f, `cross-spawn` 7.0.6 (via ESLint, a lint tool alone): command and argument injection on Windows. Our lint runs on Macs and spawns no batch file. Ends with 7.1.2 (released 2026-11-29, qualifies 2026-12-13; 7.1.1 already fixes all three, one end kept with the sister projects, the maintainer's call 2026-12-09).
- GHSA-3924-r96c-gp9w, `minimatch` 11.0.8 (via ESLint), low: a proto key bypasses its shared cache's weighting. The lint matches our own file patterns alone. Ends with 11.0.10 (released 2026-11-30, qualifies 2026-12-14).

### Allowed warnings

Which `cargo audit` prints and passes (`security/advisories.mjs` keeps them in its output):

- Unmaintained, the root lock: `chrono` (RUSTSEC-2026-0543) and `chrono-tz` (RUSTSEC-2026-0555), ours, the nightly restart's; `unsafe-libyaml` (RUSTSEC-2024-0449), through Loco's `serde_yaml_ng` and the config tests' `serde_yaml`. No fix; each ends when its user leaves it.
- Unmaintained or unsound, the app's lock, its Linux build alone: `proc-macro-error` (RUSTSEC-2024-0370) and `glib` 0.18.5 unsound (RUSTSEC-2024-0429), through Tauri's gtk-rs 0.18; `zbus_names`, `zvariant`, `zvariant_derive` (RUSTSEC-2026-0371, -0370, -0372), through `tauri-plugin-opener`'s zbus. End with Tauri and the plugin on newer gtk-rs and zbus.

### Yanked

In all three locks:

- `pin-project-lite` 0.2.17: ends with 0.2.19 (released 2026-12-02, qualifies 2026-12-16).
- `serde`, `serde_core`, `serde_derive` 1.0.229: end with 1.0.230 (released 2026-12-08, qualifies 2026-12-22).

## Ignores gone

Each out of `.cargo/audit.toml`, the day and why, so a returning id is known:

- RUSTSEC-2026-0173, `proc-macro-error2` (via `leptos_macro`), unmaintained: gone 2026-11-06, Leptos no longer pulled it in.
- RUSTSEC-2023-0071, `rsa`, timing side-channel, and RUSTSEC-2026-0387, `crypto-bigint` 0.5, timing variability, both through jsonwebtoken in Loco's `auth`: gone 2026-11-09, the crates left with jsonwebtoken on Loco 1.3.1.
- RUSTSEC-2026-0459, `libsqlite3-sys` 0.37.0 (via sqlx-sqlite 0.9.0), stale memory beside a crafted `-wal`: accepted 2026-11-11, gone 2026-12-02 with `libsqlite3-sys` 0.40.0.

## Workarounds

- **sqlx #4434** (a connection a full disk left inside a transaction): fixed in sqlx 0.9.1 (#4473), taken 2026-12-01, `close_stuck` gone. Its test stays: `a_transaction_sqlite_ended_leaves_the_connection_writing` (`tests/models/sql_pool.rs`).
- **tower-http #744** (`ServeDir` answers 500 for a name too long for the system, ENAMETOOLONG; 0.7.1 knows NotFound, PermissionDenied and NotADirectory alone): `files` in `src/controllers/not_found.rs` answers it with the miss. Canary: `serve_dir_alone_still_answers_a_name_too_long_with_a_500` (same file). Merged 2026-09-30, unreleased at 0.7.1; ends with the tower-http release that has it.
- **tower_governor #65** (a sub-second wait rounded down to 0, so `Retry-After: 0`): `too_many_requests` in `src/middleware/rate_limit.rs` adds a second. Its test, `a_wait_under_a_second_is_never_zero` (same file), passes either way, so the fix is watched by hand. Open on 2026-12-10; ends with the tower_governor release that rounds up, then the added second goes.
- **htmx #4147 and #4182** (`parseHTMLUnsafe` dropping Leptos's comments, then refused by older Chrome): `delete Document.parseHTMLUnsafe` in `public/js/htmx-islands.js`. #4182 fixed in htmx 4.0.2, taken 2026-12-01; ends once Chrome 156 is below the low bar.
- **leptos-rs/leptos#5024** (a lazy island whose chunk fails to load hung the islands script, every island after it asleep): `leptos` and `leptos_macro` 0.9.0-rc1 vendored with the fix (`vendor/`, `Cargo.toml`'s `[patch.crates-io]`). Canaries: `without_a_lazy_islands_chunk_the_islands_after_it_wake` (`e2e/tests/blocked.rs`) and `the_islands_loader_goes_on_past_an_island_that_fails` (`tests/requests/home.rs`). Ends with a Leptos release that has it.
- **tauri #16668** (Android's activity remade, its old webview and page left running): `onDestroy` destroys it (`MainActivity.kt` in `src-tauri/gen/android`). Its test: `a_display_size_change_leaves_one_page` (`e2e/tests/app.rs`). Ends with a Tauri release that destroys it itself (its notes read; the test passes either way).
- **htmx #4193** (the history state wiped): `keep_scroll` merges `htmx: true` (`HTMX_KEY`, `src/islands.rs`); `e2e/tests/moves.rs` checks it. Ends with a release that has #4198.

## Last run

None yet.
