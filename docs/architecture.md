# Architecture and Decisions

Why things are built the way they are. To get started, read `README.md`
instead.

Versions: Loco 1.3, Leptos 0.9 (release candidate), Sea-ORM 2.0, Tailwind v4, and stable Rust
1.100 or newer (edition 2024): cargo 1.100 holds the two weeks
(`.cargo/config.toml`), above the 1.94 Loco 1.3 and Sea-ORM 2.0.4 need.

## One Crate, Two Builds

The crate builds twice: natively with `ssr` as the Loco server, and for
`wasm32-unknown-unknown` with `hydrate` as the small browser bundle that
wakes the islands.

Server-only crates (Loco, tokio, axum, Sea-ORM, the rate limiter) are
`optional` in `Cargo.toml`, pulled in by `ssr` only. Server-only modules in
`src/lib.rs` sit behind `#[cfg(feature = "ssr")]`. If something won't
compile for wasm32, it leaked past that gate, which is why CI builds the
browser half alone.

## How a Page Is Served

1. Loco's router gets the request. Controller routes win. The rest falls
   through to the app's own fallback, `src/controllers/not_found.rs`, which
   serves the files or a real 404.
2. Loco's middleware runs on everything, the fallback too. Routes and misses
   also pass a rate limit; static files pass a generous one of their own
   when deployed.
3. `src/controllers/home.rs` builds a `PageMeta` and calls `render_page` in
   `src/render.rs`.
4. `render_page` makes a nonce, streams the shell (`src/views/layout.rs`)
   around the page and sets the page's CSP with that nonce.
5. The browser loads `/pkg/app.js` and the wasm, and `hydrate_islands()` in
   `src/lib.rs` wakes only the `#[island]` components. There's no
   client-side router, so every navigation is a full request.

Leptos meets Loco in `src/app.rs` and `src/render.rs`. In `app.rs`,
`after_context` starts Leptos's task executor. leptos_axum only does that in
its own router helper, which we skip because Loco owns the routes.
`after_context` also loads `LeptosOptions` from `[package.metadata.leptos]`
in `Cargo.toml` or the `LEPTOS_*` variables into Loco's shared store for
the controllers.

## The Stack

**Rust + Loco** - Rails-style framework on Axum and tower, generated from
the Rest API starter (`loco new`: "Rest API (with DB and user auth)",
SQLite, async jobs, no assets). That's Loco's SaaS starter code minus the
Tera pages, which Leptos replaces. Loco brings per-environment YAML config,
the middleware stack, Sea-ORM with migrations, the users model, the
mailer, workers, the CLI (`start`, `routes`, `middleware`, `doctor`, `db`,
`task`) and tracing. Loco controllers own every URL: each page controller
renders one Leptos page. The starter's JWT API under `/api/auth` stays
compiled but unmounted: sign-in is a cookie session through the pages.

**Leptos (islands mode)** - Views are type-checked Rust components rendered
to HTML on the server. Pages are static HTML by default. Only `#[island]`
components hydrate, so the wasm holds just those, not the whole site: the
template's `Navigation` on every page, with its dialogs, its shrink and its
waiting line (`src/islands/`), and the lazy `IslandsCheck` on the home page
(`islands` feature, `hydrate_islands()` in `src/lib.rs`,
`<HydrationScripts options islands=true/>` in the shell).

**Tailwind CSS v4** - Utility classes in `view!` macros. cargo-leptos runs
the standalone Tailwind binary, so there's no Node or npm. Only classes you
use reach the stylesheet, which sits next to the islands bundle. The look
is Tailwind's own default: its font stack, its palette, its reset, so the
template carries no one's brand. The role tokens in `style/tailwind.css`
(`primary`, `surface`, `ink`, `ink-muted`, `danger`, `on-primary`,
`on-danger`, `veil`) point at that palette. Views use only the tokens,
never a scale step like `gray-600` (guarded), so a new look changes those
lines, not the views.

**Hashed asset names** - `LEPTOS_HASH_FILES=true cargo leptos build --release --split`
names the bundle and stylesheet by content hash and writes `hash.txt`, which
`src/assets.rs` reads at boot to link them. Production's one-year cache
depends on it, so every release is built this way. `Cargo.toml` leaves
hashing off on purpose: the watch loop only hashes its first build, then
goes stale.

Release builds also set `LEPTOS_SITE_ROOT=target/site-release`, which
cargo-leptos reads over `site-root` in `Cargo.toml`. cargo-leptos empties
its site folder at the start of every build, so a release build into
`target/site` would replace the watch loop's files with hashed ones. Kept
apart, the two never touch each other's files. `hash.txt` doesn't move: it
goes next to the binary, whatever the site folder. Locally,
`config/development.yaml` reads the same variable for its `static` folder,
so a release binary run with it serves its own files.

**Lazy islands** - `#[island(lazy)]` puts an island in a wasm chunk of its
own, which a split loader (`__wasm_split.<hash>.js`) fetches only on a page
that renders it. Every cargo-leptos command carries `--split`: cargo-leptos
reads it from the command line only, never from `Cargo.toml`. Without it the
main script imports `__wasm_split_placeholder__`, a module no browser can
load, so not one island runs. `src/assets.rs` refuses to boot that build,
and one whose main script names a loader the site folder lacks.
cargo-leptos 0.3.12 or newer: 0.3.11 got hashed split names wrong in two
ways (`development.md`, "Lazy islands"). The home page's `IslandsCheck`
keeps the split path in use, so every build and browser test builds it. A lazy island
whose chunk fails to load (a bad network, a blocker) stays asleep alone,
its failure said in the console, the islands after it waking: Leptos's own
loader panicked and hung its islands script, fixed in the vendored `leptos`
and `leptos_macro` (`decisions.md`, 2026-11-25).

**Moves in place (htmx 4, Alpine)** - A move swaps the region alone, the
header, `<main>` and the footer; what is outside it (the head's scripts,
`Navigation`, the loading bar, the failed move's line) lives for the whole
visit, so a page loads whole only where something outside the region must
change or no page came: a new build, an answer that is no page of the
site's, Back with no answer. The shell's `#page` region boosts
every link and form in it (`hx-boost`), so htmx fetches the next page and
swaps its region in: no reload, the islands bundle stays loaded. Every
status the app answers with a page (400, 403, 404, 405, 408, 413, 415, 500)
shows in the region too. htmx, its preload and Alpine extensions, and
Alpine's CSP build are vendored byte for byte in `public/vendor/`, versioned
like every public file. Leptos is 0.9's release candidate, whose island
loader has a timeout for when Chrome gives no idle time. Two glues:
`public/js/htmx-islands.js` wakes the islands htmx swaps in, frees the
ones it takes out, hands htmx the links and forms put in later, which
htmx 4 boosts only once processed (and
works around Chrome's `parseHTMLUnsafe` losing the comments Leptos
hydrates by, htmx #4147, by removing it, so htmx parses with DOMParser),
and htmx's Alpine extension
does the same for Alpine. What a swap needs beyond htmx is the
`Navigation` island, ported from the project this template shares its
stack with:

- the focus on `<main>` and the new title read out by a live region (htmx
  sets the title only after `htmx:after:swap`, so it's read a tick later);
- the scroll on Back and Forward, kept in each history entry;
- a newer build (`X-Build` against the page's `<meta name="build">`)
  loads the page plainly, so an old wasm never meets a new page's islands;
- a status the app never sends as a page (a gateway's 502, the 429)
  loads plainly, so a click never does nothing;
- no page at all (the network gone, htmx's time run out) leaves the page
  as it was and says so in a line under the header, read out, gone at
  the next move or when a move's page arrives (`src/islands/waiting.rs`);
  Back with no answer reloads.

While a move waits, Back's too, a bar across the top of the screen shows
200 ms in (`#page-loading`): the stylesheet draws it on htmx's request
class, with no script. It and the failed move's line live outside the region, as
`Navigation` does.

**An Alpine event sent at `htmx:after:settle` goes unheard.** htmx 4 fires
the settle before its Alpine extension sets up what the swap brought
(it flushes at `htmx:after:swap`, which htmx 4.0.1 fires after every
task's settle); send it a frame later (found by the project this template
shares its stack with, 2026-11-08).

A page answered to a post keeps the browser's address (`HX-Push-Url:
false`, `src/render.rs`). The page title is written as escaped text, never
a child view, whose `<!>` marker showed in the tab in dev builds. Checked
in Chrome on 2026-10-18: swaps, a lazy island swapped in, focus and
announcement, Back's scroll, a 404, a deploy, a refused form, a 502.

**An island freed as it leaves** - Leptos 0.9 keeps an island's state
and owner behind `$$dispose` on its `<leptos-island>` element (#4953), and
only its own router calls it. htmx swaps here, so `htmx-islands.js` does:
its MutationObserver calls `$$dispose` once for every island off the page
when it looks, outer first, as Leptos's router does; one a swap moves
within one task (a morph, `hx-preserve`) is back by then and kept. The
island's `on_cleanup` runs then, where it removes its window listeners. A
lazy island swapped out while its chunk loads is freed once it has
hydrated, when htmx swapped it in; one the first page load brought stays
until the next full load, a rare case. `e2e/tests/memory.rs` watches
`IslandsCheck` freed and `Navigation` kept.

**No Leptos timer helper in an island.** Leptos 0.9 hands the callback of
`set_timeout`, `set_interval`, `request_animation_frame` and
`request_idle_callback` to the owner current at the call; in islands mode
that is the root, kept as long as the tab, so a call per scroll or per move
would stay in memory for the visit. A job scheduled again and again makes
its callback once (`Job`, `src/islands.rs`), and a test there refuses the
helpers.

cargo-leptos doesn't hash anything in `public/`, so `build.rs` versions
every file there itself, at compile time: a hash of each file's bytes
(FNV-1a, no new crate), written as one Rust constant per file in modules
that follow the folders (`paths::assets::favicon::APPLE_TOUCH_ICON_PNG =
"/favicon/apple-touch-icon.png?v=<hash>"`). Rust code links files only
through those constants, so a renamed or removed file fails the compile,
and the links test fails on a page that links a `public/` file as a plain
string. If the stylesheet names a `public/` file (a self-hosted font, say),
it carries the `?v=` written out; a test in `src/paths.rs` fails with the
value to paste when that file changes.
The web manifest is a route (`src/controllers/manifest.rs`), built from
`APP_NAME`, the home page's description, `SURFACE_HEX` and `BRAND_HEX`, and
the icon constants. Cargo reruns the script when anything in `public/`
changes, is added or is removed, new folders included, and
`watch-additional-files` in `Cargo.toml` makes the watch loop rebuild the
server too. The binary and `site/` of a deploy come from the same checkout,
so the hashes always match the files served; no hash file is needed. The
one address without a version is `/favicon.ico` at the root: browsers ask
for it by that name, and only when a page links no icon, which ours do.

**SQLite** - Sea-ORM over SQLx, SQLite driver only (Loco's `db-postgres`
feature off, so `sqlx-postgres` is never built). Each environment has its
own `app_<env>.sqlite`: `?mode=rwc` in the URL creates it, `auto_migrate`
applies the schema at boot. Loco 1.3 sets the PRAGMAs on every connection
of the pool: WAL, `synchronous = NORMAL`, foreign keys on, 5 s busy
timeout, and its cache and size limits. Foreign keys on, an account's rows
(sessions, sign-ins, events) go with it by `ON DELETE CASCADE`, no delete
by hand. **The wait for a pooled connection is `connect_timeout` plus the
busy timeout:** 500 ms + 5 s since Loco 1.3.1, so a busy database waits
rather than fails at once. The `-wal` and `-shm` files are part of the database, so
back up with `sqlite3 <file> ".backup <copy>"`, never by copying the file
alone.

## Browsers

Two bars: the top bar is the current browsers; the low bar is the oldest
the template supports, about 30 months back (the maintainer's call,
2026-10-19). A new CSS or JavaScript feature is checked against the low
bar, and one it lacks gets a fallback (`@supports`, a Tailwind variant),
never a sniffed browser. The lanes that test them: `docs/testing.md`,
"The Low Bar".

| Browser | Low bar | Why that version |
|---|---|---|
| desktop Chrome | 124 (Apr 2024) | Android 15's Chrome, the same floor as the phones; 114 drew no ring nor backdrop (Tailwind's empty `var()` fallbacks on registered properties), as an islands app on this stack found (2026-11-21; here since 2026-12-08) |
| Firefox | 128 (Jul 2024) | Tailwind v4's floor |
| iOS | 17.5 (May 2024) | last iOS 17 |
| Android | 15, Chrome 124 (Apr 2024) | Android 14's Chrome is 113, before popovers |

## Sea-ORM and SQLx

Both, each for its own job, on one connection pool.

| | Sea-ORM | SQLx |
|---|---|---|
| For | Loco's plumbing | the app's own data |
| Connection | opens it (`ctx.db`) | borrows its pool: `sql::pool(&ctx)` (`src/sql.rs`) |
| Schema | the migrations (`migration/`) | none, it reads the migrated schema |
| Queries | Loco's own: the users/auth model, the test harness's reset | everything the app adds: `query!`, `query_as!`, `query_scalar!` |
| Transactions | its own, `db.begin()` | `sql::write`: `BEGIN IMMEDIATE` |
| Checked | Rust types, but the SQL is built at runtime | the SQL itself, at compile time, against the real schema |
| Tools | `cargo loco db migrate`, `auto_migrate` at boot, `cargo loco generate` | `ci/prepare.sh`, the `.sqlx/` cache |

Why both:

- Sea-ORM is how Loco works: `ctx.db`, migrations, generators, auth and the
  test harness all go through it. Dropping it means fighting the framework,
  and the users model is starter code that stays as generated.
- `query!` turns a wrong column, table or type into a `cargo check` error,
  before any test runs. Raw SQL through Sea-ORM isn't checked at all, and
  real queries (search, counts per filter, full-text search) are awkward in
  its query builder.
- One pool, so both get Loco's PRAGMAs and SQLite's single writer isn't
  fought over by two pools.

Rules:

- **`sqlx` stays at the version Sea-ORM uses** (0.9.1 with Sea-ORM 2.0.4).
  A second `sqlx` would be a different `SqlitePool` type, so `src/sql.rs`
  stops compiling. After a Sea-ORM upgrade, `cargo tree -i sqlx` shows one
  version.
- **Only the macros:** `query!`, `query_as!`, `query_scalar!`. Never
  runtime `sqlx::query("…")` or SQL built with `format!`. Values are bound,
  never interpolated.
- **One transaction, one library.** A Sea-ORM transaction and a SQLx
  transaction are never the same transaction.
- **A new table or column:** a migration, `cargo loco db migrate`, then
  `ci/prepare.sh` (`development.md`), which prepares over every target
  against a copy of the development database. Only then does
  `query!` see it. `.sqlx/` is committed, so builds without a database
  (CI, the server build) check the queries offline. Migrate before the
  first `query!` on a new table is written: `cargo loco db migrate`
  compiles the app, and a query the cache doesn't know fails that build.
- **SQLite reports few types for expressions.** `COUNT(*)`, `MAX(...)`,
  `CASE` and `json_each` columns come back nullable or loosely typed, so
  name the type: `AS "total!: i64"` (not null), `AS "name?"` (nullable).
- **Never export `DATABASE_URL`.** Every config reads it, `test.yaml` too,
  so an exported one sends `cargo test` to that database, and the test
  harness wipes it. Set it on the `prepare` command only.
- `tests/models/sql_pool.rs` pins that SQLx reads what Sea-ORM wrote, with a
  real `query_scalar!`, so the cache is in use from the start.
- **Once the app has dozens of `query!` calls, move them into a crate of
  their own** (a `db` crate next to this one). Every recompile re-expands
  every `query!` in the crate, so with the queries next to the pages, each
  page edit in `cargo leptos watch` pays for all of them. In their own crate
  they only recompile when the SQL changes.

## What Is in the App

"From" says where an area comes from: Loco's Rest API starter as generated,
or this template. Nothing the starter generated was removed except the
nine Tera mail templates (`src/mailers/auth/*/*.t`), replaced by Leptos and
`format!` with the same content. Where the
template changed a starter file, the column names the change.

| Area | From | Where | Notes |
|------|------|-------|-------|
| Pages | This template | `src/controllers/home.rs`, `src/controllers/robots.rs`, `src/controllers/llms.rs`, `src/controllers/sitemap.rs`, `src/controllers/public_pages.rs`, `src/controllers/manifest.rs`, `src/controllers/security_txt.rs`, `src/controllers/reset.rs`, `src/controllers/verify.rs`, `src/views/` | `/` renders `views/home.rs` in the shell (`views/layout.rs`) through `render.rs`, which adds the CSP nonce. `PageMeta.robots` adds `<meta name="robots">` per page: `noindex` on the 404 and error pages, none on the home page. `PageMeta.canonical` adds `<link rel="canonical">` where a page names one, and `PageMeta.structured` a JSON-LD block escaped by `json_ld`: the home page's `WebSite`, the site's name for search. Every page carries its link preview (Open Graph and X's card): the title, the description, `og:url` absolute from `server.host` without the query, and the picture once an app sets `OG_IMAGE`. htmx 4.0.1 keeps only a swapped page's title, so every GET's page also carries its canonical and `og:url` in two htmx partials at the body's end (`moved_head`): a move in place, and Back or Forward, take the first page's out of the head and put the new page's in. `/robots.txt` is plain text: `Allow: /` and the sitemap's address in production, `Disallow: /` elsewhere. `/sitemap.xml` and `/llms.txt` list the public pages (`PUBLIC_PAGES`), each address absolute from `server.host`; `/llms.txt` describes the site for AI assistants in Markdown (llmstxt.org): `APP_NAME`, the home page's description and the pages. Add a line to `PUBLIC_PAGES` for every public page. `/manifest.webmanifest` is the web manifest, a route built from `APP_NAME`, the colours and the versioned icon constants, sent `no-cache`. `/.well-known/security.txt` (RFC 9116) names `settings.security.contact`, with an `Expires` 180 days ahead of every answer. `/login` signs in and out, `/register` signs up, `/forgot` mails a reset link, `/reset` is the password-reset page, `/verify` the welcome mail's verification page, whose button verifies (`docs/security.md`), and without a token the form that sends the mail again |
| Health | Loco | Loco, via `AppRoutes::with_default_routes()` in `src/app.rs` | `/_ping`, `/_health` and `/_readiness`, the last two checking the database and queue. Rate limited like any route |
| The app | This template | `src-tauri/`, `src/controllers/up.rs` | A Tauri 2 window on the live site, for macOS, Windows, Linux, iOS, iPadOS and Android, a crate and lock of its own, installing from macOS 14.5, iOS 26 and Android 15 (`decisions.md`, 2026-12-08). Linux is built inside Docker (`src-tauri/linux.sh`): Tauri's Linux bundlers run only there. The desktops start it from `main.rs`, the phones from `run` in `lib.rs`; the phones' Xcode and Gradle projects are Tauri's, generated into `gen/`. It opens a start page built into the app (`src-tauri/offline/index.html`), which hands over to the site once `/up` answers `ok`, and until then says whether the internet or the site is down. `/up` exists beside Loco's `/_ping` because the start page is another origin: it answers with `Access-Control-Allow-Origin: *`, `no-store`. No capabilities file: the site gets no Tauri command. An address the page follows that is not the site's goes to the system and the page stays: a `tel:`, `mailto:` or `sms:` to its app (another app's own scheme added to `SYSTEM_SCHEMES` first), another site to the browser (the site's origin read from the app's CSP `connect-src`; Cloudflare's challenge frame stays). A scheme the app doesn't name (`SYSTEM_SCHEMES`), `file:` or `intent:`, goes nowhere. The window is built in `run` (`"create": false` in `tauri.conf.json`) so `on_navigation` can hand it over (`destination`), through `tauri-plugin-opener` from Rust alone. The plugin's own script for links to a new tab is off (`open_js_links_on_click(false)`): it asked the app over IPC, which the site may not, and such a link did nothing; it now navigates like any other. What the phones' webviews lack, seen in an islands app on this stack: neither has Web Push or a service worker; Web Share exists on iOS's, not Android's; a passkey inside Android's WebView needs the app to turn it on and the site to name the app in `/.well-known/assetlinks.json`. A store app needs something the site can't do (push first), each such feature a Tauri plugin plus a capability naming the site's origin. Any script on the site's pages may then call what the capability allows, so the app reads what a page hands it first, held to the site's own shapes before a phone keeps or shows it (a name `[a-z-]`, a path the site's own, a count bounded, short words with no control character), and a tap opens the site from the app's own config, never an address the page names. On Android a scrolled page no longer runs on under the see-through status bar: Google's `GradientProtection` paints the page's `theme-color` there, fading down (`MainActivity.kt` in `gen/android`, told at each page load by `page_loaded`, which hands it the scripts it runs in the page: each a function in a file of `src-tauri/in-page/`, linted and unit-tested, never a string in the Kotlin, `src/in_page.rs`), the page told the bars' room on each side too (`app:bars`, `--app-inset-*` in style/tailwind.css, the larger of it and `env(safe-area-inset-*)`), since a webview under 144 gives the page no safe-area insets, the clock and icons light on a dark colour and dark on a light one, and the system's buttons at the foot follow a day-night switch (androidx's `enableEdgeToEdge`, set again at every configuration change since activity 1.13); iOS blurs it by itself. Android's backup and its transfer to a new phone are off (`allowBackup`, `res/xml/data_extraction_rules.xml`): the webview keeps the session. Android's activity (`MainActivity.kt`): a page's renderer that crashes or is ended for memory no longer takes the app with it: wry's webview client is wrapped (`RenderGuard.kt`), the dead webview destroyed and the app started again on its start page, once a minute at most (wry#1901); Back goes to androidx's dispatcher, where Tauri's `AppPlugin` takes the page back, on every version (Android 15 through the manifest's `enableOnBackInvokedCallback`, 16 by default), and Back with no page left sends the app to the background (`onBackPressed` once the plugin's callback is off); its cookies written to disk when it goes out of sight (`CookieManager.flush` in `onStop`), so a sign-in survives a quick end; its process ended in `onDestroy` (`Process.killProcess`), never through `exit()`, whose destructors crashed the WebView's render thread; where a change remakes it instead (the display size, kept out of `configChanges`), its old webview destroyed there, which Tauri leaves running (tauri #16668); the text's size and Bold text followed in place (`fontScale`, `fontWeightAdjustment` in `configChanges`, the webview's text zoom set in `onConfigurationChanged`, since it reads the size only at its making), the page kept, and Bold text drawn by the site: its word at the end of the webview's user agent (`BOLD_TEXT_AGENT`, read by `render_page`), each page then marked `data-bold-text` on `<html>` and its weights a step up (style/tailwind.css), the open page marked by the activity at the change, since a move in place keeps `<html>`; on the iPhone WebKit bolds the system font's text itself, so it sends no word (while the site keeps the system font); the methods Rust calls over JNI kept in the release build (`proguard-rules.pro`). Both apps add their word to the webview's user agent (`APP_AGENT`, Android's activity and the iOS app's plugin, `src-tauri/app-mark/`), by which the site draws `data-app` on `<html>`, a viewport with no pinch and on iOS the text following Dynamic Type; every page says `Vary: User-Agent`. The launch, Android's window and splash and the iPhone's launch screen, is the start page's white, by day and at night. Tests in `src-tauri/src/lib.rs` hold the keep rule, the manifest's Back and the launch's colour. Unsigned on desktops. Commands: `development.md`, "The app" |
| Users and auth | Loco starter's users model; the pages, the sessions, the auth bucket, the password hashing, the sign-in's equal answers, and the password, name and email rules checked first are this template's | `src/models/users.rs`, `src/models/sessions.rs`, `src/controllers/login.rs`, `account.rs`, `register.rs`, `forgot.rs`, `reset.rs`, `verify.rs`, `signed.rs`, `src/hashing.rs` | Pages: the account page (the browsers signed in, a new password, the account deleted, the password asked once the last proof is 15 minutes old), sign in and out, sign up, forgot, reset, verify, a new welcome mail; the posts that take a password or mail an address share the auth bucket, the second step's code its own (`settings.rate_limit.second_step`). A cookie session per sign-in, 12 hours (`Signed`). Argon2id off the async threads, four at once; every refused sign-in the same page after one hash (a dummy one for an unknown email); unverified accounts refused; passwords 8 to 128 characters, names 2 to 100, each refused with its reason; no email address in any log line. Loco's JSON API (`src/controllers/auth.rs`, `/api/auth`, JWT) compiled, not mounted |
| Not found | This template | `src/controllers/not_found.rs`, `src/views/not_found.rs` | The router's fallback. Serves the `static` block's folder with its cache header, and anything else as a 404 with `no-store`: the not-found page for an HTML request, one line of text otherwise |
| Cross-site posts | This template | `src/middleware/cross_site.rs` | tower-http's `CsrfLayer` on every route, inside the rate limit (a refused post spends a token) and the error pages: a post another site's page sent (`Sec-Fetch-Site`, or an `Origin` not our host where an old browser sends none) is a 403, the site's error page for a browser, logged by its route's pattern. A safe method, or neither header, passes |
| Error pages | This template | `src/middleware/error_page.rs`, `src/views/error.rs` | A layer right outside `timeout_request` and `cross_site`. When a request accepts HTML and isn't under `/api/`, an error answer without an HTML body (Loco's JSON 500, the empty 405 and 408, the JSON 400, 413 and 415) becomes the Leptos error page: same status, original headers kept (`Allow`), page CSP, `no-store`. Everything else keeps Loco's answer |
| Mail | Loco starter's mailer and wording; the rendering, sender setting and link origin are this template's | `src/mailers/auth.rs`, `src/views/mail.rs` | The welcome, the reset link, the sign-in code, wrong codes, wrong passwords asked again and a password changed (the magic link's only from the unmounted API), sent over the SMTP in `config/<env>.yaml` through Loco's sender (`send_now`, its failure logged by kind and code alone, never the server's text, which can name the recipient), within 5 s, after the answer in a task a stop waits for (`after::answer_first`). No name a visitor typed goes in a mail. The mails to unverified addresses share one bucket for the whole site (`settings.rate_limit.mail`). The HTML part is a Leptos component: checked at compile time, every value escaped. Subject and text are `format!`. The sender, `settings.mail.from`, is parsed at boot the way the mailer parses it. Links start with `server.host` |
| Background | Loco starter | `src/workers/`, `src/tasks/` | Starter examples: a download worker and a `user_create` CLI task |
| Deploy checks | This template | `src/deploy_checks.rs` | At boot. Production refuses a secret that is set but empty or `replace_me`. Staging and production log in to SMTP once in the background and log the result, sending nothing |
| Nightly restart | This template | `src/maintenance.rs` | Staging and production stop once a day (`settings.nightly_restart`), systemd starts them again. Never in development or test |
| Migrations | Loco starter | `migration/` | Sea-ORM migrations, applied at boot (`auto_migrate: true`) |
| Own queries | This template | `src/sql.rs`, `.sqlx/` | SQLx on Sea-ORM's pool, checked at compile time ("Sea-ORM and SQLx") |
| Config | Loco starter (development, test, production); `staging.yaml` (production's shape), `dev-server.yaml` and the typed settings are this template's | `config/<env>.yaml` | Typed settings (`rate_limit`, `file_rate_limit`, `security`, `mail`, `nightly_restart`, `uploads`) in `src/settings.rs` |

## Security

`cargo loco middleware` shows which Loco middlewares are on for the current
`LOCO_ENV`.

### Reverse Proxy and the Visitor IP

Loco speaks plain HTTP. TLS and compression are the reverse proxy's job, so
the `compression` middleware is off.

The reference deployment (`production.md`) is Cloudflare in front of Caddy,
so `config/staging.yaml` and `config/production.yaml` set
`remote_ip.source: CfConnectingIp` and the rate limiter keys on the same
header. Loco 1.3 trusts exactly one source, with no list of trusted proxies.

It's set in config, not code, but it's enforced: the limiter won't boot a
deployed environment keyed on the TCP peer, which behind a proxy is the
proxy. For another proxy, change `remote_ip.source` and extend `KeySource`
in `src/middleware/rate_limit.rs` (see "Without Cloudflare" in
`production.md`). `tests/config.rs` and the limiter's tests pin the current
mapping.

### Layers

| Layer | Implementation | Provided by | Status |
|-------|----------------|-------------|--------|
| Security headers | `secure_headers` with the `github` preset and overrides, plus a per-page nonce CSP (below) | Loco + this project | on |
| Request body limit | `limit_payload`, 64 KB on every route but the avatar's upload, whose own `DefaultBodyLimit` takes 10 MB. API calls are a few hundred bytes, Loco's default is 2 MB. A bigger body gets a 413 before any handler parses it | Loco | on |
| Request timeout | `timeout_request`, 15 s everywhere, an upload its own 110 s (`TimeLimit`, `src/middleware/timeout.rs`, in Loco's place under its name and config; the upload form waits 115 s in the browser). A hung handler gets a 408 instead of holding a connection. Under the reference CDN's 125 s origin limit (Cloudflare's 524 page, 2026-12-05) | This template, on Loco's | on |
| Panic isolation | `catch_panic` middleware | Loco | on (Loco default) |
| Static files, ETag | The app's own fallback, inside the whole middleware stack, plus Loco's `etag` | Loco + this project | on |
| Authentication | A cookie session per sign-in (`src/models/sessions.rs`); passwords hashed, e-mail verification and reset tokens by Loco's users model; no JWT, Loco's API unmounted | Loco + this project | on |
| Secrets | `MAILER_*` (host, user, password, sender) come from the environment. Production and staging have no defaults and won't boot without them; production refuses one that is empty or still `replace_me` too (`src/deploy_checks.rs`). The dev server has public mail placeholders, so it boots without a mail account. No config has a JWT key. Deployed, the app logs in to SMTP once at start, in the background: a wrong account is a warning in the journal, never a refused boot. The production deploy chain stops before building when `secrets.production.env` is missing or has `replace_me` left | this project | on |
| Outbound TLS (mailer) | Loco's mailer is `lettre` with RusTLS | Loco | on |
| Rate limiting | `rate_limit` middleware (`src/middleware/rate_limit.rs`), since Loco has none. A `tower_governor` token bucket per visitor IP, or per /64 network for IPv6 so one machine can't rotate addresses. Keyed like Loco's `remote_ip`: `CF-Connecting-IP` behind the reference CDN, the TCP peer locally. Tuned per environment in `settings.rate_limit`. Misses get their own bucket with the same numbers. Static files get a generous bucket of their own on staging and production (`settings.file_rate_limit`, `rate_limit::files_bucket`): 300 at once, then 10 a second, which no person reaches, only a script pulling the same files over and over. Off in development and test. The 429 is an HTML page with `Retry-After`, rounded up so it's never 0, linking the stylesheet resolved at boot. The auth forms' posts share a second bucket (`rate_limit::auth_limited`, `settings.rate_limit.auth`) because they mail any address (sign-up, forgot, a new welcome mail) or take a password (sign-in). Deployed, it allows ten posts at once, then one per 30 s, inside the site-wide limit. The second step's code has its own (`code_limited`, `settings.rate_limit.second_step`). A post another site sent spends a token before it is refused. The mails to unverified addresses share one bucket for the whole site (`mail_allowed`, `settings.rate_limit.mail`): a hundred, then one a minute | this project | on |

Not used:

- `cors`: no cross-origin callers; `/up` sends its own
  `Access-Control-Allow-Origin: *` (the app's start page, below).
- `static` and `fallback`: Loco's file serving and welcome page. `src/app.rs`
  takes both out and puts the app's own fallback first.
- `powered_by`: Loco's `X-Powered-By` middleware turns itself off when
  `server.ident` is `""`, as in all six configs.

### HTTP Security Headers

Two sources, both in `config/*.yaml`.

**Static headers** come from Loco's `secure_headers` middleware under
`server.middlewares`. The `github` preset sets Content-Security-Policy,
Strict-Transport-Security, X-Content-Type-Options, X-Frame-Options,
X-Download-Options, X-Permitted-Cross-Domain-Policies and X-Xss-Protection.
Seven overrides apply everywhere, an eighth on staging and the dev server:

| Header | Why it's an override |
|--------|----------------------|
| X-Frame-Options | Preset says `sameorigin`. `DENY` matches the CSP's `frame-ancestors 'none'` |
| Strict-Transport-Security | Preset sends a bare `max-age`. Ours is the preload form, `max-age=31536000; includeSubDomains; preload`. The `preload` token is harmless until the apex domain is submitted at https://hstspreload.org, a one-time step once every subdomain serves https. Behind a CDN the zone's HSTS setting overwrites it at the edge, so keep them equal. A header scan then shows the zone's value |
| Referrer-Policy | Added: `strict-origin-when-cross-origin` |
| Permissions-Policy | Added: camera, microphone, geolocation off |
| Cross-Origin-Opener-Policy | Added: `same-origin` |
| Cross-Origin-Resource-Policy | Added: `same-origin`, so the app's files load only on its own pages |
| Cross-Origin-Embedder-Policy | Added: `require-corp`, as pages load nothing cross-origin. With COOP this gives cross-origin isolation, the Spectre-class defence. An embed from another domain (map, video, payment widget) would need CORP or CORS opt-in, or this header dropped |
| X-Robots-Tag | Staging and dev-server only: `noindex, nofollow`, so a test copy stays out of search results even through an inbound link. `robots.txt` already disallows crawling there |

**The page CSP** is a template in `settings.security.content_security_policy`,
filled per request by `render_page`. Leptos stamps a nonce on every inline
script it emits (the islands loader, the dev live-reload hook), and the same
nonce goes into `script-src 'self' 'nonce-…' 'wasm-unsafe-eval'`, so
`'unsafe-inline'` isn't needed. The policy starts at `default-src 'none'` and lists each
resource kind the page uses: scripts, styles, images, fonts, the manifest,
fetches. Anything new stays blocked until its directive is added on purpose.

Loco's middleware only adds a header the response lacks, so the page CSP
wins on pages, the not-found and error pages included. Everything else
(the JSON API, files, `robots.txt`, `llms.txt`, the not-found line, the
429 page) gets the
`Content-Security-Policy` override under `secure_headers`:
`default-src 'none'`, only the app's own stylesheet, images and fonts, no
scripts, no framing. It replaces the `github` preset's CSP, which allows
scripts from any https origin and inline styles.

Development and test add the `cargo leptos watch` websocket to the page
CSP's `connect-src`. Staging and production are identical.

**The config canary**: `tests/config.rs` loads all six configs and pins,
per environment, the headers, fallback CSP, timeout, body limit, rate limit,
cache policy and the whole page CSP.

## Environments

| `LOCO_ENV` | Database | Secrets | Static files | Detail |
|------------|----------|---------|--------------|--------|
| `development` | `app_development.sqlite` in the repo | defaults in the file | `target/site`, `no-cache` | `development.md` |
| `test` | `app_test.sqlite`, recreated per run | defaults in the file | none | `testing.md` |
| `e2e` | `target/e2e/<lane>/app_e2e.sqlite`, fresh per run | defaults in the file | `target/e2e/site`, `no-cache`, must exist | `testing.md`, "Browser tests" |
| `dev-server` | `/var/lib/app-dev/app_dev-server.sqlite` (`StateDirectory`) | mail placeholders the environment may override | as staging | `dev-server.md` |
| `staging` | `/var/lib/app-stg/app_staging.sqlite` (`StateDirectory`) | required from the environment, as production | `site/`, 60 s, adds `X-Robots-Tag: noindex, nofollow` | `staging.md` |
| `production` | `/var/lib/app-prod/app_production.sqlite` (`StateDirectory`) | required from the environment | `site/`, one year, immutable (needs the `LEPTOS_HASH_FILES=true` build) | `production.md` |

Secrets are environment variables, read by the `get_env` helper in the
YAML. Loco loads no `.env` file. Getting them to the process is the
deploy's job: each environment has its own
`secrets.dev-server.env`, `secrets.staging.env` or
`secrets.production.env` in the repo root, each copied from its
`.example` beside it (the one place every key is explained),
git-ignored, uploaded by every deploy as a root-only `secrets.env` that
systemd loads before it drops to the service user. Mail links use `server.host`
as written, with no bind port added (locally the port is part of it):
`server.host` in `config/<env>.yaml` is the public origin, an optional
`HOST=` in the unit overriding it.

The server has two Cargo profiles in `Cargo.toml`. `release` is for staging
and production, fully optimised with fat LTO. `dev-server` inherits it for
the dev server alone, linking with thin LTO in parallel and building
incrementally, stripped as release is. The browser half always uses
`wasm-release`.

## Nightly Restart

A fresh process every day is cheap insurance against whatever a
long-running one piles up.

`src/maintenance.rs` is spawned once per server start from
`Hooks::after_routes` in `src/app.rs`, not `after_context`, which Loco's CLI
runs before the logger is up and `create_app` runs again. It reads
`settings.nightly_restart` (`enable`, `hour`, `zone`). An unknown zone or an
hour above 23 fails the boot. It sleeps until the next `hour` o'clock in
`zone`, then sends SIGTERM to its own process.

That's what `systemctl stop` sends, so Loco shuts down gracefully: no new
connections, requests in flight finish, `on_shutdown` runs, the work after
the answers gets 15 s (`App::serve`, `src/after.rs`), exit status 0.
`Restart=always` in the systemd unit (`production.md`) starts it again.
Without that, the stop is just a stop. Without signals, or if raising one
fails, the task exits the process directly.

Development and test never restart, whatever the config says. The stop
would kill `cargo leptos watch` with nothing to restart it, and tests boot
the app inside the test process. The shipped configs keep it off there too,
and `tests/config.rs` pins that.

Daylight saving is handled. A time that doesn't exist on the spring-forward
night makes the loop wait an hour and look again. One that happens twice in
autumn takes the later.

## The Checks

A task's checks are `ci/check.sh` (`development.md`, "Lint and Format"),
its runs `ci/run.sh` (`testing.md`, "The runs at a hash"). The workflow
kept for a project that turns Actions on is listed once, in `testing.md`,
"CI".

`cargo loco` here is a cargo alias (`loco = "run --"` in
`.cargo/config.toml`) for the app binary, not the `loco` CLI. You only need
the CLI for `loco new`, which is done.

## Conventions

- Database queries the app adds use SQLx's `query!` on `sql::pool(&ctx)`.
  Loco's own models stay on Sea-ORM. The rules are in "Sea-ORM and SQLx".
- Make a component an `#[island]` only if it really needs the browser.
  Everything else stays a server-rendered `#[component]`.
- Islands go in `src/islands.rs`, the only module in `lib.rs` without an
  `ssr` gate, since both halves compile it. Everything under `views/` is
  server only. Check both halves: `ci/check.sh`.
- Keep an island a thin wrapper and pass content in as `children`, which
  render on the server only and stay out of the wasm. `style/tailwind.css`
  sets Leptos's `<leptos-island>` / `<leptos-children>` wrappers to
  `display: contents` so they don't disturb grid or flex layouts.
- The surface and primary colours are repeated as hex in `SURFACE_HEX` and
  `BRAND_HEX` (`src/views/layout.rs`), which the `theme-color` tag and the
  web manifest use. Change them with `style/tailwind.css`.
- No `style=` attributes: the CSP is `style-src 'self'`, and the request
  test fails on one. With `default-src 'none'`, a new resource kind (video,
  iframe, worker) needs its own directive in all six configs before it
  loads.
- The document shell is `shell` in `src/views/layout.rs`. Pages fill only
  `<main>`. Per-page values travel in `PageMeta`. `APP_NAME` there is the
  one place the app's display name lives. The head already has favicons, the
  manifest, `theme-color` and the home-screen tags. The viewport has
  `viewport-fit=cover`: the page reaches the glass, and what stands at a
  side keeps clear of a phone's camera by the safe-area insets
  (development.md, "Phones: safe areas and browser bars"). Open Graph tags wait for a
  1200×630 image.
- Everything in `public/` is copied into `site/` and served, in production
  with a one-year cache. Every file is versioned for you (`?v=<hash>`,
  "Hashed asset names"): link it from Rust through `src/paths.rs`, never as
  a string. No `.DS_Store` or scratch files.
- Every page a browser can get is Leptos: the pages, the 404, the error
  page and the 429. No HTML is written by hand or built in Rust strings.
  The error page and the 429 share `Notice` (`src/views/layout.rs`), their
  words from `wording` (`src/views/error.rs`); the
  429 is its own document (`src/views/too_many_requests.rs`), rendered once
  per limiter at boot, without the shell's scripts, because it goes out
  under the strict fallback CSP. It uses the shell's `BODY` and `COLUMN`
  constants, so its classes can't drift.
- No static `404.html`: a miss always gets the rendered not-found page.
  Loco's own `static` check also wants such a file, but this app replaces
  that middleware, and its own boot check only requires the site folder.
- Mails: the HTML part is a Leptos component in `src/views/mail.rs`,
  rendered with `mail::document`, and sent through Loco's sender
  (`send_now`, `src/mailers/auth.rs`).
  Subject and text are `format!`. No Tera mail templates: they fail only at
  send time, and Loco's Tera escapes only files named `.html`, `.htm` or
  `.xml`. Keep one text node per paragraph (`format!` inside `{}`), so no
  `<!>` hydration markers end up in the mail.
- Don't hand-edit the generated Sea-ORM entities in
  `src/models/_entities/`. Model logic goes in `src/models/*.rs`.
- A config change to policy (headers, timeout, rate limit, cache, CSP)
  must update `tests/config.rs` too.
- Async work: which Tokio tool for which job, where each is used, and its
  gotchas: `docs/async.md`.

## Known Gaps

- A request that reaches the origin directly, around the CDN, can forge
  `CF-Connecting-IP` until the firewall from `production.md` is set up.
- The mails link to pages, `/reset?token=…` and `/verify?token=…`
  (`src/controllers/reset.rs`, `verify.rs`): a plain form, the token in a
  query rather than Loco's `#token`, which a server-rendered page can't
  read, answered with `no-referrer` and `no-store`.
  `tests/requests/links.rs` requests both.
- Addresses are strings: links, asset paths and the mail links compile
  whatever they say. `tests/requests/links.rs` checks every one the pages,
  the manifest, the stylesheet and the mails use, so a renamed file or a
  dead link fails a test instead of reaching a visitor.
- The `ts-rs` TypeScript export in `src/dtos/` is commented out until a
  TypeScript consumer exists.

## Crates

Loco already brings the HTTP middleware (tower-http), the mailer (lettre +
RusTLS), tracing setup and config loading, so none of that is declared
here.

**Declared by Loco's Rest API starter**

| Crate | Purpose |
|-------|---------|
| `loco-rs` | The framework, default features (`auth`, `cli`, `with-db`, `db-sqlite`, `worker`, `cache_inmem`) |
| `axum` | Handler and router types in controllers |
| `serde` / `serde_json` | Serialization. The only two crates shared with the browser half |
| `tokio` | Async runtime. `time` for the rate limiter's housekeeping |
| `async-trait` | Loco's `Hooks` trait needs it |
| `tracing` / `tracing-subscriber` | Log macros and subscriber, initialised by Loco |
| `sea-orm` / `migration` | ORM with the SQLite driver, and the migrations crate |
| `chrono` | Timestamps on the users model, the footer year at render time |
| `validator` | Model validation. Pinned to 0.20 like `loco-rs`: its prelude supplies the `Validate` derive, and a second version breaks the trait |
| `uuid` | User `pid` and API key |
| `ts-rs` | TypeScript bindings for `src/dtos/`, export commented out for now |

**Added by this template**

| Crate | Purpose |
|-------|---------|
| `leptos` | Components and SSR. `islands` feature on, `ssr` on the server build, `hydrate` on the browser build |
| `leptos_axum` | Turns a rendered page into an HTTP response in controllers (`ssr` only) |
| `any_spawner` | The task executor Leptos renders on, started once at boot (`ssr` only) |
| `wasm-bindgen` / `console_error_panic_hook` | Browser bindings and panic reporting (`hydrate` only) |
| `tower_governor` | Token-bucket rate limiting behind the `rate_limit` middleware |
| `governor` | Names the limiter's config types where `rate_limit` builds each bucket. Already in via `tower_governor` (`ssr` only) |
| `tower-http` | File serving and the cache header in the fallback, the same pieces Loco's `static` middleware uses, and the cross-site layer (`csrf`). 0.7, Leptos's, beside Loco's 0.6, which has no `csrf` (`ssr` only) |
| `lettre` | Only its address parser, so `settings.mail.from` is parsed at boot the way the mailer parses it when sending. Already in via Loco (`ssr` only) |
| `chrono-tz` | Reads the restart hour in a fixed IANA zone. The `serde` feature turns the config's zone name into a `Tz` at boot (`ssr` only) |
| `sqlx` | The app's own queries, `query!` checked at compile time, on Sea-ORM's pool (`src/sql.rs`). Pinned to the version Sea-ORM uses (`ssr` only) |
| `nix` | Sends SIGTERM to the app at the restart hour, so Loco's graceful shutdown runs (unix only, `ssr` only) |
| `sha2` | The digest a session's row keeps of its secret (`src/secret.rs`) |
| `rand` | A mailed code's digits drawn evenly (`src/secret.rs`) |
| `tokio-util` | The work after the answer, waited for at a stop (`src/after.rs`, its `TaskTracker`) |
| `data-encoding` | The sign-in's way back in its cookie (`src/return_to.rs`) |
| `image` | An uploaded picture decoded, squared, resized and saved as a JPEG (`src/uploads.rs`) |
| `icu_normalizer` / `idna` | A name in NFC (`users::composed`), an address's domain in its ASCII form (`users::normalized_email`) |
| `tower` | `ServiceExt::oneshot`, a miss handed to its router (`src/controllers/not_found.rs`) |
| `wasm-bindgen-futures` | A browser promise awaited in Rust, in the picture's shrink (`hydrate` only) |
| `web-sys` | The browser's API for the islands, only what an island names |

**Tests only**

| Crate | Purpose |
|-------|---------|
| `serial_test`, `rstest`, `insta` | Serialised request tests, parameterised cases, snapshots |
| `tera` / `serde_yaml` | The config canary renders the YAML with placeholder secrets, leaving the process environment alone |
| `regex` | The links and `llms.txt` tests read addresses out of rendered pages |
| `axum-test` | Names the page request's type (`WantsPage`, `tests/requests/prepare_data.rs`) |
| `image` | The upload tests make their pictures |

## Built from

| Part | From | Version |
|---|---|---|
| Server, database, accounts, e-mail, jobs | Loco's Rest API starter | Loco 1.3.1 (SQLite only), Sea-ORM 2.0.4 |
| Pages, rendered on the server | Leptos in islands mode | 0.9.0-rc1, its release candidate |
| Moves between pages, without a reload | htmx 4 | 4.0.2, its preload and alpine-compat extensions 4.0.2 |
| Small page state, like a menu | Alpine, its CSP build | 3.17.5 |
| Styling | Tailwind v4, its default look | v4, the one cargo-leptos downloads, unpinned |
| The app's own queries | SQLx `query!`, checked at compile time | 0.9.1 |
| The app on desktops and phones | Tauri 2 | 2.12.7 |
| The build | cargo-leptos | 0.3.12 or newer |
| The language | Rust | 1.100 or newer |

## Fixed upstream

Bugs upstream that this works around, and the workaround used here until
the fix is released. `.claude/deps.md`'s Workarounds list them, and
`/deps-check` says when a fix is out; how
to undo each workaround is under "Way back" in `docs/decisions.md`. Fixed
and gone with Leptos 0.9 and cargo-leptos 0.3.12: the split build's stale
names (cargo-leptos #690, wasm-split #79), islands kept after htmx swapped
them out (Leptos #4952), and the islands loader waiting for idle time
forever (Leptos #4959).

| Problem | Reported | Upstream fix | Here | Goes when |
|---|---|---|---|---|
| Leptos 0.9: a timer helper's callback kept by the root owner, which lives as long as the tab in islands mode | Not reported yet | None | No island calls Leptos's timer helpers: a job makes its callback once (`Job`, `src/islands.rs`), a test refuses the helpers | A Leptos release that frees such a callback |
| Leptos 0.9: a lazy island whose chunk fails to load hangs the islands script, every island after it asleep | [#5024](https://github.com/leptos-rs/leptos/issues/5024) | Open | `leptos` and `leptos_macro` patched from `vendor/` (`Cargo.toml`, `[patch.crates-io]`) | A Leptos release with the fix |
| htmx: Chrome 150 to 156 drops the comments Leptos hydrates by | [#4147](https://github.com/bigskysoftware/htmx/issues/4147) | Chrome 157 | `public/js/htmx-islands.js` removes `parseHTMLUnsafe`, so htmx parses with DOMParser | **Stays** while Chrome 150 to 156 are above the low bar |
| htmx 4.0.1: every swap fails in Chrome 124 to 145, from its own fix for the row above ([#4150](https://github.com/bigskysoftware/htmx/pull/4150)) | [#4182](https://github.com/bigskysoftware/htmx/issues/4182) | htmx 4.0.2, taken 2026-12-01 | The same line: with `parseHTMLUnsafe` gone, htmx never makes the call | Goes with the row above, once Chrome 156 is below the low bar |
| htmx 4: an extension loaded with `defer` can miss the first page, so its links don't preload (seen in Chrome 114) | [#4170](https://github.com/bigskysoftware/htmx/issues/4170) | Closed: `defer` is outside htmx's documented way | htmx and its extensions as plain tags, as its docs show | Stays: it's the documented way |

## Reference

- Loco docs: https://loco.rs/docs/
- Loco's guide for coding agents: https://loco.rs/AGENTS.md
- Loco + Leptos SSR showcase, the integration recipe this template follows:
  https://github.com/loco-rs/loco/discussions/1748
- Leptos islands: https://book.leptos.dev/islands.html
- cargo-leptos: https://book.leptos.dev/ssr/21_cargo_leptos.html
