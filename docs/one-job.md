# One job, one implementation

Every job the app does has one component, constant or helper. Something
that does an existing job is built from it, never from classes or code of
its own, and a change to how the job looks or works is made there, for
every use. Look a job up here before adding a component, a constant or a
helper. A new job gets a row when it's built.

Why: code written over many sessions drifts. Without this list the same
button, row or check gets written a second and a third time, each a little
different, and a change reaches only one of them. Two ways for one job is
a **one-job break** (CLAUDE.md, Rule no. 1).

- **How to use it:** find the job, build from its row. A plan opens with
  it: the rows it checked, then the component it reuses, or the new job and
  its new row.
- **Guarded:** a row marked so has a test in `tests/one_job.rs` that fails
  on the job's pattern anywhere but its home.
- **One file, one job:** a Rust file past 800 lines before its tests
  fails there too, asking whether it holds two jobs: split it, or name it
  in `LONG_ON_PURPOSE` with its reason.

## Pages

| Job | Use | Where |
|---|---|---|
| Render a page | `render_page` (CSP nonce, shell, status) | `src/render.rs` |
| Whether a request asks for a page or a plain answer (`Accept` names HTML): the not-found page, the error pages. Guarded | `accepts_html` | `src/render.rs` |
| The document around every page: head, header, footer, skip link | `shell` | `src/views/layout.rs` |
| A page drawn as the phone app's: the apps' word read once (`render::asker`), `data-app` on `<html>`, the apps' viewport, the iOS app's text following Dynamic Type, `Vary: User-Agent`. Guarded (the copies of the word) | `APP_AGENT`, `Asker`, `data-app`, `:root[data-app]` | `src/views/layout.rs`, `src/render.rs`, `style/tailwind.css`, Android's `MainActivity.kt`, `src-tauri/app-mark/`, `src-tauri/offline/start.js` |
| The system's Bold text on the page: the app's word read once, one mark on `<html>`, every weight a step up. Guarded (`bold_text_steps_every_weight_the_views_use`) | `BOLD_TEXT_AGENT`, `data-bold-text`, `:root[data-bold-text]` | `src/views/layout.rs`, `src/render.rs`, `style/tailwind.css`, Android's `MainActivity.kt` |
| A page's language, title, description, robots tag, canonical address, structured data, and whether it knows its visitor is signed in (the header's sign-in left out) | `PageMeta` | `src/views/layout.rs` |
| A page's address in the head, its canonical and `og:url`, and after a move in place the same, carried by htmx's partials. Guarded | `page_address`, `moved_head`; never a script of ours | `src/views/layout.rs` |
| A link preview (Open Graph, X's card): every page's, from the shell | `shell` with `Address`; the picture `OG_IMAGE`, the language `OG_LOCALE` | `src/views/layout.rs` |
| A value each app fills in: `TODO` in it, its file on the checklist. Guarded | "Start a new project"; production refuses a name or description still `TODO` (`still_todo`) | `docs/development.md`, `src/deploy_checks.rs`, `tests/config.rs` |
| The browser tab's title: the page's name, then the app's. `PageMeta::title` holds the page's name alone, the tagline for home. Guarded | `full_title` | `src/views/layout.rs` |
| A page's heading and the line under it. Guarded | `TITLE`, `LEAD` | `src/views/classes.rs` |
| A page's name: its title, its heading and a link to it. A button's words stay the button's. Guarded | `pages` (`SIGN_IN`, `SIGN_IN_CODE`, `SIGN_UP`, `FORGOT_PASSWORD`, `VERIFY_EMAIL`, `ACCOUNT`, `NOT_FOUND`, `TOO_MANY_REQUESTS`, `PARTS`) | `src/views/pages.rs` |
| A page that only tells something: heading, one line, the way home (not found, errors, 429, the reset and verify links' answers, "check your mail"). Guarded | `Notice`; an error's words `wording` | `src/views/layout.rs`, `src/views/error.rs` |
| A dialog over the page, and the step it asks; its Cancel; a step beside a form, never a new tab (`no_page_opens_a_new_tab`) | `Dialog`, `DialogCancel`, opened and closed only by `opens` and `closes` (a modal `<dialog>`, its buttons' command taken over by `Navigation`'s `dialogs`; guarded by `every_dialog_opens_by_the_one_command`), and opened again after its form was refused by `Dialog`'s `opened` (`data-reopen`, the same `dialogs`), `DANGER_BUTTON`, `QUIET_BUTTON` (`src/views/layout.rs`, `BUTTON`'s shape), as the account's deletion | `src/views/parts.rs`, `src/islands/dialogs.rs` |
| A part folded under its heading. Guarded | `Fold` (`<details>`); a fold that ever needs animation or Alpine moves to an Alpine fold, the one way for all of them | `src/views/parts.rs` |
| A count beside what it counts | `Badge` | `src/views/parts.rs` |
| What floats over what: every `z-` | the scale in `docs/look.md` | `docs/look.md` |
| The app's name, anywhere | `APP_NAME` | `src/views/layout.rs` |
| The site's language: every page's `<html lang>`, the mails', the 429 page's, the manifest's. Guarded | `LANG` | `src/views/layout.rs` |
| The site in one sentence (meta description, manifest, llms.txt) | `DESCRIPTION` | `src/controllers/home.rs` |
| A control's classes, one constant a look, re-exported by the shell | the constants of `views/classes.rs` | `src/views/classes.rs` |
| The centred content column | `COLUMN` | `src/views/classes.rs` |
| The `<body>` classes | `BODY` | `src/views/classes.rs` |
| The not-found page | `NotFoundPage`, a `Notice` | `src/views/not_found.rs` |
| The 429 page, with the wait filled in | `too_many_requests::document`, `WAIT` | `src/views/too_many_requests.rs` |
| A page a mail's link opens with a token in its address: `no-referrer`, `no-store` | `render_token_page` | `src/render.rs` |
| A page no copy is kept of (`no-store`): one that names who is signed in | `render_private_page` | `src/render.rs` |
| A password set through a one-time link, the forgot mail's or the one `user:create` prints for the first admin: the form, done, expired | `ResetForm`, `ResetDone`, `ResetExpired`; the address `reset::PATH`, the link `AuthMailer::reset_link` | `src/views/reset.rs`, `src/controllers/reset.rs`, `src/mailers/auth.rs` |
| Email verification from the welcome mail's link: the button, done, no longer works | `VerifyForm`, `VerifyDone`, `VerifyExpired`; the address `verify::PATH` | `src/views/verify.rs`, `src/controllers/verify.rs` |
| The welcome mail again, with a fresh link: `/verify` without a token | `ResendForm`, `ResendSent`; the post `verify::RESEND` | `src/views/verify.rs`, `src/controllers/verify.rs` |
| Sign in; who is signed in, and the way out, on the account page | `LoginForm`; the addresses `login::PATH`, `login::LOGOUT` | `src/views/login.rs`, `src/controllers/login.rs` |
| The signed-in user's own page: their browsers, a new password, the account deleted | `AccountPage`, `AccountDeleted`; the addresses in `controllers::account` | `src/views/account.rs`, `src/controllers/account.rs` |
| A browser's name, from its `User-Agent` | `label_of`, `label_from` | `src/models/sessions.rs` |
| A sign-in's end, a session opened and its cookie handed over, after the password or its code | `open_session` | `src/controllers/login.rs` |
| A second step after the password: the mailed code, its tries and a new one | `SignIn` (`sign_ins`, the `signin` cookie), `CodeForm`, `AuthMailer::sign_in_code` | `src/models/sign_ins.rs`, `src/controllers/login.rs`, `src/views/login.rs` |
| What happened at the sign-in, and the account's wait after wrong codes and passwords asked again; the person told at the fifth. The wait's one line | `auth_events` (`record`, `waiting`, `failures`, `password_try`, `purge` at start), `AuthMailer::code_failures`, `login::too_many_tries` | `src/models/auth_events.rs`, `src/controllers/login.rs` |
| A new password, in one write with what it ends: the link's token, the other sessions, a sign-in waiting for its code, the count of wrong codes. Guarded | `Session::set_password` (`NewPassword::Set` from the mail's link, `Changed` on the account page) | `src/models/sessions.rs` |
| The person told their password changed: the account page's or the reset link's | `AuthMailer::password_changed`, `PasswordChangedMail` | `src/mailers/auth.rs`, `src/views/mail.rs` |
| A code drawn, two digests compared | `secret::drawn`, `secret::same` | `src/secret.rs` |
| What a user may do; a page for one role. Another role's request is a 403, the error page's | `Role` (`users.role`, read by SQLx); the extractor `Admin`, one an app adds a role | `src/models/roles.rs`, `src/controllers/signed.rs` |
| Asking for the password before a sensitive step, unless the person proved who they are within 15 minutes | `Session::proven`, `Session::prove` (`PROVEN_MINUTES`) | `src/models/sessions.rs` |
| A password asked again in a session: counted per account, the wait, the owner mailed at the fifth, the session proven when right. Guarded | `Signed::confirm_password` (`Confirmed`), `AuthMailer::password_failures`, `PasswordFailuresMail` | `src/controllers/signed.rs`, `src/mailers/auth.rs`, `src/views/mail.rs` |
| Sign up: the form, "check your mail" | `RegisterForm`, `RegisterSent`; the address `register::PATH` | `src/views/register.rs`, `src/controllers/register.rs` |
| A forgotten password: the form that mails the reset link | `ForgotForm`, `ForgotSent`; the address `forgot::PATH` | `src/views/forgot.rs`, `src/controllers/forgot.rs` |
| A link's 44px tap target, the shell's own links too. Guarded (`every_small_link_is_a_tap_target`) | `tap_target!` | `src/views/classes.rs` |
| A link on its own line, the next step from a page; an auth form's ways on, under it | `LINK`; `NextSteps` | `src/views/classes.rs`, `src/views/layout.rs` |
| A password's rule (8 to 128 characters), anywhere one is set | `password_problem` | `src/models/users.rs` |
| A new account's name (2 to 100 characters, one line) and email, checked before anything else; a typed or pasted name made one line and composed before the check and the save | `name_or_email_problem`, from `Validator` (`one_line`); `one_line_text` | `src/models/users.rs` |
| An email address as it is stored and looked up: lowercase, its domain in ASCII (UTS-46). Guarded | `normalized_email` | `src/models/users.rs` |
| A name in one Unicode form (NFC), so a letter pasted decomposed is stored as the one typed. Guarded | `composed` | `src/models/users.rs` |
| A request's line in the log: its route's pattern or its path, never a query | `RequestLog`, `logged_path` | `src/middleware/request_log.rs` |
| A request's time limit, an upload's its own; the upload form's wait in the browser | `TimeLimit`, `is_upload`; `UPLOAD_CONFIG` on `BusyForm`'s `config` | `src/middleware/timeout.rs`, `src/views/layout.rs` |
| Hash or check a password | `hashing::hash`, `verify`, `verify_dummy` | `src/hashing.rs` |
| A typed password, from the form on: never printed or serialised, read as text by its hash and its rules alone. Guarded | `hashing::Password` | `src/hashing.rs` |
| A secret in a struct: its own `Debug` leaves it out (a token, a code, a user's row). Guarded, a test each | a hand-written `Debug`, `finish_non_exhaustive` | `tests/printed.rs` |
| A sign-in's password check: the account, or none after the same work; a database error is an error, never "no account" | `users::Model::find_by_password` | `src/models/users.rs` |
| A public page search and AI assistants should know about: `/llms.txt` and `/sitemap.xml` read it | a line in `PUBLIC_PAGES` | `src/controllers/public_pages.rs` |
| A page's structured data: one JSON-LD block in the head, escaped. Guarded | `PageMeta::structured`, `json_ld` | `src/views/layout.rs` |
| An address on this site, absolute from `server.host`: a page's, a mail's link, `/sitemap.xml`, `/robots.txt`, `/llms.txt`, `security.txt`. Guarded | `absolute` (`Address::absolute` on a page) | `src/views/layout.rs` |

## Look

| Job | Use | Where |
|---|---|---|
| A colour in a view | the role tokens `primary`, `surface`, `ink`, `ink-muted`, `danger`, never a scale step | `style/tailwind.css` |
| A text field, and its refused look. Guarded | `FIELD`, red from its own `aria-invalid` | `src/views/classes.rs` |
| A field's label. Guarded | `LABEL`; one after another field `format!("mt-6 {LABEL}")` | `src/views/classes.rs` |
| A wait in words ("1 second"), and a wait in whole seconds, rounded up | `seconds`; `auth_events::seconds_left` | `src/views/layout.rs`, `src/models/auth_events.rs` |
| Text escaped by hand (a title, the sitemap) | `escaped` | `src/views/layout.rs` |
| A value the boot parked in the shared store: cloned out, or one field read where it lies on a request's path | `stored`, `stored_with` | `src/app.rs` |
| Every page the app draws, for a check over all of them (an id twice, a click that flips, Alpine, the links) | `every_page`, over `page_server` | `tests/requests/prepare_data.rs` |
| A fingerprint of files or the build (FNV-1a), never a secret's | `Fnv`, pulled into `build.rs` by its path | `src/fnv.rs` |
| A refused form: its title, its line, the refused field `aria-invalid` and pointing at the line, marked as it's left. Guarded | `PageMeta::refused`, `ProblemLine` (`PROBLEM`), `aria-invalid`, `aria-describedby` and `autofocus` on that field, Alpine's `x-on:change=CLEARS` with `shown="invalid"`, as `ResetForm`, `RegisterForm` and the account's password | `src/views/layout.rs`, `src/views/classes.rs`, `src/views/reset.rs` |
| A refused form tested: the field alone marked, focused and pointing at its line; or nothing refused | `assert_field_refused`, `assert_none_refused` | `tests/requests/html.rs` |
| A step just done, said above the form | `SaidLine` (`SAID`, `role="status"`), never the refusal's line, as the account page and the code's "a new code" | `src/views/layout.rs`, `src/views/classes.rs` |
| A grid's columns. Guarded | `grid-cols-N` or `minmax(0,1fr)`, never a plain `1fr` | `tests/one_job.rs` |
| A colour where CSS can't reach (`theme-color`, the manifest). The Android app reads the `theme-color` tag for its status bar, never a copy of its own. Each the hex of its role in `style/tailwind.css`; guarded, the pair changed together | `SURFACE_HEX`, `BRAND_HEX` | `src/views/layout.rs` |
| A form, and its submit button while htmx sends it. Guarded (no `disabled`, every form's `hx-sync`, the sending state in `BusyForm` alone) | `BusyForm`: `hx-sync="this:drop"` and `aria-busy` through Alpine; a failure a second try may cure keeps the form and says `NOT_SENT` under it; `BUTTON`: the `busy:` variant, delayed 200 ms (`busy:delay-200`), never `disabled` | `src/views/layout.rs`, `src/views/classes.rs`, `style/tailwind.css` |
| A click on what loads a page sets Alpine's state, never flips it. Guarded | `open = true`, never `open = !open` | `tests/requests/races.rs` |
| A tap outside closes at its end. Guarded | `pointerup` on the window, `$el.contains($event.target)` tested; never `pointerdown`, never Alpine's `.outside` | `tests/one_job.rs` |
| Less motion when the visitor asks | the one Reduce Motion rule, never `motion-reduce:` per class | `style/tailwind.css` |
| A control a finger taps | at least 44px tall (`min-h-11`), as `ResetForm`'s field and button | `e2e/tests/health.rs` checks |
| Room at the top in the home-screen app (a control under the clock) | the `standalone:` variant, on a phone: `standalone:max-md:pt-6` | `style/tailwind.css` |
| A gap at the page's foot, clear of the home indicator or gesture bar (anything floating there). Guarded | `calc(0.75rem + var(--safe-area-bottom))`; never `standalone:`, which misses the app's webview | `style/tailwind.css` |
| A gap at a side, clear of a turned phone's camera. Guarded | `max(gap, var(--safe-area-left))` and `…-right`, as `COLUMN`; never `env(safe-area-inset-*)` | `style/tailwind.css`, `src/views/layout.rs` |
| A gap at the page's top, clear of a status bar over it (the app's webview on a phone). Guarded | `calc(gap + var(--safe-area-top))`, as the header, the skip link and the 429 page; beside `standalone:`, never instead of it | `style/tailwind.css`, `src/views/layout.rs` |
| Which side of a turned phone keeps its inset | `data-safe-area` on `<html>`, set by the helper; a change glides over 500ms (`@property`) | `public/js/safe-area.js` |
| The desktop's lines, `md` and `lg` | Tailwind's widths plus a height of 480px, `max-md`/`max-lg` their opposites; a width check anywhere else follows them | `style/tailwind.css` |

## Files and addresses

| Job | Use | Where |
|---|---|---|
| A page's or a post's address, and every redirect: its controller's constant, its route mounted from it. Guarded (`every_address_constant_is_a_mounted_route`, `a_redirect_goes_to_an_address_constant`) | `PATH` and its siblings | `src/controllers/*.rs`, `src/paths.rs`, `src/uploads.rs` |
| Link a file in `public/` | its constant in `paths::assets` (generated, versioned) | `src/paths.rs`, `build.rs` |
| The icons and the manifest | `paths::FAVICON*`, `APPLE_TOUCH_ICON`, `MANIFEST` | `src/paths.rs` |
| The stylesheet's address, hashed or plain | `Assets::stylesheet` | `src/assets.rs` |
| The build's name, in the head and every page's `X-Build` | `Assets::build`, `BUILD_META`, `BUILD_HEADER` | `src/assets.rs`, `src/islands.rs`, `src/render.rs` |
| The AI skills' list: a row each, when and what. Guarded | `docs/skills.md` | `docs/skills.md`, `.claude/skills/` |

## Browser

| Job | Use | Where |
|---|---|---|
| An island's home: the module both halves compile. Guarded | `#[island]` in `src/islands.rs` or `src/islands/` alone (`every_island_lives_in_the_islands_module`) | `src/islands.rs` |
| Show whether islands run (example lazy island) | `IslandsCheck` | `src/islands.rs` |
| Move between pages without a reload. Guarded (`hx-boost`, `hx-target` and `hx-push-url` in the shell and `render.rs` alone) | a plain link or form inside the shell's `#page`, which boosts it; never a hand-written `hx-get` for a page | `src/views/layout.rs` |
| htmx's settings | `HTMX_CONFIG` | `src/views/layout.rs` |
| A status shown as a page in the region | `PAGE_STATUSES` | `src/islands.rs` |
| What a move needs beyond htmx: focus, announcement, Back's scroll, a newer build, a gateway's error, a move that never loaded said | `Navigation` | `src/islands.rs` |
| A move waiting, shown | the loading bar `#page-loading` (`PAGE_LOADING`), drawn by the stylesheet on htmx's request class, Back's through `<body>`'s `hx-indicator`; no island, no htmx indicator styles | `style/tailwind.css`, `src/views/layout.rs` |
| Which request is a move: none of htmx's request attributes on its sender. Guarded | `OWN_REQUEST`, named again in the loading bar's selectors | `src/islands.rs`, `style/tailwind.css` |
| A move that never loaded (no answer), said | the line `PAGE_NOT_LOADED` in `PROBLEM`'s look, under the header, drawn hidden by the shell, shown and read out by `Navigation`'s `waiting`, hidden at the next move or a move's page | `src/views/layout.rs`, `src/islands/waiting.rs` |
| Wake islands htmx swaps in, free the ones it takes out (Leptos's `$$dispose`), hand htmx the links, forms and `hx-*` put in later, and htmx's Chrome workaround | `public/js/htmx-islands.js`, the glue | `public/js/` |
| Something an island schedules again and again (a timeout, a frame) | `Job`, its callback made once; never Leptos's timer helpers, nor the browser's own timers outside it (tests refuse both) | `src/islands.rs` |
| The app: a window on the live site, on desktops and phones | `src-tauri/`, `run` in `src/lib.rs`, its start page `offline/index.html` and its script `offline/start.js`, the app's one script; the phones' projects in `gen/` | `src-tauri/` |
| A link that leaves the site in the app (a call, a mail, a text, another app, another site), handed to the system; any other scheme nowhere | `destination` in `src/lib.rs`, the system's schemes `SYSTEM_SCHEMES`, the site from `site_of` | `src-tauri/` |
| Pictures of the app on each device `testing.md` lists, one at a time, booted where it is off | `screens.sh` | `src-tauri/` |
| The app's links that leave it, tapped on the Android emulator | `links.sh` | `src-tauri/` |
| Android's webview client: wry's own, wrapped, a dead renderer's answer added (the app started again, once a minute at most); never a client of the app's own beside wry's | `RenderGuard`, `guarded` and `survived` in `MainActivity.kt` | `src-tauri/gen/android/` |
| A script the app runs in the page | a function in a file of `in-page/`, run by `inPage` (`MainActivity.kt`) | `src-tauri/` |
| What the device scripts share: the site, the builds with it, an emulator up with the app open, the devices shut down | `devices.sh` (sourced) | `src-tauri/` |
| The Linux app, an AppImage built in a Docker box of Ubuntu 22.04 | `linux.sh`, `linux/Dockerfile` | `src-tauri/` |
| The site on a phone without a store | the home-screen app (the web manifest), beside the store app by choice (`decisions.md`) | `src/controllers/manifest.rs` |
| "Is the site up?" for another origin (the app's start page) | `/up`, `up::PATH`; Loco's `/_ping` for everything else, since it allows no other origin | `src/controllers/up.rs` |
| A library in the page | a vendored file in `public/vendor/`, its version in its name, loaded by `Scripts` | `src/views/layout.rs` |
| A browser test: a session in the lane's browser, its page, waits, memory | `browse`, `Page` (`open`, `until`, `still`, `move_to`, `held`) | `e2e/src/` |
| Which browser a lane drives, and what it can do (DevTools or not) | `Browser` (`has_devtools`) | `e2e/src/browser.rs` |
| An app test: the app started afresh, its page, the system's side (what is in front, back to the app from another, a link followed out of it, the way to the site cut and put back), one call for both apps | `browse_app`, `browse_app_offline`, `Page::app_arrives`, `Page::app_online`, `Page::app_back`, `Page::app_follows_out`, `Page::on_top`; Android's through adb, the iOS app's through Appium (`appium.rs`, `device_ios.rs`) | `e2e/src/device.rs` |
| A browser test that doesn't apply to this browser, said and counted | `Page::skip` | `e2e/src/page.rs` |
| A press in a browser test: a mouse's, held for the preload, never the driver's element; its hover and its held button alone | `Page::press`, `Page::hover`, `Page::hold`, `Page::let_go` | `e2e/src/page.rs` |
| One of the site's scripts refused in a browser test, its dependants' errors expected | `Page::block`, `Page::allow_errors` | `e2e/src/devtools.rs` |
| The visitor's settings in a browser test (Reduce Motion) | `Page::emulate` | `e2e/src/devtools.rs` |
| The accessibility audit | `Page::axe` (axe-core in `e2e/vendor/`) | `e2e/src/devtools.rs` |
| The pages and links browser tests share, the failed move's line and htmx's line for no answer | `RESET`, `HOME_LINK`, `NOT_LOADED_SHOWN`, `NO_ANSWER_LOGGED` | `e2e/src/lib.rs` |
| A failed load a browser test causes on purpose | `Page::allow_failed_load` | `e2e/src/devtools.rs` |
| An answer of htmx's changed in a browser test (a deploy, a gateway's error, a 500, a slow answer), in every browser | `Page::answer_with` (`window.fetch` wrapped) | `e2e/src/page.rs` |

## Server

| Job | Use | Where |
|---|---|---|
| A query of the app's own | `sqlx::query!` on `sql::pool(&ctx)` | `src/sql.rs` |
| A transaction of the app's own, and every write that hands rows back (`RETURNING`, sqlx #4563). Guarded | `sql::write`: `BEGIN IMMEDIATE` | `src/sql.rs` |
| A picture someone uploads: checked, made with fixed settings, kept outside the site's folder, named by its hash, served for a year | `uploads::avatar`, `make_avatar` (off the async threads, a `Place` among `AT_ONCE`), `keep`, `forget`, `name_of`; `settings.uploads.path`; served by `controllers::uploads` | `src/uploads.rs`, `src/controllers/uploads.rs` |
| An element focused without scrolling the page | `focus_quietly` | `src/islands.rs` |
| A photo shrunk in the browser before it goes | a file field's `data-shrink` and `data-shrink-under`, the `shrink` the `Navigation` island arms | `src/islands/shrink.rs` |
| A user's avatar | `avatars::of`, `set`, `in_use`; the folder `Avatars`; every file change in `uploads::in_turn` | `src/models/avatars.rs` |
| A secret handed to a browser, kept as its digest | `secret::fresh`, `digest`, `is_secret` | `src/secret.rs` |
| A cookie written or read | `cookies::set_cookie`, `store`, `value` | `src/cookies.rs` |
| Where a sign-in leads: back to the page refused for want of a session, else home | `return_to::cookie` (kept by `to_sign_in`), `kept` (read by `open_session`); a sign-out's cookies `login::signed_out_cookies` | `src/return_to.rs`, `src/controllers/signed.rs`, `src/controllers/login.rs` |
| A signed-in session: opened, found, closed | `Session` | `src/models/sessions.rs` |
| "Is this a developer's machine or the tests?" (development, test, e2e) | `settings::is_local` | `src/settings.rs` |
| The app's typed settings | `Settings` | `src/settings.rs` |
| A rate-limit bucket | `site_bucket`, `auth_bucket`, `code_bucket`, `files_bucket`; on an auth form's POST alone, `auth_limited`; on the code's posts, `code_limited`; the site's mail, `mail_bucket` | `src/middleware/rate_limit.rs` |
| Who is signed in | `Signed`, a handler's extractor (nobody: to `/login`); `signed_in` read directly by the sign-out alone, which answers a visitor the same | `src/controllers/signed.rs` |
| A page for a visitor alone (the sign-in, the sign-up): someone signed in sent to the account. Guarded (`every_guest_page_sends_a_signed_in_person_to_their_own`, its list `GUEST`) | `Guest`, a handler's extractor | `src/controllers/signed.rs`, `tests/requests/canaries.rs` |
| A post another site's page sent, refused, logged by its route's pattern, its 403 the site's error page. Guarded | The layer `CrossSite`, tower-http's `CsrfLayer` on every route: `Sec-Fetch-Site` first, the `Origin` where an old browser sends none; never those headers read by our own code | `src/middleware/cross_site.rs` |
| A visitor's address, behind the proxy or not | `VisitorIp`, `key_source` | `src/middleware/rate_limit.rs` |

## Mail

| Job | Use | Where |
|---|---|---|
| A mail's HTML part, never a Tera template. Guarded (`a_mail_is_a_view`) | a component in `views/mail.rs`, wrapped by `document` | `src/views/mail.rs` |
| Send a mail: sender, link origin, subject and text, 5 s at most, after the answer, its failure logged without the server's text | `AuthMailer`'s `send` (`send_now`) | `src/mailers/auth.rs` |
| A mail to an address nobody verified, under the site's one mail bucket, asked before its link is written (the sign-up, a new welcome mail, a reset link) | `rate_limit::mail_allowed` (`MailLimit`, `settings.rate_limit.mail`) | `src/middleware/rate_limit.rs` |
| A new reset or welcome link, at most one in `LINK_MAIL_MINUTES`, decided in the one write | `users::Model::renew_link` (`Link`) | `src/models/users.rs` |
| Work after the answer, or that must outlive a dropped request, waited for at a stop. Guarded (`work_after_the_answer_is_waited_for_at_a_stop`, its list `SPAWNS`) | `after::spawn` | `src/after.rs`, `src/app.rs` (`serve`) |
| Work after the answer where the workers run in the background, awaited in the foreground (a mail, a form whose time must tell nothing) | `after::answer_first` | `src/after.rs` |

## Runs and merges

| Job | Use | Where |
|---|---|---|
| A results line, to its one log | `line`, `to_log` | `ci/lib.sh` |
| A hash's verdict: marked by its run, read by the merge | `mark` (`git notes --ref=ci`), `verdict_of` | `ci/run.sh`, `ci/lib.sh` |
| A merge into `main` (a task's branch, the instruction files' `claude-` branch); an epic has no branch | `ci/merge.sh`, never by hand | `ci/merge.sh` |
| The checks a task passes before its commit | `ci/check.sh` | `ci/check.sh` |
| A pushed task tip's run, started | `ci/watch.sh` under launchd, never a second watcher | `ci/watch.sh`, `ci/watch.plist` |
| A browser change's own lane tests, named for its run | `git notes --ref=ci-lane`, or `--lane` by hand | `ci/run.sh` |
| A path list matched against a change | `any_matches` | `ci/lib.sh` |
| The SQLx cache refreshed, from a copy of the development database | `ci/prepare.sh` | `ci/prepare.sh` |
| A script's command given its seconds (a lane, a device step) | `in_time`, sourced | `e2e/lib/in_time.sh` |
