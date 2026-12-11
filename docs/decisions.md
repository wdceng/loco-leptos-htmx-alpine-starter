# Decisions

One line per choice, dated, with its reason. Read before changing one; a
change of mind gets a new line naming what it replaces, and the old line
moves to `tried-and-dropped.md`.

## Stack

- 2026-12-08: **The template is named OxIsle** (`oxisle`; the
  maintainer's call): the name keeps only what stays, Rust (ox-, as in
  oxidize) and the islands; the database, Loco, Leptos, htmx and Alpine
  may change. The README cut to Laravel's shape (what it is, its parts,
  how to run it, agentic development, the docs); its tables moved to
  `architecture.md` (Built from, Fixed upstream) and `development.md`
  (Where things are).
- 2026-12-09: **The Android app declares no TV launcher** (the
  maintainer's call, as a sister project's): Tauri's template's leanback
  feature and launcher category taken out, guarded; the app is for
  phones and tablets, and no lane tests a TV.
- 2026-12-09: **The app lanes are named by their system** (the
  maintainer's call, as a sister project's): `app-android-17`,
  `app-ios-27`, `app-ipad-27`, from one table in `run.sh`
  (`app_systems`), each platform's newest alone; a lane named for another
  system is refused with the lanes' names, and a new major renames its
  lane. `apps` runs the three, as before.
- 2026-12-09: **The scan attacks the signed-out forms signed out:** ZAP
  posts them by a second name (`visitor.internal`, the same site) that
  never carries the admin's cookie, since signed in they answer with a
  redirect and their own code is never reached; a form with no post from
  the scan fails the run. Nuclei past 10 lost requests on our port fails
  it too, its zero then no verdict; shellcheck joins the lint.
- 2026-12-07: **The scan gives a verdict:** its forms' own bucket raised
  for the run (`E2E_AUTH_BURST`), since kept it answered 1,149 of ZAP's
  attacks on the forms with a 429; and Nuclei drops a host after 100
  network errors, not 30 (`security/nuclei.yaml`), since a few timeouts in
  Docker's port proxy dropped the site in 3 of 4 scans while it answered
  the rest at once. The forms' limit itself stays tested by the request
  tests.
- 2026-12-07: **A hypermedia-driven application (HDA), a boosted MPA:**
  the server draws every page whole, htmx moves between them and swaps
  parts of them in place, Alpine keeps small state in the browser, and
  Leptos islands do only what neither can. The name for what the starter
  was already built as, so every doc calls it one thing (the maintainer's
  call).
- 2026-12-02: **Async work has one reference,** `docs/async.md`: Tokio's
  tools, each for its job, where the starter uses each, and the gotchas;
  the review's async pass reads it. As an islands app on this stack keeps
  its own (2026-10-10), and a join earns its place on a page measured
  slow (its 2026-10-23 measurement).
- 2026-09-28: **Loco's Rest API starter as the base**, not "SaaS App with
  server side rendering". Leptos makes the pages, so the SaaS starter's
  Tera views, translations and `/static` would only be removed.
- 2026-09-28: **Loco 1.2, Sea-ORM 2.0.4, Rust 1.94 or newer.** Loco
  1.3.1 since 2026-11-09 (below).
- 2026-10-02: **SQLx `query!` for the app's own queries**, on Sea-ORM's
  pool, checked at compile time. Loco's own models stay on Sea-ORM.
- 2026-10-02: **Mails, error answers and the 429 page are Leptos**, not
  Tera: compile-checked and escaped. Tera stays only in Loco's YAML configs.
- 2026-10-04: **Tailwind's default look.** The template is public, so it
  carries no house style: no brand colour, no self-hosted font, no shape
  roles. An app adds its own.
- 2026-10-17: **Tailwind scans `src/` only** (`source("../src")` on the
  import). Its default scanned the docs and configs too, and their prose
  made about a quarter of the CSS.
- 2026-10-21: **The shell writes the app's name into every title**
  (`full_title`, "Page | App"), and a page that only tells something is
  one `Notice`. Three pages had written the title three ways, and four
  the same heading, line and way home.
- 2026-11-09: **Loco 1.3.1, SQLite alone compiled.** 1.3 sets the
  SQLite PRAGMAs on every connection of the pool (1.2 on one); 1.3.0 is
  skipped, its boot could time out on a locked file (fixed in 1.3.1,
  loco-rs #1899). Loco's default features off and listed, without
  `db-postgres` and `compression`: the template never used Postgres, now
  never builds it, and a `postgres://` URL refuses to boot. An account's
  rows go by the database's cascade alone, the deletes by hand dropped
  (foreign keys were on for every connection on 1.2 too). Merged before
  the two-week rule's date, on the maintainer's word: the starter's checks
  are the test.
- 2026-11-10: **Leptos 0.9.0-rc1, pinned exactly (`=`), and cargo-leptos
  0.3.12**, the maintainer's call, on a branch from Loco 1.3.1's. rc1 has
  both fixes the template waited for, so the Leptos fork (#4978, the
  loader's idle timeout) and the island collector (#4953, an island's
  state behind `$$dispose`) are gone: `htmx-islands.js` calls `$$dispose`
  for every island a swap takes out. 0.3.12 has #691 and locks the sorted
  `wasm_split_cli_support` 0.2.5, so `tools/cargo-leptos/` and its deploy
  gates are gone ("Way back" of 2026-10-30); a day old, under the
  two-week rule, on the maintainer's word. One thing rc1 brought: a timer
  helper's callback goes to the owner current at the call, in islands mode
  the root, kept as long as the tab; so no island calls them, a job makes
  its callback once (`Job`, `src/islands.rs`), and a test refuses the
  helpers. `leptos/lazy` stays off: `#[island(lazy)]` hydrates without it.
- 2026-11-25: **Leptos's `leptos` and `leptos_macro` vendored:** 0.9.0-rc1
  as published, copied into `vendor/` and patched in by path (`Cargo.toml`,
  `[patch.crates-io]`), with one fix each: a lazy island's loader
  `fallible`, as a lazy route's (#4785), so a chunk that fails to load
  rejects where it panicked and, under `panic = "abort"`, hung; and the
  islands script going on past an island that fails, so the islands after
  it wake (`Navigation`, after the home page's `IslandsCheck`). The same
  copy as an islands app on this stack's, proven there first; reported
  upstream (leptos-rs/leptos#5024). Dropped, `vendor/` with it, once a
  Leptos release has the fix.
- 2026-10-21: **One Reduce Motion rule, the scrollbar's room kept, no
  scroll anchoring, controls 44px tall.** Not a look but how pages behave:
  an islands app on this stack saw each go wrong (a move flashing the
  footer, a page jumping sideways, a finger missing a 40px button). The
  44px is Apple's and WCAG's AAA size; the browser tests check all four.

- 2026-10-28: **A refused form says so one way:** the title starts with
  "Error: " (`PageMeta::refused`), the field is red from its own
  `aria-invalid` and points at its line (`aria-describedby`), and Alpine
  marks a changed field as it's left. A screen reader hears what the eye
  sees. From an islands app; a fifth colour token, `danger`, on Tailwind's
  red-600.

- 2026-10-28: **A desktop app in the template** (`src-tauri/`), as an
  islands app on this stack has: a Tauri 2 window on the live site for
  macOS and Windows, a start page that waits for `/up`, a crate and lock
  of its own so the site's builds never compile Tauri, no capabilities,
  unsigned. Every app built from the template starts with one.
- 2026-10-28: **The same app on iOS, iPadOS and Android** (`src-tauri/gen/`),
  the maintainer's call: every app built from the template can go to the
  App Store and Google Play, and reach the device through Tauri's plugins
  when it needs to (push, the camera). A second way to put the site on a
  phone beside the home-screen app, agreed for that reason: the same
  window, start page and live site, no second app. The home-screen app
  stays for visitors who don't install. `gen/` is Tauri's generated
  projects (`cargo tauri ios init`, `android init`), kept as generated.
- 2026-10-28: **No Windows installer.** The app is a few MB that open the
  live site: the `.exe` alone is enough, so `nsis` is out of
  `bundle.targets` and NSIS needs no install.
- 2026-11-25: **Android's activity takes what Tauri's template leaves to
  the system, `gen/` edited by hand for it:** Back with no page left
  sends the app to the background (`moveTaskToBack`, as Android 12 and up
  does for an app's first screen; Back with a page left still the
  page's on Android 7 to 12 too, below that app's floor of 15), the
  cookies written to disk on
  `onStop`, the process ended in `onDestroy` before Tauri's `exit()`, the
  JNI methods kept from R8, and the launch in the start page's white.
  Each seen in an islands app on this stack; tests in `src-tauri/src/lib.rs`
  keep them through a `tauri android init`. Sources: Android's
  [WebView guide](https://developer.android.com/develop/ui/views/layout/webapps/managing-webview),
  [predictive Back](https://developer.android.com/guide/navigation/custom-back/predictive-back-gesture),
  [`CookieManager.flush`](https://developer.android.com/reference/android/webkit/CookieManager#flush())
  and the [splash screen](https://developer.android.com/develop/ui/views/launch/splash-screen),
  read 2026-11-25.
- 2026-12-08: **The app installs from iOS 26, Android 15 and macOS
  14.5**, as an islands app on this stack has it (the maintainer's go,
  every project the same): Android 15's own webview is Chrome 124, the
  low bar's; macOS 14.5's WebKit is Safari 17.5's, the `iphone-low`
  lane's; iOS 18 left out, as there. An older phone keeps the site in
  its browser. Written
  in `tauri.conf.json` and the generated projects (`project.yml`, the
  Xcode project, `build.gradle.kts`), tests in `src-tauri/src/lib.rs`
  holding them alike. The app lanes test the newest systems alone.
- 2026-11-30: **Search reads one list of public pages** (`PUBLIC_PAGES`):
  `/sitemap.xml` and `/llms.txt` both build from it, each page its own
  canonical, and production's `/robots.txt` names the sitemap. No
  `<lastmod>`: Google reads it only where it is accurate. The home page
  names the site in a `WebSite` JSON-LD block, the shell's one block,
  escaped by `json_ld`. As an islands app on this stack does it. Sources:
  Google's [sitemaps](https://developers.google.com/search/docs/crawling-indexing/sitemaps/build-sitemap),
  [site names](https://developers.google.com/search/docs/appearance/site-names)
  and [robots.txt](https://developers.google.com/search/docs/crawling-indexing/robots/robots_txt)
  guides, read 2026-11-30.
- 2026-11-30: **One way to write an absolute address** (`absolute`), the
  mails' and `security.txt`'s too, and **production refuses to boot on the
  template's domain**: the canonicals, the sitemap, `robots.txt` and the
  mails would name `example.com`.
- 2026-11-30: **One file, one job:** a Rust file past 800 lines before
  its tests fails `tests/one_job.rs`, to ask whether it holds two jobs;
  one that is one job, or data, is named in `LONG_ON_PURPOSE` with its
  reason. As an islands app on this stack does it.
- 2026-11-30: **Java 21 alone on the Macs** for the Android builds: a
  long-term release (Adoptium to 2031), the one tested; 27 is no
  long-term release and nothing used it. A move to 25, the next long-term
  release, later and on its own, the sister app first; AGP 9.5, which
  fixes a warning on 25, taken ahead of it on 2026-12-01 (it needs JDK 17
  and Gradle 9.6).
- 2026-11-30: **The Android app asks for `ACCESS_NETWORK_STATE`:** the
  system WebView follows the network only for an app that may read it
  (Chromium's `StartupTasks`), so `navigator.onLine` stayed true offline
  and the start page said "not reachable" where it means "no internet". A
  normal permission, shown to no one. Tested by starting the app offline;
  a page sent from the site to the start page never arrived there on the
  emulator, a question left open.
- 2026-12-02: **The stores' steps written out** (`development.md`, "The
  app"): a Play upload to internal testing, its pre-launch report read
  before the testers get it, a lost upload key reset through Play; the
  reviewer kit as steps with a review-notes template; the end dates to
  watch (a TestFlight build's 90 days, the Distribution certificate's and
  its profile's year, the APNs key with push). Production's
  `assetlinks.json` names Play's key alone, the debug keys only on the
  dev-server and staging: a debug keystore's password is public, so its
  key in production's file would let any build from that Mac use the
  site's passkeys. As an islands app on this stack has it.
- 2026-11-30: **The head's address follows a move by htmx's own
  partials:** htmx 4.0.1 keeps only a swapped page's `<title>`, so the
  first page's canonical and `og:url` stayed after a move and after Back,
  and a phone's Share sent that page. Every GET's answer carries two
  `template[hx]` partials, one deleting the old tags, one adding the new,
  from the one writer (`page_address`). No script of ours. `og:url` is the
  server's value, never the address bar (a token stays out). As an islands
  app on this stack does it.
- 2026-12-01: **sqlx 0.9.1, and `close_stuck` gone:** 0.9.1 fixes a
  connection left counting a transaction SQLite ended itself after a full
  disk (#4434, by #4473), so `sql::write` is a plain `BEGIN IMMEDIATE`
  again. Its test stays, proving the connection writes on. Taken on the
  maintainer's word a day before two weeks.

## Environments and builds

- 2026-10-06: **Five environments**: development, test, dev-server,
  staging, production. The dev-server is work in progress on a server,
  staging the last look before production. Since 2026-12-09 (the
  maintainer's call, three servers, three jobs) staging takes
  production's shape, the mail secrets required and production's logs
  (`staging_is_shaped_like_production`), and the dev server keeps its
  debug logs and mail placeholders (a test of its own); until then the
  dev server was staging's copy.
- 2026-10-07: **The local environment is Loco's `development`**, its
  default when `LOCO_ENV` is unset. A rename to `dev-local` needed an
  export in every shell for a name alone.
- 2026-10-08: **Release builds go to `target/site-release`**
  (`LEPTOS_SITE_ROOT`), so a release or deploy build never replaces the
  watch loop's `target/site`.
- 2026-10-08: **Deploys start with a check that their secrets file
  exists**, before anything is built: a missing file would fail the upload
  with the service already stopped.
- 2026-10-21: **The Linux server binary is built with `cargo zigbuild`**,
  natively on the Mac, with Zig as the linker. No Docker, no emulated
  image; in a sister app the fast profile took 2m 48s against cross's
  9m 39s, and the release binaries matched within 1 MB. The target names
  glibc 2.31 (`x86_64-unknown-linux-gnu.2.31`), so Debian 11 and Ubuntu
  20.04 or newer run it.
- 2026-10-21: **Staging and production build `--release`**, so staging runs
  production's exact binary. Only the dev server uses the fast profile,
  renamed `dev-server` from `staging`. Every deployed profile is fully
  stripped: with Zig's linker, line tables made a 2 GB binary.
- 2026-11-17: **A block of ten ports a project, the last digit the
  environment:** production X0, staging X1, the dev-server X2, a trial X3.
  Here 5150 to 5159: production 5150, Loco's default, staging 5151, the
  dev-server 5152, a release build tried locally 5153; the browser tests'
  lanes from 5160 stay on the Mac. The watch loop's live reload takes the
  block's last, 5159, never a server's (2026-12-09: Leptos's 3001 was the
  same in every copy of the template, so two copies collided). Apps share
  a box: a block an app keeps their ports apart and lets one loopback rule
  name them all ("The app's ports on loopback" in the deploy docs). A
  project made from this template takes a block of its own. As an islands
  app on this stack.
- 2026-12-02: **The deploy docs carry the box's checks, not only its
  setup:** a `db.prev/` copy at each deploy with the database's rollback
  first and a rollback rehearsed before go-live; the database's
  `integrity_check` as its own user, with its size and its WAL's; nightly
  backups by a systemd timer, `age`-encrypted, pulled off the box, seven
  kept, a dated restore; each certificate's end date; the journal's oldest
  line; last night's restart in the journal; an uptime monitor on `/up`;
  the box's disk, security updates and a reboot waiting. An islands app on
  this stack's deploy docs were compared, and neither side had most of
  them; the backup's target and the monitor stay the maintainer's choice.

## Islands

- 2026-12-05: **A password's length counted two ways, accepted:** the
  server counts characters (NIST), the browser's `minlength` and
  `maxlength` UTF-16 units, so four emoji pass the browser and the server
  refuses them, its line said again on the next post; 128 emoji can't be
  typed though the server would take them. A `pattern` would count alike
  but trade the browser's "lengthen this to 8 characters" for "match the
  format". The server decides either way.
- 2026-12-05: **A picture's shrink holds its form in the busy look:**
  the form marked `data-shrinking` by the run that holds it, the latest
  run releasing it, so a run on a form a move took away frees no other;
  its buttons `disabled` while nothing can be posted. Since 2026-12-11
  `aria-disabled`, htmx's request from the marked form called off: a
  `disabled` button left the Tab order, and a Tab skipped to the next
  form's "Sign out".
- 2026-12-02: **The WASM has a budget,** today's sizes measured once with
  gzip on a release build of the browser half (`docs/development.md`, WASM
  size): the main file 60 KB, its glue 6.4 KB, the lazy `IslandsCheck`
  chunk 9.4 KB. A change that grows the main file says why, and the budget
  moves with a line here. As an islands app on this stack keeps its own
  (the maintainer's call: measured, not copied).
- 2026-10-15: **Lazy islands with `--split` on every cargo-leptos
  command.** Apps built on the template are island-heavy; a lazy island's
  wasm is fetched only by the pages that render it. `IslandsCheck` on the
  home page keeps the split path in use, so CI builds and checks it. The
  server refuses a build without `--split` (`src/assets.rs`).
- 2026-10-15: **cargo-leptos is a patched build** (`tools/cargo-leptos/`):
  0.3.11 at commit `0fb3de86` (PR #691, issue #690: stale names after a
  hashed split build) against a sorted `wasm_split_cli_support` 0.2.3
  (wasm-split-prototype #79: new names on every build). Both fixes were
  merged upstream on 2026-10-16 (#79 as `cc582f1`, the same code as our
  patch). #79's fix is released in `wasm_split_cli_support` 0.2.4; #691
  is not, cargo-leptos 0.3.11 is still the newest (checked 2026-10-30).
- 2026-10-30: **cargo-leptos from #691's commit, no patch, no local copy**
  (`tools/cargo-leptos/install.sh`): `cargo install --git … --rev
  0fb3de86`, without `--locked`, so `wasm_split_cli_support` resolves to
  the sorted 0.2.4 (the commit's own lock holds 0.2.3). The same install as
  the other apps on this stack, which share each Mac's one cargo-leptos.
  `check.sh` sees the commit, not the resolved 0.2.4: CI's two hashed
  builds prove the names stay. **Released yet?** `/deps-check`, from
  `.claude/deps.md`'s Workarounds. **Way back:** once it names the
  release and the cargo-leptos test passes,
  `cargo install --locked cargo-leptos@<version>` in the README,
  `prerequisites.md` and CI, delete `tools/cargo-leptos/` and the
  `check.sh` gates in the deploy chains, and add a line here.
- 2026-10-18: **Moves in place with htmx 4 and Alpine's CSP build**, as
  the apps built on the template already did on their own: one tested
  version here instead of one per app. htmx for what needs the server,
  Alpine for small page state, an island for what neither can. Vendored
  byte for byte from npm (`htmx.org` 4.0.0, `@alpinejs/csp` 3.17.4), each
  checked against the package before it came in.
- 2026-11-03: **htmx 4.0.1,** its two extensions with it, byte for byte
  from npm (the tarball against npm's hash; the Alpine extension
  unchanged). Why: 4.0.0's `hx-sync … replace` could let a slow earlier
  answer land over a newer one (#4028); 4.0.1 also cancels a delayed
  request on a submit or reset, and fixes Back and Forward (#4067). Its
  regression, every swap failing in Chrome 124 to 145 (#4182, open), isn't
  ours: `delete Document.parseHTMLUnsafe` keeps htmx on `DOMParser`, so the
  line stays on every version (`e2e/tests/health.rs` checks it on every
  page). As an islands app on this stack moved, the same day. Proved by
  the low bar's Chrome lanes. What else 4.0.1 broke, found by that app's
  desktop lanes: it marks a fully loaded page's history entry
  `{htmx: true}` only at its first swap, replacing the whole state where
  the mark is missing, so the scroll `keep_scroll` kept there was gone
  and Back to that page came back at its top in Firefox and Safari (their
  Back goes through the state, Chrome's and Edge's through the Navigation
  API). `keep_scroll` now writes htmx's mark with the scroll (`HTMX_KEY`,
  `src/islands.rs`). Upstream: issue #4193, the fix in PR #4198 (merge the
  mark into the state); once a release has it, the mark in `keep_scroll`
  can go, the browser test in `e2e/tests/moves.rs` proving it. And its Back marks no element `htmx-request`, so a
  browser test waits for the page Back brings, not for htmx's requests.
- 2026-10-18: **The `parseHTMLUnsafe` workaround** in
  `public/js/htmx-islands.js` (htmx #4147: Chrome drops the comments
  Leptos hydrates by).
- 2026-10-19: **It passes options instead of deleting the function**, the
  htmx maintainer's way: Chrome 150 to 156 drops the comments only when
  called with one argument. #4147 closed without a change in htmx.
  **Way back:** once Chrome 156 is below the low bar (`testing.md`, "The
  Low Bar"), drop it.
- 2026-10-29: **It deletes the function again**, as the islands app on
  this stack does: htmx then parses with DOMParser in every browser. The
  options threw "Overload resolution failed" in a Chrome without the
  options overload (145, the Android phone lane, a probe of every swap),
  so no move in place worked there (`tried-and-dropped.md`). A browser
  test checks the function is gone. **Way back:** as above.
- 2026-10-19: **Leptos from a fork, pinned by commit**
  (`[patch.crates-io]` in `Cargo.toml`): 0.8.22 as published plus one
  line, the islands loader's `requestIdleCallback` given a 2 s timeout, as
  its own hydration script has. Chrome 114 to 123 can stop giving idle
  time after many whole loads in one tab, found in an islands app: then no
  island starts. The same fix as that app's, in the loader itself, not a
  wrapper of every idle callback on the page (`tried-and-dropped.md`).
  `the_islands_loader_waits_for_idle_two_seconds_at_most` checks the
  loader. **Way back:** once a Leptos release's loader passes a timeout
  (`/deps-check`), drop the block; a newer Leptos makes Cargo warn
  the patch went unused.
- 2026-10-28: **The fork's way back is leptos PR #4978,** the maintainer's
  own fix, the same line as ours. Issue #4959 was closed before it merged,
  so `.claude/deps.md`'s Workarounds watch the PR (`/deps-check`). It
  targets `main`, the 0.9 line:
  the fork goes with the move to 0.9, or earlier if it's backported to
  `leptos_0.8_latest`.
- 2026-10-28: **htmx and Alpine loaded as their authors document them**
  (htmx #4170): htmx, its extensions and the glue as plain tags in
  `<head>`, Alpine `defer`. With `defer`, htmx 4 started on a timer and
  could set up the first page before `hx-preload`'s file arrived, so that
  page's links didn't preload: in any browser where the file came a
  moment late, Chrome 114 being where the tests saw it. Read while the
  page is still loading, htmx waits for `DOMContentLoaded`, the
  extensions long in by then. The cost: the first visit's page shows once
  those four files are in (about 16 KB gzip), cached a year after. Chosen
  over another app on this stack's way (all five at the body's end), which has no such pause,
  to follow the authors.
- 2026-12-02: **A move whose page never arrives stays and says so.** The
  network gone before or during the answer, or htmx's 60 s run out
  (`htmx:error` with no page, `no_answer` in src/islands.rs), leaves the
  page as it was and shows a line under the header, "The page didn't
  load. Check your connection and try again.", in the refusal's look,
  read out through `#page-announce` and hidden at the next move's
  request or when a move's page arrives, as two links' moves can run at
  once (`src/islands/waiting.rs`). A boosted link's or form's GET still on the
  page alone: a post keeps its own line (below), a link a later move took
  away says nothing, and a swap that threw had its page. Back with no
  answer still reloads. Replaces the plain load of 2026-11-12
  (`tried-and-dropped.md`): in the app's webview a plain load offline
  opens the system's error page, and the visitor loses the page they
  were on. As an islands app on this stack does it (its second UX audit,
  2026-11-21). htmx's 60 s wait stays.
- 2026-12-02: **A loading bar while a move waits.** An empty
  `#page-loading` outside the region, drawn by the stylesheet alone on
  htmx's request class on a link or form with no request of its own
  (htmx's request attributes, `OWN_REQUEST` in src/islands.rs, guarded
  in `tests/one_job.rs`), and on Back's and Forward's, which `<body>`
  sends and marks on the bar (`hx-indicator`): 200 ms in, growing
  towards four fifths over 4 s, gone as the page comes in, whole at once
  under Reduce Motion. A form's
  post shows it too, beside its button's `busy:` look. No island, no
  htmx indicator styles (`includeIndicatorCSS` stays off). A move in
  place shows nothing of the browser's own progress, so on a slow phone a
  tap looked ignored. As an islands app on this stack draws it.
- 2026-11-12: **Not while the page is being left.** Firefox and Safari
  call a page's pending requests off as it is left, with no-network's
  error, and a probe ended on the link's page instead of where the
  visitor went. A `beforeunload` listener marks the leaving
  (`watch_leaving`), added only while htmx has requests on their way, as
  web.dev's back-forward cache advice says, and the mark let go with the
  last one. Since 2026-12-08 the line also waits 250 ms before it shows,
  and `pagehide` hides it or calls the wait off (`src/islands/waiting.rs`):
  iOS's Safari fires no `beforeunload` (WebKit bug 219102), nor the
  Navigation API's `navigate` for a typed address; it calls the requests
  off as the next page starts loading and fires `pagehide` only once that
  page arrives (the iPhone Simulator). So a slow next page still shows
  the line on the page being left until it arrives; Back never does. The
  maintainer's pick over a longer wait, which would hold a real lost
  connection's line back as long. Back's plain load after no answer
  waits the same and is called off the same (`restore_lost`): on iOS it
  took the visitor back from an address typed while Back's page was on
  its way (probed, 2026-12-08); a slow typed page can still lose to it.
- 2026-11-12: **A form that didn't go through stays as it was and says
  so.** A 408, 429 or 5xx (`swap:none push:false` on the form, `500` and
  `50x`, as htmx looks a status up) or no answer at all keeps the form,
  what was typed and the address, and puts `NOT_SENT` under its button,
  the next try clearing it. Before, a 502 to a post showed nothing and
  pushed the post's address, losing the reset link's token; a 500
  replaced the form with the error page.
  As an islands app on this stack does it (since 2026-10-20); found by the
  test-coverage map.
- 2026-10-20: **A form drops a second press and looks busy while sent.**
  htmx 4's default without `hx-sync` queues one more request: two presses
  on the reset form sent two posts (a browser test proved it), the second
  with a token the first used up. `hx-sync="this:drop"` on the form, not
  the region: a second link press should win, not be dropped. The look,
  from an islands app: the `busy:` variant on htmx's request class, after
  200 ms, `aria-busy` through Alpine; no `disabled`, which drops the
  button's name and value from the post.
- 2026-10-19: **No htmx settle** (`"defaultSettleDelay":0` in
  `HTMX_CONFIG`). Its default gives each new element whose `id` matches an
  old one the old one's attributes for a frame, which only serves CSS
  transitions from old to new, and `transitions` is off. An islands app's
  menu, same `id` on every page, arrived open and faded shut after each
  move. The template has no such element yet; the first app's would.
- 2026-10-18: **The `Navigation` island** ports four behaviours from the
  sister app's `Chores`: focus and announcement, Back's scroll, a newer
  build loading plainly, a gateway's error loading plainly. Its
  announcement is read a tick after the swap: htmx 4 sets the title after
  `htmx:after:swap` (found in Chrome on 2026-10-18; the sister app read the
  old title).
- 2026-10-18: **Browser tests in a crate of their own** (`e2e/`,
  thirtyfour, Chrome only), the sister app's harness cut down to one lane:
  the moves in place and the memory tests against a real `--split` build,
  run locally (`ci.yaml` has a job for them, for projects that use
  Actions; this repo doesn't). Their own environment `e2e` (port 5160, `target/e2e`), so a
  run never touches the watch loop. DevTools' own socket (`cdp-events`)
  hears the page's errors and changes an answer in flight; chromedriver
  passes no events on.
- 2026-12-02: **The top bar is `high`** (`all` kept as its old name) and
  **a full run is `e2e/full.sh test|dev`**: three rounds over two Macs,
  each Mac's half (`E2E_HALF`) going on as soon as its own is done, the
  test machine's Simulators and desktop browsers side by side, the
  development Mac's emulators one at a time, then the beta bar there and
  the Android app here; each lane's line to the results log. The halves
  named by the machines' roles, never their names. As an islands app on
  this stack runs its own since 2026-12-01.
- 2026-12-02: **The iOS app has two lanes,** `app-ios` (an iPhone 18 Pro
  Max Simulator) and `app-ipad` (the same universal app on an iPad Pro
  11-inch (M5)), all three tests on both, through Appium 3 and its
  XCUITest driver: safaridriver drives Safari alone. Sites 5182 and 5183
  (the scan keeps 5181), WebDriverAgent on 8200 plus the lane's number.
  The site is paused, not cut, as a Simulator shares the Mac's network.
  `window.isTauri` proves a page is in the app on both platforms, in
  place of Android's `; wv)`. `apps` runs the three app lanes one after
  another, the development Mac's third round. As an islands app on this
  stack tests its own.
- 2026-12-09: **The app lanes on a release build, opt-in**
  (`E2E_APP_RELEASE=1`; the maintainer's call): only a release shows what
  R8 strips, so a few tests run on one, signed with the Mac's debug key,
  the webview's inspector on (`devtools`). Run only when the maintainer
  calls the app lanes, no release build otherwise.
- 2026-10-19: **A low-bar lane in Chrome 114** (`e2e/run.sh low`), the
  oldest Chrome the template supports, about 30 months back: the same
  tests, local only. Firefox 128, iOS 17.5 and Android 15 are left to the
  apps (`docs/testing.md`, "The Low Bar"): the harness rests on Chrome's
  DevTools. Its Chrome is 124 since 2026-12-08 (below); the floors are in
  `docs/architecture.md`, "Browsers".
- 2026-12-08: **The low bar's desktop Chrome is 124**, Android 15's
  Chrome, as an islands app on this stack moved it (the maintainer's call
  there, 2026-11-21; here 2026-12-08, every project the same): 114 drew no
  focus ring nor backdrop, Tailwind's empty `var()` fallbacks on
  registered properties. Replaces 114 above.
- 2026-10-29: **The browser tests run in twenty lanes**, as an islands app
  on this stack runs them: nine on the top bar (Chrome, Edge, Firefox,
  Safari, Safari on three iOS Simulators, Chrome on two Android
  emulators), seven on the low bar (Chrome 114, Firefox 128, iOS 17.5,
  Android 15), four on the beta bar. Each lane has its own site, driver
  and folder; families run side by side through cargo-nextest, the boot
  first, a failure retried once and called flaky. What needs DevTools
  stays Chrome's and Edge's, skipped elsewhere with its reason; Firefox
  hears a page's errors through BiDi's log, Safari's driver and an
  emulator's Chrome can't. The low bar's Chrome is 124 since 2026-12-08
  (above), and the lanes eighteen (below).
- 2026-12-08: **One iPad web lane, the Air upright** (the maintainer's
  go, every project but one, whose hamburger header shows at `lg` and
  only that lane tests it; the maintainer's call, 2026-12-09): the
  13-inch iPad's lanes, `ipad` and
  `ipad-low`, gone, `Browser::Ipad` with them, as an islands app on this
  stack dropped them (2026-11-23). They drew the desktop layout, which the
  Android tablet on its side draws by touch and the Mac's Safari by
  WebKit; the Air's is the one middle layout. `ipad-low`'s iPad Pro
  13-inch (M4) is no device of iOS 17.5's runtime, so it never booted.
  Eighteen lanes: eight on the top bar, six on the low, four on the beta;
  `run.sh` refuses the two names (`tests/scripts.rs`). `app-ipad` stays.
- 2026-10-29: **A browser test changes an answer in the page itself**
  (`Page::answer_with`, `window.fetch` wrapped), as the islands app on
  this stack does, no longer through DevTools' paused answers: the newer
  build, the gateway's 502, a 500 and a slow answer run in all twenty
  lanes, not in Chrome's and Edge's alone. Its tests that the starter has
  the features for came with it: the skip link, the press's preload, no
  WASM fetched again, the start at the top, a refused script, and a
  recorder that hears Firefox's CSP refusals.
- 2026-10-21: **A browser test presses as a person does:** the mouse
  through DevTools, held 300 ms so the press preloads, never the driver's
  element (the memory tests) nor a script's instant click, which hides the
  race between htmx's swap and Alpine's click.
- 2026-10-21: **Health tests on every page kind** (`e2e/tests/health.rs`):
  no sideways scroll at five widths, 44px tap targets, the accessibility
  audit, Reduce Motion, twenty loads in one tab. **axe-core vendored**
  into `e2e/vendor/` (4.14.1 since 2026-12-01, MPL-2.0, byte for byte from npm): the
  template has no Node, and the site never serves it.
- 2026-10-18: **The memory tests turn DevTools' log off** while they
  measure: it keeps every element an entry names, and Chrome's notice
  about the reset form kept one old `<main>` per Back. Without DevTools,
  Chrome kept none (a probe).
- 2026-11-17: **A dialog is a modal `<dialog>`, opened by its button's
  command,** not a popover. A popover left the page under it reachable:
  Tab went past Cancel to the page under the veil. `opens` and `closes`
  write the browser's command (`commandfor`, `command`), and `Navigation`
  takes it over in every browser: the focus on Cancel, a press outside
  closing it where `closedby` is missing. An island, not Alpine: the CSP
  build refuses to touch `document`, so a button can't reach a dialog by
  its id. The cost: below Chrome 135, Firefox 144 and Safari 26.2, the
  low bar included, a dialog opens only once the WASM runs. As an islands
  app on this stack.
- 2026-12-07: **A dialog whose form was refused opens again by itself,**
  its line and the refused field in it, focused: the account's deletion
  sent after its fifteen minutes ran out asked for the password in a form
  drawn on the page in the dialog's place (the whole project's review). Drawn with `data-reopen` and opened by
  `Navigation`'s `dialogs` as the answer arrives, never by Alpine, so
  dialogs keep their one opener.
- 2026-11-17: **The islands script hands htmx every link and form put in
  later**, not only `hx-*` (`public/js/htmx-islands.js`): htmx 4 watches
  nothing and boosts a link or form only when it processes it, so one an
  island renders would load the whole page. Processing again what a swap
  brings does nothing, as htmx skips what it has set up.
  `Page::add_link` no longer processes the region itself. As an islands
  app on this stack.
- 2026-12-01: **htmx 4.0.2,** its two extensions with it (both unchanged
  from 4.0.1, byte for byte), from npm's tarball against its hash, on the
  maintainer's word a day before two weeks. It undoes 4.0.1's call that
  failed every swap in Chrome 124 to 145 (#4182); `delete
  Document.parseHTMLUnsafe` stays for Chrome 150 to 156. `keep_scroll`
  stays too: #4198 is not in it.

## Security

- 2026-12-10: **lettre 0.11.26 taken at once** for RustSec's
  RUSTSEC-2026-0665 to -0669 of 2026-12-09 (the two weeks lifted on its
  one command, `email-encoding` 0.4.4 with it, which lettre 0.11.26
  requires). Each against the code, at 0.11.24:
  - **-0665**, `FileTransport::read`'s path traversal: not built (no
    `file-transport-envelope` feature).
  - **-0666**, line endings converted in quadratic time in a `String`
    body: reached, as Loco hands both parts as `String`s, but a visitor
    chooses 100 characters at most (`NAME_MAX`), far from the megabyte it
    takes; the browser in a mail is a fixed word (`label_from`).
  - **-0667**, predictable MIME boundaries on wasm32: lettre is the
    server's alone (`ssr`).
  - **-0668**, CR and LF in a custom header's name: none built; Loco's
    headers are its fixed three, and the app sets none.
  - **-0669**, line breaks in SMTP command arguments: nothing untrusted
    reaches one; `hello_name` is the config's, and no `VRFY`, `EXPN`,
    `HELP` or `MAIL FROM`/`RCPT TO` parameter is sent.
- 2026-12-09: **The second step's code has its own bucket, and every way
  in closes in one place,** as an islands app on this stack has them: the
  code and a new code spend `rate_limit.second_step` (ten, then one a minute,
  two sign-ins' tries) in place of the auth forms', so the tries end
  before the limit and a guessed code spends none of the password's; both
  buckets pinned by value in every env. `Session::close_ways_in` closes
  the sessions and the sign-ins waiting for a code, for a new password
  and for "sign out every other browser", which left such a sign-in open
  until then.

- 2026-12-08: **A typed password is a `Password`, and no secret prints
  in a `Debug`** (`src/hashing.rs`, `tests/printed.rs`), as an islands
  app on this stack has them: the forms', the starter API's and the
  command line's password never prints, never serialises, and is read as
  text by its hash and its rules alone; a link's token, a mailed code and
  the signed-in user's row write their own `Debug`. The starter's
  `LoginParams`, `RegisterParams` and `ResetParams` lose `Serialize`,
  which nothing used. That app's `PasswordHash` is not taken: here the
  hash lives in Loco's generated entity and SQLx's rows as a `String`,
  and the signed-in row already prints no hash.
- 2026-12-08: **A stop waits for the work after the answer** (`src/after.rs`,
  `App::serve`), as an islands app on this stack does, by Tokio's shutdown
  guide: the mails and the uploads' turn run on one `TaskTracker`, waited
  for 15 s once the requests in flight are done; a mail gets 5 s, not
  lettre's 60. A sign-in code or a reset link sent around the nightly
  restart or a deploy was cut off with the process until then. The units
  stop within 135 s (`TimeoutStopSec`), above the longest upload and that
  wait; systemd's 90 s cut an upload still in its time.
- 2026-12-08: **A sign-in leads back to the page that sent it**
  (`src/return_to.rs`), as an islands app on this stack does, and kept
  off the address as Laravel's `intended` is: a cookie, never a `next=`
  (OWASP's Unvalidated Redirects cheat sheet), the site's own path alone,
  15 minutes (an admin's code lasts 10), used once, taken away at a
  sign-out. Two parts of that app's
  are not taken: it keeps its account page out, since its menu leads
  there to sign in, and here the account page is the one page behind a
  sign-in, so it is kept; and it leads back only to the side a role may
  open, and here there are no sides.
- 2026-12-08: **A guest's pages send a signed-in person to the account**
  (`Guest`, `src/controllers/signed.rs`), as an islands app on this stack
  does: the sign-in's page, the sign-up's page and post, so no second
  account is made while signed in. The sign-in's post stays open, as
  there: a stale tab may sign in again. The sign-in's "You're signed in" page is gone
  with it: who is signed in and the way out are on the account page. To
  the account, not home: home's header links the sign-in, which would
  send back. The forgotten password, the reset, the verification and the
  code's page stay open: a link or a cookie leads there, signed in or not.
- 2026-12-05: **A password is set in one write, with what it ends**
  (`Session::set_password`): the hash first, then the password, the
  link's token used up, the sessions, the sign-ins and the event in one
  `sql::write`, on the reset page, the account page and the API alike.
  Loco's `reset_password` stays as made, called by none (guarded). A
  session opens only while the password checked is still the account's.
  The code step's wait, try and record are one write too, so codes posted
  at once go one after another.
- 2026-12-05: **Reset and verification tokens kept as their digests,**
  as sessions are: a copy of the database opens no link. The token is in
  the mail or the task's printed line alone. A link is mailed at most
  once in 30 minutes an account (`LINK_MAIL_MINUTES`), so whoever knows an
  address can't replace a live link or fill the inbox; with digests the
  live link can't be mailed again, so within the 30 minutes nothing goes.
  Links mailed before the deploy stop working.
- 2026-12-05: **Indexes for the lookups that scanned a table**
  (`m20261205_120000_lookup_indexes`): `users.avatar`, which every
  avatar's save and an account's deletion ask inside the uploads' one
  turn (`EXISTS`, the first match enough), and `sessions.user_id`,
  `sign_ins.user_id`. The account page lists 20 browsers at most, this
  one first, and says how many more.
- 2026-12-11: **The mailed links' tokens indexed**
  (`m20261211_120000_token_indexes`): `users.reset_token` and
  `users.email_verification_token`, partial (`IS NOT NULL`), so a link's
  page finds its account without reading every row.
- 2026-12-05: **An upload has its own time limit,** 110 s on the
  server (`TimeLimit` in Loco's `timeout_request` place,
  `settings.uploads.upload_seconds`) and 115 s in the browser
  (`UPLOAD_CONFIG`, htmx's own being 60 s), every other request Loco's
  15 s: a picture from a phone on mobile data was cut at 15 s. Under
  Cloudflare's 125 s (its 524 page). As an islands app on this stack does it.
- 2026-12-05: **A sign-up's insert decides a taken address** by the
  email's unique index, no read before it: Loco's deferred transaction
  could fail its write when another wrote between. Any other error is a
  500, which keeps the form, never "check your mail" for a mail that
  won't come.
- 2026-12-02: **The first admin's password is never typed on the command
  line:** `user:create` without `password:` prints a one-time link to the
  reset page (30 minutes, once, a new one from `/forgot`), the address
  counted as verified (typed on the server; an admin's mailed code checks
  the mailbox at every sign-in), the account's password one nobody is
  shown. The page signs nobody in, so the admin's mailed code stays. As an
  islands app on this stack makes its first admin, its page excepted. The
  task's welcome mail, with a password, goes out before its process ends
  (Loco's background mode queued it on a task the process ended before).
- 2026-12-02: **Names in one Unicode form (NFC), addresses' domains in
  ASCII** when saved and looked up: a name through `users::composed`
  (icu_normalizer's NFC, already built for idna), an address through
  `users::normalized_email`, lowercase with its domain in UTS-46's ASCII
  form (idna's, as validator and lettre read a domain), so a letter pasted
  decomposed, a full-width letter or a punycode spelling is the one typed:
  one mailbox, one account, and a domain every mail server takes (a
  Unicode one needs SMTPUTF8). Passwords stay as typed, as an islands app
  on this stack keeps them (the maintainer's call). No data migration: the
  template has no deployed rows; a project made from it before this, with
  a non-ASCII address stored, recomposes its `users.email` once.
- 2026-12-01: **A security scan from outside** (`security/scan.sh`):
  ZAP's baseline and Nuclei's HTTP templates against a throwaway site
  started as a browser lane's (`e2e/lib/site.sh`), then our own forged
  cross-site posts. Docker for the scanners alone, each image pinned by
  its digest. Passive only: no active scan, no signed-in pages yet. As an
  islands app on this stack scans its own; its scan found the missing
  `Origin` check the same day.
- 2026-12-02: **The scan signed in and attacking:** ZAP's own plan
  (`security/zap.yaml`, its Automation Framework) in place of the
  baseline, as an admin signed up through the form and signed in through
  its mails, the paths that would end the session left out, the active
  scan's attacks half an hour at most; a High, a 5xx or a session lost
  fails the run. The site's bucket raised for it (`E2E_RATE_BURST`). As
  an islands app on this stack runs its own since 2026-12-01.
- 2026-12-01: **The advisories at every suite run:** `cargo audit` over
  the three locks and `npm audit` (testing.md, Advisories), so an
  advisory published between two checks is seen the day the suite runs,
  not before the next deploy. As an islands app on this stack. Its first
  run found GHSA-ghv9-86vm-4v8m, `cross-spawn` under ESLint, Windows
  alone: accepted until 7.1.0's two weeks (`.claude/deps.md`).
- 2026-12-09: **The advisories line is green while only accepted ones
  remain** (the maintainer's go): npm has no ignore file, so
  `security/advisories.mjs` (in `ci/` until the maintainer's call of the
  same day, one path for every project) holds its ids against
  `.claude/deps.md`. A line
  red every day on known ones read the same on the day a new one landed.
  Audited afresh at every hash, never carried over from another. A
  crate's id names its lock and an ended accepted one is in the line
  itself (the go of the same day), so the line alone says where to act.
- 2026-12-09: **The results log has one line shape** (testing.md, The
  results log): date, hash, branch, run, where, green or red, the count;
  one run a line, a hand check's too. Lines typed by hand had drifted
  into a dozen shapes.
- 2026-12-09: **A line names its Mac, `M1` or `M5`, read from the chip,
  and goes to the one log** (the maintainer's calls): appended on the Mac
  that keeps it, over ssh from the other, never a second log; `test` and
  `dev` named a role, not a machine. **A hand check's line is
  `hand <check>`**, two fields, as the sister projects write it.
- 2026-12-09: **The runner starts itself, from the hash's own copy**
  (`ci/run.sh <hash> <branch>`, the go of the day): it takes the
  checkout's lock, fetches and checks out the hash, so a run waiting on
  the lock never runs a script the run before changed under it. A
  failed start is a red `run` line, never a silent nothing; another Mac
  is refused (`ci_run_mac`). The lock is `/usr/bin/shlock`, as the
  sister projects use, though its manual calls it deprecated for
  `lockf`; it reads a missing file as a held lock, so the runner looks
  for the file first. `ci/lib.sh` runs on plain bash 3.2 too, the one
  file the other projects copy whole.
- 2026-12-09: **The runner's choices are flags, not variables:**
  `--app`/`--no-app` in place of `CI_APP`, `--lane none|all|<filter>`
  (none by default: a browser change's own tests, never a lane unasked),
  `--carried-from <hash> <why>`. A carried line only from a hash whose
  suite the log has green, with its reason, so "no run needed" is never
  written of a hash that was red. The lane's line is the lane's own, read
  by `ci/lib.sh` as `e2e/full.sh` reads it.
- 2026-12-09: **The lane and the app's folder are `ci/lib.sh`'s values**
  (`ci_lane`, `ci_app`, the go of the day), beside the Macs and the log:
  the sister projects copy the runner whole and change that block alone.
  The suite runs `--workspace`, so a root with no default members leaves
  no crate out. Both the runner's and `e2e/full.sh`'s lines go through
  the lib's one `line`.
- 2026-12-01: **A cross-site post is refused by tower-http's `CsrfLayer`
  on every route** (`CrossSite`), in place of the `SameSite` extractor
  (2026-11-17), which read `Sec-Fetch-Site` alone: a post without it was
  let through with no `Origin` looked at, the fallback OWASP's CSRF cheat
  sheet calls mandatory. An islands app on this stack found it with its
  scan the same day. The layer is the algorithm of Go 1.25's
  `CrossOriginProtection`: one layer no handler can forget, maintained
  upstream. Neither header still passes (2026-11-02): no browser sent it.
  The `Origin` is matched to `Host` byte for byte (tower-http #701), which
  Caddy passes unchanged. Our tower-http is 0.7.1 for it, Leptos's: Loco's
  0.6 has no `csrf`. The maintainer's call.
- 2026-11-17: **One avatar is saved at a time, in a task of its own,** as
  an islands app on this stack saves its photos. Its file kept, its row
  set and the old file taken away, and an account's deletion with its
  file, run in one turn (`uploads::in_turn`). Before, a save could find
  its file there, skip the write, and lose it to another save's clean-up
  before its own row named it; a request timed out midway left a file
  nobody shows.
- 2026-11-17: **An upload's memory is bounded,** as an islands app on
  this stack bounds its photos. `image` holds only a picture's sides, so
  a 16-bit PNG at 6000 pixels a side decoded to 288 MB. A picture is now
  refused from its header past an 8-bit one with transparency at the
  largest sides, about 144 MB (`uploads::MAX_DECODED`). Four uploads at
  most are read and made at once (`uploads::Place`), the rest waiting
  before their bodies are read. The place goes into the blocking work
  with the bytes, as a password hash's permit now does
  (`src/hashing.rs`): a dropped request never frees one while its work
  runs. The peak is about twice the decoded picture, the crop or the
  turn copying it, so up to about 1.2 GB with four at once; four slow
  senders can hold every place until the request's timeout.
- 2026-11-17: **Only root and Caddy open the app's ports,** 5150 to 5159,
  by a table of nftables' own (`app_loopback`, loaded at boot by
  `app-loopback.service`). The app keys each visitor on the
  `CF-Connecting-IP` Caddy hands it, so any other process on the box could
  name its own address to the rate limiter. Counted for a day first, then
  loaded only while the count is 0. As an islands app on this stack.
  Since 2026-12-07 a drop-in for `nftables.service` loads it again after
  the service's start, reload and stop, each a flush of every table, as
  that app does: the boot's unit alone left the ports open until the
  next boot.
- 2026-12-07: **Caddy passes `CF-Connecting-IP` on only from Cloudflare's
  addresses** (the snippet `cloudflare_peer`, imported by every site's
  block): from any other sender the header is taken off, so a process on
  the box holding the origin key shares Caddy's one bucket instead of
  naming a fresh address each request. As an islands app on this stack,
  whose security audit that day had 200 of 200 such requests let through.
- 2026-11-17: **A cross-site post is refused by one extractor,
  `SameSite`,** not a check written first in each handler. The check ran
  after the body was read, so a bad body answered 422 before it, and a
  new handler was free to forget it; the extractor answers before the
  body, and the canary holds every POST to its plain 403. As an islands
  app on this stack. A layer on every route since 2026-12-01 (Security).
- 2026-11-17: **A name is one line.** Whoever signs up types it, and the
  welcome mail's text part repeats it to any address, so a line break
  there writes the sender's own lines into the app's mail. A control
  character is refused with the name's rule. A tab, a line or paragraph
  separator becomes a space and the marks that turn text around (U+202A
  to U+202E, U+2066 to U+2069) are dropped, as a paste from a chat or a
  contacts app brings them; the plain marks (U+200E, U+200F) stay, as
  they turn nothing beside them. As in an islands app on this stack.
- 2026-11-17: **A new password is mailed to the person,** from the
  account page and the reset link alike, with the browser named and a
  link to choose another: a change nobody asked for is someone else's
  (OWASP ASVS 4.0.3, 2.2.3). As an islands app on this stack.
- 2026-11-17: **The Android app's data stays off backups and new
  phones:** `allowBackup` off, plus `data_extraction_rules.xml` for
  Android 12 and up, whose phone-to-phone transfer ignores the flag. The
  webview keeps the session's cookie. As an islands app on this stack.
- 2026-11-11: **RUSTSEC-2026-0459 is accepted until sqlx moves.** SQLite
  before 3.54 can hand back stale memory when it opens a database with a
  crafted `-wal` beside it. The app opens only its own database, which
  only it writes, and whoever could plant such files could read the
  database itself. sqlx-sqlite 0.9.0 caps `libsqlite3-sys` below 0.38, the
  fix is 0.39: the ignore in `.cargo/audit.toml` goes with the first sqlx
  release that takes it. Gone 2026-12-02: sqlx 0.9.1 allows up to 0.40,
  and `libsqlite3-sys` 0.40.0 (SQLite 3.54.1) is in the lock.
- 2026-10-18: **A security review of the starter auth**, its 13 findings
  and their status in `docs/security.md`. That page is updated with every
  change to auth, sessions, headers or the CSP.
- 2026-11-02: **Sign-in is a session in the database, not Loco's JWT.**
  A row per sign-in, its secret in an `HttpOnly` cookie, the row keeping
  only its SHA-256. Signing out and a password reset close sessions at
  once; a JWT stays good until it expires, and only a script could send
  one, where a cookie goes with every form and htmx request. One lookup
  per request. 12 hours. As an islands app on this stack signs in.
- 2026-11-02: **Loco's auth API is unmounted, and no config has a JWT
  key.** The sign-up, the forgotten password and a new welcome mail are
  pages (`/register`, `/forgot`, `/verify` without a token), their posts
  on the auth bucket with the sign-in's. No magic link: its GET handed a
  mail scanner the token (security.md, #2), and an islands app on this
  stack signs in without one. `controllers/auth.rs` stays compiled, as
  Loco wrote it; an app with a client that wants tokens mounts it again
  with an `auth:` block in each config. A key nothing reads is a secret
  to keep and rotate for nothing.
- 2026-11-04: **An account page,** `/account`: the browsers signed in,
  each signed out on its own or all but this one, a new password, the
  account deleted (GDPR's erasure). A sensitive step asks for the password
  only once the session's last proof is older than 15 minutes
  (`proven_at`, GitHub's sudo mode), not on every form: the person who just
  signed in isn't asked again, and the code, an app or a passkey can prove
  it later. A session's last use is written once in five minutes, not on
  every request. As an islands app on this stack has it.
- 2026-11-04: **An admin signs in with a second step,** six digits by
  mail after the password, as an islands app on this stack asks of its
  staff; a member signs in with the password alone, unless they add an
  authenticator app. The pending sign-in is no session (its own table and
  cookie), so a stolen password alone opens nothing.
- 2026-11-04: **Wrong codes counted per account, in an events table,** as
  an islands app on this stack counts them (`auth_events`): a right
  password opened a new sign-in with five fresh tries, so the password
  alone bought guesses without end. After five the account waits, a second
  doubling to five minutes, and the person is mailed at the fifth. Wrong
  passwords are not counted per account here: that app lets a browser the
  account signed in from skip the wait, and without such browsers a
  stranger could hold up the person's own sign-in. The table keeps the
  trail (sign-ins, new passwords) for half a year; a later per-account
  password wait reads it.
- 2026-12-09: **A password asked again counts in the wrong codes'
  streak,** as an islands app on this stack counts it
  (`Signed::confirm_password`): only someone signed in reaches it, so a
  session taken from an unlocked computer guessed on with no count. Each
  try is a row written as wrong before the slow hash, a right one turned
  into `password_right` after, out of the streak and ending nothing; the
  same wait, the person mailed at the fifth. One wait line for both,
  "Too many wrong tries". Wrong passwords at the sign-in stay uncounted
  per account, for the reason above.
- 2026-11-04: **Uploads as an islands app on this stack makes its photos:**
  the browser shrinks a photo before it goes (its shrink island, ported
  without its crop), and the server decodes it as its check, makes it with
  fixed settings and keeps only what it made, named by its hash, outside
  the site's folder (`settings.uploads.path`, inside a server's
  `StateDirectory`). The template's one use is an avatar, a 256-pixel
  square JPEG: the whole path in a small example. That app's WebP and
  AVIF sets, its placeholder and its nudity check are a shop's needs.
- 2026-11-04: **Two roles, `member` and `admin`,** a `Role` enum an app
  extends, kept in `users.role` and read with SQLx, so Loco's users entity
  stays as generated. An islands app on this stack has three, a shop's
  (customer, editor, staff); a template needs the least. The first admin
  comes from the command line (`user:create … role:admin`), never a page.
  A page for a role takes its extractor (`Admin`).
- 2026-11-02: **Every form refuses another site's post by
  `Sec-Fetch-Site`,** checked first: `same-origin` and `none` pass, any
  other claim is a 403; no header at all passes, as it's no browser
  making the claim. No token in each form to keep in step: every browser
  the template supports sends the header. As an islands app on this stack
  checks its forms.
- 2026-11-02: **The limiter shows no state before a 429.** An answer let
  through carried `x-ratelimit-limit` and `x-ratelimit-remaining`, so a
  bot could pace itself just under the limit. Only the 429 says how long
  to wait (`retry-after`, `x-ratelimit-after`). From an islands app on
  this stack.
- 2026-10-18: **JWTs live one day.** They can't be revoked; logout and
  longer sessions come with cookie sessions, an app's step. Ended
  2026-11-02: no JWT at all.
- 2026-10-18: **Passwords: length only, 8 to 128 characters,** as NIST SP
  800-63B advises. No composition rules; a breached-password check is an
  app's choice.
- 2026-10-18: **The reset link carries its token in the query**
  (`/reset?token=…`), not Loco's `#token`: the page is server-rendered with
  no JavaScript. Its answers send `no-referrer` and `no-store`.
- 2026-10-18: **The security contact lives in the config**, not the
  environment: it isn't a secret. Production refuses to boot while it's
  still `example.com`.
- 2026-10-30: **A new account's name and email rules are refused with
  their reason** (400, `name_or_email_problem`), like the password's, not
  Loco's silent 200: checked before the account is looked up, so the
  answer still says nothing about who exists. The `user:create` task the
  same.
- 2026-10-30: **Who may ask for a magic link is a setting**
  (`settings.magic_link.allowed_domains`, empty for any address), not
  Loco's regex of `example.com` and `gmail.com` in the controller: an app
  narrows it in its config, a wrong entry refuses the boot. `regex` left
  the app with it, now a test dependency. Ended 2026-11-04: the setting
  went, the auth API being unmounted and nothing else reading it; an
  islands app on this stack has none either. Loco's magic-link mail stays.
- 2026-10-31: **A second security review,** as an attacker would: every
  route, the token flows, the logs, the configs, the app. Its 12 findings
  and their status in `docs/security.md`.
- 2026-10-31: **No deployed copy signs with a JWT secret from git.**
  Staging and the dev server lost their committed defaults: a secrets file
  without the line booted on a key anyone could read, and sign a token
  with. Their mail placeholders stay, so they still boot without a mail
  account. Ended 2026-11-02: no config has a JWT key.
- 2026-10-31: **The request log names a route, never an address.** Loco's
  logger wrote the whole URI, and a reset token in the query stayed valid
  in the journal for half an hour. The project's own logger takes Loco's
  `logger` place, as `Site` takes `static`'s.
- 2026-10-31: **An email address is lowercase,** stored and looked up:
  one mailbox, one account.
- 2026-10-31: **The welcome mail links to a page whose button verifies**
  (`/verify`), as the reset mail's does: a mail scanner opening Loco's
  `GET /api/auth/verify/{token}` verified the account. That route stayed
  for an API client until the API was unmounted (2026-11-02). No new password at verification, which would close a
  press on an unexpected mail too: every new user would type one twice.
- 2026-10-31: **A JWT secret is 64 bytes** (`openssl rand -base64 64`,
  joined into one line): RFC 7518 §3.2 says an HMAC key MUST be at least
  the hash's size, 512 bits for HS512, Loco's. The docs made 48. Secrets
  made before keep working; a new one is made at 64. Ended 2026-11-02:
  no config has a JWT key; an app that mounts the API again makes its key
  this way.
- 2026-10-31: **The three units keep the service to what it needs:**
  their database their own user's alone, no capabilities, an ordinary
  service's system calls and sockets. Three units share one box. A server
  set up before takes a one-time line. As an islands app on this stack.
- 2026-10-31: **Caddy's admin API is a unix socket,** `/run/caddy/admin.sock`,
  only `caddy` and root reach it. On `127.0.0.1:2019` any process on the
  box, an app's SSRF bug included, could read the origin key and load a
  config. Caddy's docs give the socket for access control by file
  permissions. Not `admin off`: Caddy's docs say it makes reloads
  impossible. As an islands app on this stack.
- 2026-10-31: **Caddy's unit is hardened by an override file,**
  `caddy.service.d/hardening.conf`, so a package upgrade keeps it: the box
  read-only to it but its certificates, two capabilities kept. Caddy is
  the one process facing the internet; the package alone scores 8.8. As an
  islands app on this stack.
- 2026-10-31: **Caddy's log drops `X-Origin-Key`,** by a filter on its
  default logger in the global block. Its error lines carried the request's
  headers, so the journal held the origin key. As an islands app on this
  stack.
- 2026-10-31: **The deployed configs listen on loopback by default**
  (`127.0.0.1`, was Loco's `0.0.0.0`). The units set it already; a unit or
  a manual run without `BINDING` no longer bypasses Caddy. A container
  sets `BINDING=0.0.0.0`. As an islands app on this stack.

## Working

- 2026-12-10: **An advisory blocks the merge until it is fixed** (the
  maintainer's call), replacing 2026-12-09's "blocks no merge" (now in
  `tried-and-dropped.md`): the
  run's mark already went red on it, and `ci/merge.sh`, unchanged,
  merges no red hash. Five lettre advisories landing in a day showed the
  two rules at odds.
- 2026-12-10: **This file stays by topic,** each topic newest first (the
  maintainer's call): a choice is looked up by its subject, and putting
  every line in one order of dates would bury each diff. Other projects on
  this stack keep theirs newest first.
- 2026-12-10: **A workaround's release is watched in one place,**
  `.claude/deps.md`'s Workarounds, read by `/deps-check` (the
  maintainer's call): `tools/upstream.sh`, which asked GitHub about one
  issue, is gone. A workaround goes when its fix is released and two
  weeks old.
- 2026-12-10: **The compiler holds CLAUDE.md's Rust rules** (the
  maintainer's go): `[workspace.lints]` forbids `unsafe_code` and denies
  clippy's `unwrap_used`, `expect_used` and `allow_attributes`, a test
  free to unwrap (`clippy.toml`). src-tauri's and e2e's workspaces copy
  the list, and every crate takes it (`every_crate_takes_the_one_list_of_lints`).
  A warning silenced on purpose is an `#[expect]` with its reason
  (`build.rs`'s; the playground's prelude). Three `#[allow]`s of
  pedantic lints, never on here, went with nothing to replace them.

- 2026-12-09: **No hot-reload check of the views** (the maintainer's
  call, every project the same): `tests/templates.rs` dropped, which
  refused a `view!` attribute comparing outside braces. No project runs
  `--hot-reload`, and rstml 0.13.1 reads an unbraced value as the macro
  does.

- 2026-12-09: **A refused form is tested one way** (`assert_field_refused`,
  `assert_none_refused`, `tests/requests/html.rs`), as an islands app on
  this stack tests it: the refused field alone marked, focused and
  pointing at its shown line, read from the page's tags, not a string
  search. That app's `assert_refused::<F>` is not taken: it reads a
  form's fields from a typed form the views here don't have.
- 2026-12-08: **Every address constant is a mounted route, and every
  redirect goes to one,** as an islands app on this stack checks them:
  `every_address_constant_is_a_mounted_route` (`tests/requests/links.rs`)
  reads the `pub const … = "/…"` lines from the controllers, `paths.rs`
  and `uploads.rs`, and `a_redirect_goes_to_an_address_constant` refuses a
  literal on the line of a `LOCATION`, `hx-redirect` or `hx-location`
  header or a Loco `redirect`. `robots.txt` and `llms.txt` got their
  `PATH` with it. That app keeps its addresses in a
  shared crate, so it lists them by hand and tests the list's order; here
  each controller's constants also mount its routes, so the source is the
  list and no sorted list is kept.
- 2026-11-19: **The maintainer's skills live here too, generic.**
  `.claude/skills/` holds the review, the audits (security, UX, native,
  SEO since 2026-11-29), the dependency and upgrade checks
  (`/deps-upgrades`, every kind, in place of the crates-only `/cargo`
  since 2026-11-29; `/deps-align` since 2026-12-01), the tools check,
  the coverage check, and since 2026-12-02 `/utilities` and `/offsites`,
  each comparing this project with another, what every module draws on
  while built and tested, and the servers' and stores' docs, each the
  method alone; what is the starter's own is in a list beside them
  (`.claude/review.md`, `security.md`, `ux.md`, `native.md`, `seo.md`,
  `deps.md`, `tools.md`, `coverage.md`, `utilities.md`, `offsites.md`),
  which a new project rewrites for itself. Public and copied, so a guard keeps other projects' names,
  machines and addresses out (`tests/one_job.rs`); those stay in the
  git-ignored `CLAUDE.local.md`. Since 2026-12-10 `docs/skills.md` names
  each skill's list in a column, and the copies follow the maintainer's
  skills both ways: a change there copied in, made generic; a copy's
  gain any project could use sent back, never kept here alone.
- 2026-11-19: **The two helpers in `public/js/` are type-checked.**
  TypeScript (`typescript` 7.0.2) checks them in `npm run lint`, with
  JSDoc types and `jsconfig.json` (`checkJs`, `strict`); the globals they
  read from Leptos and htmx are in `jsconfig.types.d.ts`, which no browser
  loads. A wrong event field or a `null` element fails the lint, not a
  browser run. Node still runs checks only.
- 2026-12-02: **The helpers and the scripts have unit tests of their
  own:** `tests/js/` on Node's own test runner (`npm test`, in `npm run
  lint`), each helper run against a page of its own; `tests/scripts.rs`
  in the suite, the scripts' own lines run in bash on copies. Prettier
  (3.10.1, `npm run format:check`) keeps the JS, JSON and CSS in one
  style. As an islands app on this stack checks its own.
- 2026-12-02: **Every Alpine expression parsed by the CSP build's own
  parser** in the suite (`tests/requests/alpine.rs`, `tests/js/alpine.mjs`):
  `@alpinejs/csp` 3.17.5 in npm, its file byte for byte the vendored one,
  so the suite needs `npm ci`. A refused expression showed only in a
  browser before. As an islands app on this stack checks its own.
- 2026-11-17: **A page's name is written once, in `views/pages.rs`,**
  its title and its heading read from it, and a link that names the
  page. Six pages wrote it twice and the forgotten password's page named
  itself two ways (its title now has the heading's "?"); two kept it in
  a module of their own. A button's words stay the button's. As an
  islands app on this stack.
- 2026-11-02: **One command a block, a hint above it, no `#` comment on
  it.** The copy button copies a block, and it should copy the command
  alone. A pipeline split over lines by `&&` stays one block, and so does
  text pasted into a file (a Caddyfile, a unit), its comments the file's
  own. As an islands app on this stack.
- 2026-10-31: **Updates once a month, of releases two weeks old**
  (`docs/prerequisites.md`, Updates). Emulator 37.2.13, two days old, cost
  a day: it crashed every Android lane on both Macs. Security fixes don't
  wait. As an islands app on this stack.
- 2026-11-26: **Cargo holds the two weeks for the crates**
  (`[registry] global-min-publish-age = "14 days"`, `.cargo/config.toml`,
  cargo 1.100 or newer): a resolve passes over a release under 14 days
  old unless `Cargo.lock` holds it and the update leaves it locked, in
  all three workspaces. A security fix lifts it on its one command
  (`docs/prerequisites.md`, Updates); a full `cargo update` fails until
  that fix is two weeks old. As an islands app on this stack.
- 2026-11-29: **npm's packages under two weeks held by `overrides`**
  (`package.json`): npm has no age rule, so a fresh install would take
  brace-expansion 5.1.0 (2026-11-23); held at 5.0.13. On 2026-12-07,
  5.1.0 two weeks old, held at 5.1.0, since dropping the override would
  take 5.1.4 of that day. As an islands app on this stack. Replaced
  2026-12-09 (below).
- 2026-12-09: **npm's two weeks held by npm itself:** `.npmrc`'s
  `min-release-age=14`, the override gone. The call above rested on npm
  having no age rule; npm 11.20 has one. A fresh resolve under it takes
  brace-expansion 5.1.0, without it 5.1.4. A fix under two weeks old
  lifts it on its one command (`prerequisites.md`, Updates).
- 2026-12-09: **The JS tests and `ci/` type-checked** by a config of their
  own, `jsconfig.node.json` with Node's types (`@types/node`, Node 24's
  line): in `jsconfig.json` Node's globals would reach the page's
  scripts. **One Rust floor, 1.100** (`prerequisites.md`), the cargo the
  two weeks need. **rustc's crash reports into `target/`** (`RUSTC_ICE`).
- 2026-12-09: **GitHub Actions stays off** (the maintainer's call): the
  checks run on the Macs, a commit's runs by `ci/run.sh` at its hash, its
  lines in the one results log. `.github/workflows/ci.yaml` stays for a
  project that turns Actions on; this repo runs none of it.
- 2026-10-03: **Generators run in a scratch `git worktree`**, their files
  brought over with editing tools, so every change shows as a diff.
- 2026-10-05: **The maintainer commits:**
  `git status --short && git add . && git commit -m "..." && git push`.
  Commit messages name no tool or AI.
- 2026-10-15: **CLAUDE.md holds rules only, under 8 KB.** Knowledge lives
  in `docs/`, read when a task touches it; a rule a test can check becomes
  a test.
- 2026-10-27: **The page reaches the glass (`viewport-fit=cover`).** The
  template starts every app, and an app's coloured header or photo should
  run to a phone's edges from day one. The sides read the safe-area insets
  through one pair of variables; a helper (`public/js/safe-area.js`) marks
  the camera's side, as iOS reports the inset on both, and says `none`
  where Chrome on an iPhone keeps its own view clear. `md` and `lg` ask for
  480px of height too, so a phone on its side keeps the phone's layout.
  From an islands app's measurements on an iPhone, iOS 27.2. It brings back
  what was dropped on 2026-10-05 (`tried-and-dropped.md`).
- 2026-10-28: **A turn glides the page's sides over 500ms.** The angle
  that names the camera's side comes after the turn, so the side jumped;
  the pair is registered with `@property` and eases out instead. 200ms
  still read as a jump. `none` comes from the window's shape at once, so
  Chrome on an iPhone no longer shows the inset for a moment. From an
  islands app on an iPhone, iOS 27.
- 2026-10-29: **The page's top adds the top inset, CSS first.** The app's
  webview fills a phone's screen, so the status bar lies over the header
  (iOS by `viewport-fit=cover`, Android by `enableEdgeToEdge`). The header,
  the skip link and the 429 page add `--safe-area-top`, 0 in a browser and
  the home-screen app. The webview padded in native code is the fallback
  for old Capacitor apps, not this. `standalone:` stays its own job, room
  beside iOS's blur. From an islands app on this stack.
- 2026-11-02: **The foot follows the bottom inset, not `standalone:`.**
  What floats at the foot stands 12px over `--safe-area-bottom`, as iOS
  and Android place a floating button. `standalone:` matched the
  home-screen app alone; the app's webview reaches the glass too, and its
  button sat in the rounded corner. From an islands app on this stack.
- 2026-10-29: **The app's pictures by script, iOS's top only**
  (`src-tauri/screens.sh`). `adb` swipes and turns an emulator; `simctl`
  has no command for either, so a Simulator's foot and side stay checks by
  hand. Driving the Simulator app through System Events lost its device
  windows in an islands app on this stack, and Facebook's `idb` is one more
  install. Apple's UI tests (XCUITest) could swipe and turn: untried.
- 2026-10-29: **The Linux app is an AppImage built in a Docker box of
  Ubuntu 22.04** (`src-tauri/linux.sh`). Tauri's Linux bundlers run only
  on Linux and the app links against WebKitGTK, so `cargo zigbuild`, the
  server's way, cannot build it. AppImage alone, the program as the Mac's
  `.app` and Windows' `.exe` are. Ubuntu 22.04 over Debian 12 for its
  older glibc (2.35), which reaches one more long-term release. The
  AppImage plugin unpacked in the box: Docker Desktop's emulation refused
  its AppImage.
- 2026-10-29: **Android's status bar takes the page's colour,** fading
  down, with Google's `GradientProtection`: a scrolled page ran on under
  the see-through bar. The colour is read from the page's `theme-color`,
  so the app holds no copy. From an islands app on this stack.
- 2026-11-17: **Android's system buttons follow a day-night switch**
  while the app runs: `enableEdgeToEdge` again in
  `onConfigurationChanged`. It reads the scheme once a call, and the
  activity outlives the switch (`uiMode` in `configChanges`), so the
  buttons stayed light under a dark page. From an islands app on this
  stack. Since 2026-11-30 androidx does it: activity 1.13 sets the bars
  again at every configuration change, and the app's own second call is
  gone.
- 2026-12-07: **A display-size change remakes Android's activity, and its
  old webview goes with it.** `density` stays out of `configChanges`:
  followed in place, WebView 124 and 134 kept the old width (an islands
  app on this stack). Tauri leaves the old activity's webview running
  (tauri #16668, open): the probe of 2026-12-07 counted one more page,
  hidden and still loaded, at every change, a navigation-mode switch too.
  `onDestroy` takes it off and destroys it, as that app does; the app
  lane's `a_display_size_change_leaves_one_page` holds it.
- 2026-12-07: **Android's text size and Bold text are followed in place,**
  the page kept: `fontScale` and `fontWeightAdjustment` in
  `configChanges`, and `onConfigurationChanged` sets the webview's text
  zoom, which Chromium reads only at the webview's making (`AwSettings`;
  its `onConfigurationChanged` leaves it). Remade, the page went back
  through the start page and lost its scroll. Bold text the webview never
  reads: kept, the page simply stays. As an islands app on this stack;
  the app lane's two `…_keeps_the_page` tests hold it.
- 2026-12-09: **The site knows it is in the app** (the maintainer's call,
  the hybrid frameworks' way): both apps add ` oxisle-app` to the
  webview's user agent (Android's `MainActivity`, the iOS app's own
  plugin, `src-tauri/app-mark/`, as Tauri and wry only replace the whole
  agent), and `render_page` draws `data-app` on `<html>`, the apps'
  viewport with no pinch, and on iOS the text following Dynamic Type
  (style/tailwind.css); every page says `Vary: User-Agent`. The start page
  waits up to a second for the word on a phone. A browser keeps its pinch.
- 2026-12-07: **Bold text is drawn by the site, from the app's word:**
  Android's `MainActivity` puts `BOLD_TEXT_AGENT` at the end of the
  webview's user agent while Bold text is on, `render_page` marks
  `<html>` with `data-bold-text`, and the stylesheet steps every weight
  up; at a change the activity marks the open page itself. The webview
  never reads the setting, and a user agent no browser sends marks
  nothing on the web. Pages carry a nonce each, so no cache serves one
  marked page to another visitor. As an islands app on this stack. The
  iPhone needs none of it: its WebKit draws the system font's text bolder
  under Bold Text by itself, the page's own text with it (the Simulator's
  Safari and the iPhone app, Bold Text off and on, 2026-12-07), so no
  plugin and no word.
  It holds while the site's text is the system font: a font of its own
  loses it, and then the iPhone needs the app's word too, as an islands
  app on this stack has for its Dynamic Type text.
- 2026-10-29: **The app hands calls, mails and texts to the system.** On
  Android the webview opened a footer's phone number itself and showed
  its error page with no way back. `tauri-plugin-opener`, used from Rust
  alone, keeps the app without a capabilities file. From an islands app on
  this stack.
- 2026-10-29: **The pictures take one device at a time, on emulators of
  their own.** The script boots each device that is off and shuts it down
  before the next: all booted at once took a Mac's load to 115. Its
  `-full` emulators run at full density, so a camera cutout is its real
  size; the shared half-density pair doubles it. From an islands app on
  this stack.
- 2026-10-27: **Two small helpers are the only project JavaScript:** the
  htmx and islands glue, and the safe-area mark. Each one job, no page
  logic; `src/paths.rs` names both.
- 2026-10-22: **No linter runs on its own in the editor**
  (`.vscode/settings.json`): no `cargo check` on save, which fought the
  watch loop for `target/`. Clippy runs in the checks; rust-analyzer's own
  errors stay. As in an islands app on this stack.
- 2026-10-28: **The stylesheet is checked twice, as in an islands app on
  this stack.** In the editor, `.css` opens in the Tailwind extension's
  mode, which knows v4 (`source()` on the import broke VS Code's own
  parser), with its lint on. In the checks, `npm run lint`: ESLint with a
  Tailwind-aware parser, for unknown properties and features too new for
  Baseline, which Tailwind's build passes silently. Node runs this check
  only; the build still needs none. Since 2026-12-02 ESLint reads the JS
  (`@eslint/js`'s recommended set, the helpers as classic scripts with a
  page's globals, the tests as Node's modules) and the JSON (`@eslint/json`)
  too, as an islands app on this stack lints its own.
- 2026-10-21: **One job, one implementation is Rule no. 1,** first in
  CLAUDE.md, and a one-job break that could come back gets a guard in
  `tests/one_job.rs`. An islands app on this stack drifted into three
  folds, two sending states and a title per page; its guards kept them
  one.
