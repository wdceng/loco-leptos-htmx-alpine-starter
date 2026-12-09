# Test coverage: the starter's own list

Read by `/test-coverage`. The whole testing doc: `docs/testing.md`. The test machine and its repo: `CLAUDE.local.md`.

## Workspaces

- The root (`Cargo.toml`, `migration/` a member): `cargo nextest run`, the server's unit and request tests in `tests/`, the guards in `tests/one_job.rs`, the config in `tests/config.rs`.
- The app: `src-tauri/` (its own lock), its tests in `src-tauri/src/lib.rs`.
- The browser tests: `e2e/` (its own lock), the helpers in `e2e/src/`, the tests in `e2e/tests/`.

## Lanes and bars

- The script: `e2e/run.sh`, its header names every lane and bar (`desktop`, `phones`, `tablets`, `main`, `high` with `all` its old name, `low`, `beta`, `app-android-17`, `app-ios-27`, `app-ipad-27`, `apps`); a full run's halves over two Macs, `e2e/full.sh`.
- Each lane's files: `target/e2e/<lane>/` (`server.log`, `nextest.txt`, `skipped.txt`, `failures/`).
- The results log: on the test machine, named in `CLAUDE.local.md`.

## Floors

The low bar (`docs/testing.md`, "The Low Bar"): Chrome 124, Firefox 128, Safari on iOS 17.5, Chrome 124 on Android 15. The apps: `src-tauri/tauri.conf.json` and the generated projects in `src-tauri/gen/`.

## Parts

- The islands: `src/islands.rs`, `src/islands/` (`dialogs.rs`, `shrink.rs`, `waiting.rs`).
- The views: `src/views/`, the mails in `src/views/mail.rs`.
- The stylesheet: `style/tailwind.css`.
- The hand-written JS: `public/js/`, its unit tests in `tests/js/` (`npm test`); the app's start page `src-tauri/offline/index.html`.
- The scripts' own tests: `tests/scripts.rs`, in the suite.
- The scripts: `e2e/run.sh`, `e2e/full.sh` (a full run's half) and the throwaway site it shares with the scan (`e2e/lib/site.sh`), `security/scan.sh`, `tools/upstream.sh`, `src-tauri/{app-for,devices,links,screens,linux}.sh`, `src-tauri/opaque.swift` (a build script).
- The native files: `MainActivity.kt` in `src-tauri/gen/android`; the rest of `gen/` is Tauri's.
- The config: `config/*.yaml`, `src-tauri/tauri.conf.json`, the Android manifest; no `capabilities/`.

## Scans

- `security/scan.sh` (`security/README.md`): ZAP 2.17.0's plan, signed in as an admin and attacking, and Nuclei v3.11.1 in Docker, the templates at v10.5.2, against a throwaway site (`e2e/lib/site.sh`); ZAP's plan `security/zap.yaml`, Nuclei's `security/nuclei.yaml`. Its own attacks: five forged cross-site posts to `/forgot`, each with the answer it must get, and the server log's count of the refusals. Reports in `target/security/`; the passive baseline's last run 2026-12-01, green; the plan's first run under way (2026-12-02).

## None here

- Shaders: none.
- Native unit tests: none.
- The app lanes (`e2e/run.sh apps`: `app-android-17`, `app-ios-27`, `app-ipad-27`, named `app`, `app-ios`, `app-ipad` until 2026-12-09) only on the maintainer's word; first run 2026-12-02, all green (`app` 5, `app-ios` 3, `app-ipad` 3).
- Push, widgets, extensions: none.

## Hand checks

`docs/testing.md`, "Manual Testing".

## Maps so far

None yet.
