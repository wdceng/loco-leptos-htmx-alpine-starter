# Security

What the template defends against, what was reviewed, what it accepts, and
what an app must add as it grows. How each layer works is in
`architecture.md`, "Security". How to report a hole: `SECURITY.md`.

**Keep this page true.** A change to auth, sessions, headers or the CSP
updates it in the same commit.

## What it defends against

| Threat | Defence | Where | Test |
|---|---|---|---|
| Script injection (XSS) | Leptos escapes every value; a CSP with a nonce per page, no `'unsafe-inline'`, no `'unsafe-eval'` | `src/render.rs`, `config/*.yaml` | `tests/config.rs`, `tests/requests/security_headers.rs` |
| Script gadgets (injected HTML turned into code by a library that reads attributes) | htmx without `hx-on`, Alpine's CSP build only, so no attribute is ever `eval`ed; no project JavaScript but the two helpers in `public/js/`; the libraries vendored byte for byte from npm, checked before they came in | `src/views/layout.rs`, `public/vendor/` | `tests/config.rs`, `src/paths.rs` |
| SQL injection | `query!` and Sea-ORM, parameters only | `src/sql.rs`, `src/models/` | the compiler, `.sqlx/` |
| Clickjacking | `frame-ancestors 'none'`, `X-Frame-Options: DENY` | `config/*.yaml` | `tests/config.rs` |
| Downgrade, sniffing | HSTS with preload, `nosniff` | `config/*.yaml` | `tests/config.rs` |
| Cross-origin leaks | COOP, COEP, CORP, `Referrer-Policy` | `config/*.yaml` | `tests/config.rs` |
| Brute force, mail flooding | Rate limits per visitor, per /64 for IPv6; a stricter bucket shared by the auth forms' posts (sign-in, sign-up, forgotten password, a new welcome mail); the second step's code and a new code on a bucket of their own, ten then one a minute; a post another site sent spends a token before its 403; the mails to unverified addresses (welcome, again, a reset link) on one bucket for the whole site, a hundred then one a minute, so many visitors together can't spend the mail service's quota; no bucket state on an allowed answer, so a bot can't pace itself under the limit | `src/middleware/rate_limit.rs`, `src/app.rs`, `src/mailers/auth.rs` | `tests/requests/rate_limit.rs`, `stack.rs`, `tests/config.rs` |
| Which emails have accounts | Every refused sign-in is the same page after one password check, a dummy one for an unknown email; a taken email signs up like a new one; the forgotten-password and new-mail forms answer every address alike and at once, the lookup, the write and the mail after the answer (`after::answer_first`), so the time tells nothing | `src/controllers/login.rs`, `register.rs`, `forgot.rs`, `verify.rs`, `src/hashing.rs` | `tests/requests/login.rs`, `register.rs`, `forgot.rs`, `verify.rs` |
| Someone else's address | An unverified account can't sign in; the welcome mail's link opens a page whose button verifies, so a mail scanner that opens it verifies nothing; the link works for a day | `src/controllers/verify.rs`, `src/models/users.rs` | `tests/requests/verify.rs` |
| One mailbox, two accounts | An address is stored and looked up lowercase, its domain in the ASCII form (UTS-46) that validator and lettre read it in, so a decomposed, full-width or punycode spelling of one domain is one account | `src/models/users.rs` | `tests/requests/register.rs`, `tests/requests/login.rs` |
| Weak passwords | 8 to 128 characters, everywhere one is set | `src/models/users.rs` | `tests/requests/register.rs`, `reset.rs` |
| Hashing as a denial of service | Argon2id off the async threads, four at once, each permit held until its hash ends, not its request | `src/hashing.rs` | `src/hashing.rs` |
| A reset token leaking | Works once, for 30 minutes, used up in the new password's own write; the row keeps its SHA-256, the verification token's too, so a copy of the database opens no link; its page sends `no-referrer` and `no-store`; the log names its route, never the token | `src/controllers/reset.rs`, `src/middleware/request_log.rs` | `tests/requests/reset.rs`, `src/middleware/request_log.rs` |
| Whoever knows an address replacing its live link, or filling its inbox | A new reset or verification link at most once in 30 minutes an account (`LINK_MAIL_MINUTES`), decided by the database in the link's own write (`users::Model::renew_link`), so posts at once mail one: the link mailed stays the one that works, and every post gets the same page | `src/models/users.rs`, `src/controllers/forgot.rs`, `src/controllers/verify.rs` | `tests/requests/forgot.rs`, `tests/requests/verify.rs`, `tests/models/users.rs` |
| A token that can't be revoked | None: Loco's JWT API is unmounted, and no config carries a JWT key | `src/app.rs`, `config/*.yaml` | `tests/requests/not_found.rs`, `tests/config.rs` |
| An admin's password stolen | A second step after the password: six digits by mail, no session until they're right; the code kept as its digest with the cookie's secret, so a copy of the database reads none; 10 minutes, 5 tries across new codes, a new one at most once a minute, the code never in the mail's subject; the wrong codes counted per account across sign-ins (`auth_events`), the wait, the try and its record in one write, so codes posted at once go one after another; a right code closes its sign-in in that write, so a second post of it opens no second session, and a sign-in closed meanwhile counts no try; a right password brings no fresh tries: after 5 the account waits before a code is checked or mailed, a second doubling to 5 minutes, and the person is mailed at the fifth; a new password (`Session::set_password`) or the account's deletion ends any sign-in waiting | `src/models/sign_ins.rs`, `src/models/auth_events.rs`, `src/controllers/login.rs` | `tests/requests/sign_in_code.rs`, `tests/models/sign_ins.rs` |
| A member on an admin's page | The page takes `Admin`: nobody signed in goes to the sign-in, another role gets a 403; the role read from the database on every request, so a change holds at once; a sign-up is a member, an admin given from the command line alone, its password set through a printed one-time link (30 minutes, once), never typed on the command line | `src/controllers/signed.rs`, `src/models/roles.rs`, `src/tasks/user_create.rs` | `tests/requests/roles.rs`, `tests/tasks/user_create.rs`, `tests/requests/reset.rs` |
| A session left open elsewhere, or taken from an unlocked computer | The account page lists every browser signed in, by its `User-Agent` and last use, each signed out on its own or all but this one, a sign-in waiting for its code with them; every way in closed in one place (`Session::close_ways_in`); a new password needs the current one and signs out every other browser; deleting the account asks for the password once the last proof is older than 15 minutes (`Session::proven`); a password asked again goes through `Signed::confirm_password` alone (guarded), counted per account in the wrong codes' streak before the hash is checked, in one write, so tries posted at once meet the wait, the try, the check and what it decides in a task of their own, so a request dropped mid-check leaves no right password counted wrong; after 5 the account waits, the person mailed at the fifth, the browser named; a right one proves the session; a new password or the account's deletion writes only while its session is open, so a reset or another browser's change meanwhile wins and the browser is signed out | `src/controllers/account.rs`, `src/controllers/signed.rs`, `src/models/sessions.rs`, `src/models/auth_events.rs` | `tests/requests/account.rs`, `tests/models/sessions.rs`, `tests/models/auth_events.rs` |
| A password changed by someone else | The person is mailed at every new password, from the account page or the reset link, with the browser named and a link to choose another (OWASP ASVS 4.0.3, 2.2.3) | `src/mailers/auth.rs`, `src/controllers/account.rs`, `src/controllers/reset.rs` | `tests/requests/account.rs`, `tests/requests/reset.rs` |
| A sign-in sent to another site (an open redirect) | No `next=` in the address: the page to come back to is kept in a cookie of the site's own shape, set only where a page load is refused for want of a session; the site's own path alone (one slash, no backslash, visible ASCII), checked again as it is read, a planted one leading home; 15 minutes (an admin's code lasts 10), used once, taken away at a sign-out and the account's deletion | `src/return_to.rs`, `src/controllers/signed.rs`, `src/controllers/login.rs` | `src/return_to.rs`'s tests, `tests/requests/login.rs`, `tests/requests/sign_in_code.rs`, `tests/requests/account.rs` |
| A stolen session | A row per sign-in, closed at sign-out and by a new password, in the new password's own write; a sign-in checked against the old password opens none after it; 12 hours; the row keeps the secret's SHA-256, so a copy of the database signs nobody in; the cookie `HttpOnly`, `SameSite=Lax`, `Secure` and `__Host-` over HTTPS; the page that names who is signed in, the account's, `no-store`; a guest page sends a signed-in person there (`Guest`) | `src/models/sessions.rs`, `src/cookies.rs`, `src/secret.rs`, `src/controllers/login.rs`, `src/controllers/account.rs`, `src/controllers/signed.rs` | `tests/models/sessions.rs`, `tests/requests/login.rs`, `tests/requests/account.rs`, `tests/requests/canaries.rs`, `tests/requests/reset.rs` |
| Another site's page posting our forms (CSRF) | One layer on every route, tower-http's `CsrfLayer` (`CrossSite`), refuses a post the browser says came from another site (`Sec-Fetch-Site`), or, from an old browser without it, whose `Origin` is not our host, with a 403 before the handler or its body is read, the site's error page for a browser; the cookie isn't sent with another site's post (`SameSite=Lax`) | `src/middleware/cross_site.rs` | `tests/requests/cross_site.rs`, `canaries.rs` (every POST), `stack.rs`, `login.rs`, `register.rs`, `forgot.rs`, `reset.rs`, `verify.rs` |
| Big or slow requests | 64 KB body limit, 15 s timeout; the avatar's upload its own 10 MB and 110 s | `config/*.yaml`, `src/middleware/timeout.rs` | `tests/config.rs`, `e2e/tests/limits.rs` |
| A file uploaded to hurt the server | Only the avatar's route takes more than 64 KB, 10 MB at most, on the auth bucket; decoding is the check, a JPEG, PNG or WebP at most 6000 pixels a side, refused from its header where it would take more than about 144 MB decoded (a 16-bit picture), off the async threads, four uploads read and made at once, the rest waiting before their bodies are read (about 1.2 GB at the peak; four slow senders can hold every place until the timeout); one avatar's save, or an account's deletion with its file, at a time and in a task of its own, so two saves never take each other's file; only the JPEG the server made is kept, named by its hash, so no name a visitor sends reaches the disk; written to a part file, synced to the disk, then renamed, so a power cut leaves no short file under its name, a failed write no part; only such names are served | `src/uploads.rs`, `src/controllers/account.rs`, `src/controllers/uploads.rs` | `src/uploads.rs`, `tests/requests/account.rs` |
| Bypassing the CDN | Firewall to Cloudflare only, the origin key, dropped from Caddy's log | `production.md`, "Caddy's log" in the three deploy docs | by hand |
| The box itself | SSH from one address, by key alone, three tries, no forwarding; the kernel drops faked senders and ICMP redirects and hides its addresses; one-time jobs off; the journal 30 days and at most 1 GB | `production.md`, "Firewall", "The box", "Log retention" | by hand (`journalctl -u ssh`, `sysctl`) |
| Another service on the box | Each unit's database its own user's alone (`0700`, `0600`); no capabilities, an ordinary service's system calls and sockets, no link-local address (a cloud's metadata service); the app on loopback even without its `BINDING`; Caddy's admin API a socket only `caddy` and root reach, so no process reads the origin key or loads a config; Caddy itself behind the same walls, its certificates the only thing it writes; the app's ports, 5150 to 5159, opened by root and Caddy alone (nftables), so no other process on the box names its own `CF-Connecting-IP` to the rate limiter; Caddy passes that header on only from Cloudflare's addresses, so a process holding the origin key can't either | the units, "Caddy's admin socket", "Caddy's hardening", "Cloudflare's addresses" and "The app's ports on loopback" in `production.md`, `staging.md`, `dev-server.md`; `config/*.yaml` | `tests/config.rs`; by hand (`stat`, `systemctl is-active`, `ss -ltn`, `runuser -u nobody -- curl`) |
| Secrets when deployed | Production's mail account required, and refused at boot while empty or a placeholder, its security contact and domain (`server.host`) too; no signing key anywhere to leak | `src/deploy_checks.rs`, `config/*.yaml` | `src/deploy_checks.rs`, `tests/config.rs` |
| Personal data in logs | No email address in any log line, and no token: a request is logged by its route; a failed mail by its kind and code alone, never the SMTP server's text, which can name the recipient (`send_now`, not Loco's `deliver_now`, which logs it); the journal keeps 30 days | `src/controllers/`, `src/middleware/request_log.rs`, `production.md` | `src/middleware/request_log.rs`, by hand |
| A secret in a `Debug` | A typed password is `hashing::Password`, which prints `Password(..)` and never serialises; a link's token, a mailed code and the signed-in user's row print none, so a log line or a panic shows no secret | `src/hashing.rs`, `src/controllers/` | `tests/printed.rs`, `tests/one_job.rs` |
| The welcome mail as someone's message | No name the visitor typed in the welcome or the reset link's mail, which go to addresses nobody verified; the subject is the app's | `src/mailers/auth.rs`, `src/views/mail.rs` | `tests/requests/register.rs` |
| Lines of someone else's in a mail | The name, the one field a visitor types that a mail repeats, is one line: a line break or another control character is refused with the name's rule; a tab or a pasted line or paragraph separator becomes a space, and the marks that turn text around (U+202A to U+202E, U+2066 to U+2069) are dropped, before the check and the save | `src/models/users.rs` | `src/models/users.rs`, `tests/requests/register.rs` |
| The app's page handed to a browser by a cache, or back | Every page says it differs by the user agent (`Vary: User-Agent`): the apps' word draws `data-app` and a viewport with no pinch; no browser's request carries it | `src/render.rs` | `tests/requests/home.rs` |
| A link in the app opening a file or another app | The app hands the system only the schemes it names; any other goes nowhere | `src-tauri/src/lib.rs` | `src-tauri/src/lib.rs` |
| The app's session on another phone | Android's backup and its transfer to a new phone are off (`allowBackup`, `res/xml/data_extraction_rules.xml`): the webview keeps the session's cookie | `src-tauri/gen/android/app/src/main/` | `src-tauri/src/lib.rs` |
| Known-vulnerable crates and npm packages | `cargo audit` over the three locks and `npm audit`, against the accepted list (`security/advisories.mjs`), with every suite run (`testing.md`, Advisories); `cargo audit` as the production deploy's first gate (`production.md`), and in CI when Actions is on | `.cargo/audit.toml`, `.claude/deps.md` | the suite's `advisories` line, the deploy chain |

## The review of 2026-10-18

| # | Finding | Status |
|---|---|---|
| 1 | Login messages differ by case | **Not a finding:** Loco's `unauthorized` always sends the same body; the message only reaches the log |
| 2 | Login timing tells whether an email has an account | **Fixed:** a dummy hash, built at boot |
| 3 | An unverified account can log in | **Fixed:** refused, as Loco's own comment on `verify` promises |
| 4 | Seven-day tokens, no revocation | **Partly fixed:** one day. Revocation needs cookie sessions (below) |
| 5 | The reset link leads to a 404 | **Fixed:** the `/reset` page |
| 6 | Email addresses in the logs | **Fixed:** the `pid` instead; 30 days of journal |
| 7 | No lockout across addresses | **Accepted** (below) |
| 8 | `/_health` and `/_readiness` are public | **Accepted** (below) |
| 9 | No `security.txt` | **Fixed:** `/.well-known/security.txt` |
| 10 | Two advisories ignored in `cargo audit` | **Accepted**, each with its reason in `.cargo/audit.toml` |
| 11 | Registration timing tells whether an email is taken | **Fixed:** hashed before the duplicate check |
| 12 | No password rules | **Fixed:** 8 to 128 characters |
| 13 | Argon2 on the async threads | **Fixed:** `src/hashing.rs` |

## The review of 2026-10-31

As an attacker would: every route, the token flows, the logs, the
configs, the app, the dependencies.

| # | Finding | Status |
|---|---|---|
| 1 | Account pre-hijack: anyone registers someone's address with a password of their own, and a mail scanner's GET on the verification link verifies it | **Fixed:** the mail links to `/verify`, whose button posts the token; the mail says to ignore it without a sign-up. A press on a mail nobody expected is accepted (below) |
| 2 | The magic link is spent by a GET, which answers with the JWT: a mail scanner that follows it first gets the token, the person a refusal | **Fixed** (2026-11-02): gone with Loco's auth API, unmounted; no page sends a magic link |
| 3 | Live tokens in the journal: Loco's logger wrote the whole address, the reset link's query included | **Fixed:** `src/middleware/request_log.rs` logs the route's pattern or the path, never a query |
| 4 | Addresses were case-sensitive: one mailbox, two accounts | **Fixed:** lowercase, stored and looked up |
| 5 | The welcome mail's subject carried the visitor's name, to any address | **Fixed:** the app's name |
| 6 | Staging and the dev server booted on a JWT secret in git when their secrets file had none | **Fixed:** no default, and refused empty or `replace_me` everywhere deployed; since 2026-11-02 no config has a JWT key at all |
| 7 | A verification link never expired | **Fixed:** a day; resending the mail gives a new one |
| 8 | A password reset left a pending magic link open | **Fixed:** the reset clears it |
| 9 | The app handed every unknown scheme to the system (`file:`, `intent:`) | **Fixed:** the schemes it names; the rest go nowhere |
| 10 | An API key per account that no route takes | **Accepted** (below) |
| 11 | `unsafe-libyaml` unmaintained, through Loco's YAML | **Accepted:** a warning, no advisory; re-check when Loco moves |
| 12 | The vendored htmx and Alpine | **Checked:** no advisory found. Checked again before going live (below) |
| 13 | Every allowed answer carried `x-ratelimit-limit` and `x-ratelimit-remaining`: a bot reads its tries left and paces itself just under the limit | **Fixed** (2026-11-02, from an islands app on this stack): only the 429 says how long to wait |

## Accepted risks

- **No lockout per account.** Limits are per visitor: ten posts to the
  auth forms at once, then one every 30 s, about 120 guesses an hour from
  one address.
  A lockout per account would let anyone lock a victim out.
- **Public health routes.** Loco's `/_health` and `/_readiness` say whether
  the database and queue are up. Behind Cloudflare and the origin key, only
  Cloudflare reaches them. Without a CDN, restrict them in Caddy.
- **`/up` answers any origin.** The app's start page reads it from
  outside the site (`Access-Control-Allow-Origin: *`). It says `ok` and
  nothing else, and no cookie is sent with it.
- **A few milliseconds in the sign-up, `/forgot` and a new welcome
  mail.** A real account, or a new one, costs a database write and a
  queued mail; an unknown or taken one costs neither. The mail itself is
  sent in the background.
- **One ignored advisory.** `paste`, an unmaintained compile-time crate
  Leptos brings (`.cargo/audit.toml`); nothing of it reaches the binary or
  the bundle. Re-check after each Leptos upgrade.
- **An API key per account, unused.** Loco's starter mints one at
  registration (`lo-<uuid>`); no route takes it. An app that offers API
  keys stores them hashed and lets a user replace one.
- **A press on a welcome mail nobody expected.** Someone who presses
  "Verify my email" on it verifies an account another registered with
  their address and a password of their own. The mail and the page say to
  ignore it; "forgot password" takes the account back. A new password at
  verification would close it, at the cost of every new user typing one
  twice.
- **A proxy's own logs.** The app logs no token; a proxy that logs
  addresses (a `log` line in Caddy's block, a log push at Cloudflare) holds
  them. The reset token works once, for 30 minutes.

## When your app grows

Each of these brings its own risks. The template has none of them yet.

- **A magic link that signs in:** it opens a page whose button posts the
  token, as `/verify` does, and the session starts there. Loco's
  `GET /api/auth/magic-link/{token}`, unmounted with its API, was spent by
  a mail scanner that followed it first, and answered it the JWT (the
  review of 2026-10-31, #2).
- **A client that wants tokens** (a phone app of its own, another
  server): mounting Loco's auth API again brings back a JWT key in every
  config, required and refused while a placeholder, and tokens that can't
  be revoked before they expire.
- **A second factor:** passkeys or an authenticator app, recovery codes.
  Passkeys inside the Android app, as an islands app on this stack found
  on a real phone, need all of:
  - the WebView's passkeys switched on in `MainActivity.kt`
    (`WEB_AUTHENTICATION_SUPPORT_FOR_APP`);
  - `/.well-known/assetlinks.json` naming the package and each key the
    builds are signed with, production's Play's app signing key alone,
    the dev-server's and staging's the Macs' debug keys beside it
    (`development.md`, "The app"), with **both** relations,
    `common.handle_all_urls` and `common.get_login_creds`: the second alone
    is refused, "RP ID cannot be validated" (50152);
  - the relying party accepting the app's own origin beside the site's,
    `android:apk-key-hash:` and the signing key's SHA-256 in base64url, one
    per key: the WebView signs with it, "origin does not match" otherwise;
  - a Google account on the phone, an emulator's too.

  The iPhone's, passkeys and Password AutoFill both, need (Apple's
  "Supporting passkeys", as that app found on a real iPhone):
  - a paid Apple team: a free one has no associated domains;
  - the app's entitlement naming the site, `webcredentials:<host>`;
  - the site naming the app in `/.well-known/apple-app-site-association`,
    `<team id>.<bundle id>`, both read from `tauri.conf.json` alone, so it
    names the app that is built. Served on every environment: it names the
    app, not a signing key. Apple's CDN reads it when the app is
    installed.
- **Web push:** on the sessions (`src/models/sessions.rs`), then `push.md`, the steps
  and the mistakes an islands app on this stack made adding it.
- **Your own htmx and Alpine attributes:** the libraries are in the
  template; what you write with them is yours. Addresses from `paths`,
  selectors and Alpine expressions as named constants, each Alpine
  expression proven in a browser under the CSP. A form's post is
  checked by the cross-site layer on every route, nothing to add.
- **Breached passwords:** the Have I Been Pwned range API, if the app wants
  NIST's full advice. An outbound call and a dependency: the app's choice.
- **A slowdown per account** for valuable accounts: a growing delay after
  failures, never a hard lock.
- **More kinds of upload** than the avatar: size and type limits, files
  stored outside the site folder, served with `Content-Disposition`. The
  avatar needs none: the server makes the JPEG it serves, under its hash's
  name, with `nosniff` and `Cross-Origin-Resource-Policy`.
- **Payments, health or other sensitive data:** their own rules apply; a
  pen test before going live.

## Before a pen test or going live

Nothing left of the template's domain, the security contact included:

```bash
grep -n "example\.com" config/production.yaml
```

No new advisories:

```bash
cargo audit
```

The nonce CSP is there:

```bash
curl -sI https://<domain>/ | grep -i content-security-policy
```

The real contact:

```bash
curl -s https://<domain>/.well-known/security.txt
```

- No advisory open for the vendored htmx and Alpine (`public/vendor/`):
  GitHub's advisories for `bigskysoftware/htmx` and `alpinejs/alpine`.
- The firewall and the origin key are set up (`production.md`).
- The journal keeps 30 days (`production.md`, "Log retention").
- GitHub's private vulnerability reporting is switched on, if the
  repository is public (`SECURITY.md` points to it).
