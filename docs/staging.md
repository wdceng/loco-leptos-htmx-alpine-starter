# Staging

|            |                                          |
| ---------- | ---------------------------------------- |
| Server     | `<server>`, the SSH login, e.g. `root@203.0.113.10` |
| Directory  | `/srv/app/stg`                           |
| Unit, user | `app-stg.service`, `app-stg`             |
| Port       | 5151                                     |
| URL        | `https://<domain>`, e.g. `https://stg.example.com` |

Replace `<server>` and `<domain>` in the commands below. The directory, unit,
user and port are suggestions; if you change one, change it everywhere in
this file.

The port is the project's block of ten, its last digit the environment:
production 5150, staging 5151, the dev-server 5152, a release build tried
locally 5153 (`docs/decisions.md`). A second app on the box takes a block
of its own.

Deployed: the `app` binary, `hash.txt` next to it, `config/staging.yaml`,
`site/`, `secrets.env`.

Staging takes production's shape: the mail secrets required with no
default, a missing one stops the boot, and production's logs (JSON, info,
no backtraces). The work in progress goes to the dev server. The
differences:

| | staging | production |
|---|---|---|
| Binary profile | `release`: production's exact binary | `release` |
| Static cache | 60 s | one year |
| Search engines | `Disallow: /` and `X-Robots-Tag: noindex, nofollow` | `Allow: /` |
| Before a deploy | checks | checks, `cargo audit`, no placeholders |

The firewall, the log retention, the backups, the box's hardening, disk
and updates, the origin key and the mail account are set up once per
server and described in `docs/production.md`.

## Deploy

### Checks

The deployed commit's run, read from the run checkout (`testing.md`, The
runs at a hash); a merge's own commit reads the branch tip it merged,
where their trees are the same. Prints the green line, or the red one and
fails; where there is no run, runs `ci/check.sh`:

```bash
tip=$(git rev-parse -q --verify HEAD^2 || git rev-parse HEAD); verdict=''; if [ "$(git rev-parse 'HEAD^{tree}')" = "$(git rev-parse "$tip^{tree}")" ]; then verdict=$(git -C ~/Developer/oxisle-ci notes --ref=ci show "$tip" 2>/dev/null | head -1); fi; if [ -z "$verdict" ]; then ci/check.sh; else echo "$verdict" && test "${verdict#green: }" != "$verdict"; fi
```

The template's placeholders are fine on staging, not on production.
`secrets.staging.env` must exist and name the mail account: staging
requires it, as production does.

Try the release build locally first (http://localhost:5153). It builds into
`target/site-release`, so the watch loop on 5150 keeps running untouched,
and starts on a database of its own, never the watch loop's
`app_development.sqlite`:

```bash
LEPTOS_HASH_FILES=true LEPTOS_SITE_ROOT=target/site-release cargo leptos build --release --split &&
DATABASE_URL='sqlite://target/site-release/try.sqlite?mode=rwc' LEPTOS_SITE_ROOT=target/site-release PORT=5153 ./target/release/app start
```

### Build and deploy

```bash
test -f secrets.staging.env &&
LEPTOS_HASH_FILES=true LEPTOS_SITE_ROOT=target/site-release cargo leptos build --release --split --frontend-only &&
CARGO_TARGET_DIR=target/zig cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31 &&
rm -rf dist && mkdir dist &&
cp target/zig/x86_64-unknown-linux-gnu/release/app dist/app &&
cp target/release/hash.txt dist/hash.txt &&
cp -r target/site-release dist/site &&
ssh <server> "mkdir -p /srv/app/stg/config" &&
ssh <server> "systemctl stop app-stg" &&
ssh <server> "cd /srv/app/stg && { [ -f app ] && cp app app.prev; [ -f hash.txt ] && cp hash.txt hash.txt.prev; [ -d site ] && rm -rf site.prev && mv site site.prev; true; }" &&
ssh <server> "[ -d /var/lib/app-stg ] || exit 0; cd /var/lib/app-stg && rm -rf db.prev && mkdir -m 700 db.prev && { cp -p app_staging.sqlite* db.prev/ 2>/dev/null; true; }" &&
scp dist/app <server>:/srv/app/stg/app &&
scp dist/hash.txt <server>:/srv/app/stg/hash.txt &&
scp -r dist/site <server>:/srv/app/stg/ &&
ssh <server> "find /srv/app/stg/site -name '.DS_Store' -delete" &&
scp config/staging.yaml <server>:/srv/app/stg/config/ &&
scp secrets.staging.env <server>:/srv/app/stg/secrets.env &&
ssh <server> "chmod 600 /srv/app/stg/secrets.env && systemctl start app-stg" &&
ssh <server> "journalctl -u app-stg -f"
```

- A failing step stops the chain. A failed build never touches the server.
- **No `secrets.staging.env`, no deploy.** The first line stops the chain
  before anything is built; without it the upload near the end would fail
  with the unit already stopped.
- `--release`, as production: staging runs the binary production will.
  Work in progress goes to the dev server, which builds faster.
- `.2.31` is the oldest glibc the binary needs (Step 0 in
  `docs/production.md`). `target/zig` keeps this build apart from the
  Mac's own.
- `hash.txt` must travel with the binary and match `site/`, or the app
  won't start.
- The previous deploy is kept as `*.prev` for the rollback below, the
  database as `/var/lib/app-stg/db.prev/`, copied while the app is
  stopped (its `-wal` and `-shm` with it). The old `site/` moves to
  `site.prev`, so files you removed locally don't linger.
- **`db.prev/` is no backup:** one generation on the same disk (Backups,
  `docs/production.md`). The uploads' folder is neither copied nor rolled
  back.

### Rollback

Only past a deploy that ran a new migration, first the database back; it
lists the files put back and leaves the app stopped for the next line:

```bash
ssh <server> 'cd /var/lib/app-stg && if [ -s db.prev/app_staging.sqlite ]; then systemctl stop app-stg && rm -rf db.bad && mkdir -m 700 db.bad && mv app_staging.sqlite* db.bad/ && cp -p db.prev/* . && ls -l app_staging.sqlite*; else echo "database rollback: nothing changed"; fi'
```

The binary, `hash.txt` and `site/` back; it prints the unit's status:

```bash
ssh <server> 'cd /srv/app/stg && if [ -f app.prev ] && [ -f hash.txt.prev ] && [ -d site.prev ]; then systemctl stop app-stg && mv app app.bad && mv app.prev app && mv hash.txt hash.txt.bad && mv hash.txt.prev hash.txt && rm -rf site.bad && mv site site.bad && mv site.prev site && systemctl start app-stg && systemctl status app-stg --no-pager; else echo "rollback: nothing changed"; fi'
```

- The binary, `hash.txt` and `site/` always move together.
- **An older binary refuses a database with a migration it doesn't
  know,** hence the database first. Accounts made since the deploy are not
  in the old copy; `db.bad/` keeps them.
- The second line says `nothing changed` and the first ran: start the app
  again, `systemctl start app-stg`.

### Smoke test

A Cloudflare challenge blocks curl from outside, so test on the server:

```bash
ssh <server> 'cd /srv/app/stg && for p in / /robots.txt $(ls site/pkg | grep -v "\.ts$" | sed "s|^|/pkg/|"); do printf "%-40s " "$p"; curl -s -o /dev/null -w "%{http_code}\n" "http://127.0.0.1:5151$p"; done && curl -s http://127.0.0.1:5151/ | grep -o "href=\"/pkg/[^\"]*\"" && curl -s http://127.0.0.1:5151/robots.txt && curl -sI http://127.0.0.1:5151/ | grep -i x-robots-tag'
```

All 200, the linked `href` values among the listed files, `Disallow: /` and
`X-Robots-Tag: noindex, nofollow`. The app also logs in to SMTP once at
every start: `ssh <server> "journalctl -u app-stg -b | grep 'smtp login check'"`.
With `replace_me` still in its secrets that's a warning, which is
expected until staging should send real mail. Then open `https://<domain>` with the
browser console open: no errors.

### Config-only change

```bash
scp config/staging.yaml <server>:/srv/app/stg/config/ &&
ssh <server> "systemctl restart app-stg"
```

## Unit commands

Restart:

```bash
ssh <server> "systemctl restart app-stg"
```

Its state:

```bash
ssh <server> "systemctl status app-stg"
```

Follow its log:

```bash
ssh <server> "journalctl -u app-stg -f"
```

Down until the next reboot:

```bash
ssh <server> "systemctl stop app-stg"
```

Down across reboots:

```bash
ssh <server> "systemctl disable --now app-stg"
```

Back:

```bash
ssh <server> "systemctl enable --now app-stg"
```

Last night's restart: `nightly restart: stopping` at the hour, then the
unit's `Started` and the fresh boot's `nightly restart scheduled`:

```bash
ssh <server> "journalctl -u app-stg --since '-1 day' --no-pager -o short-iso | grep -E 'nightly restart|Started'"
```

The database, read as its own user, so SQLite never leaves a root-owned
`-shm` behind; it prints `ok`, then the file's size and its `-wal`'s:

```bash
ssh <server> "runuser -u app-stg -- sqlite3 /var/lib/app-stg/app_staging.sqlite 'PRAGMA integrity_check;' && du -h /var/lib/app-stg/app_staging.sqlite*"
```

- **The `-wal` stays at a few MB.** SQLite folds it back every 1000 pages;
  one that keeps growing means a reader never lets go.

## Server

Same box, Caddy and Cloudflare setup as production (`docs/production.md`),
plus:

- **A gate in front.** In the Cloudflare zone: Security rules, custom rule
  `Staging hosts: challenge`, hostname is in a list that includes
  `<domain>`, action Managed Challenge. Visitors pass a check, scanners
  don't.
- **Paths without a browser skip the gate.** What fetches them has no
  person to pass a challenge: the app's start page reads `/up` with a
  `fetch`, and a phone adding the site to its home screen fetches its icon
  (`/favicon/…`) and `/manifest.webmanifest` (an iPhone's challenged fetch
  drew a letter for the icon in an islands app on this stack). A custom
  rule placed first, `Paths without a browser: skip challenge`: hostname
  is in the same list **and** (URI Path is in a list **or** starts with
  `/favicon/`), action Skip, all remaining custom rules:

  ```
  (http.host in {"<domain>"} and (http.request.uri.path in {"/up" "/manifest.webmanifest"} or starts_with(http.request.uri.path, "/favicon/")))
  ```

  Check: `curl -s https://<domain>/up` prints `ok`. The home screen's icon
  and manifest, `200 image/png` and `200 application/manifest+json`:

  ```bash
  for p in /favicon/apple-touch-icon.png /manifest.webmanifest; do curl -s -o /dev/null -w "%{http_code} %{content_type}  $p\n" "https://<domain>$p"; done
  ```
- **A new such path goes into that list,** never a rule of its own: an
  image a mail links (a mail program's image proxy fetches it), a service
  worker's fetch (`push.md`), a `/.well-known/` file another company reads
  (Android's app links). An islands app on this stack met four, one at a
  time.
- The uptime monitor (`docs/production.md`, Server) may watch
  `https://<domain>/up` too: the skip rule lets it past the gate.
- To see what the app sends without Cloudflare's headers:
  `curl -sI http://127.0.0.1:5151/` on the server.

## Environment variables

In the unit: `LOCO_ENV`, `BINDING`, `PORT`, `LEPTOS_*`, `DATABASE_URL`. The
domain is `server.host` in `config/staging.yaml`; `HOST=` in the unit
overrides it. Change one:

```bash
ssh -t <server> "nano /etc/systemd/system/app-stg.service" &&
ssh <server> "systemctl daemon-reload && systemctl restart app-stg"
```

- Keep `BINDING=127.0.0.1`. `0.0.0.0` would bypass Caddy.
- Secrets live in `secrets.staging.env` in the repo root on your machine.
  It's git-ignored and every deploy uploads it as `secrets.env`. Never use
  production's file here.
- Nothing in it is required: without a real mail account the app boots,
  and mail fails to send. A missing file stops the unit.

Create it once from its example, then put the mail account in place of
each `replace_me` when staging should send real mail (details in
`docs/production.md`):

```bash
umask 077 && cp secrets.staging.env.example secrets.staging.env
```

- **An old `JWT_SECRET` line does nothing.** No config reads it since
  sign-in moved to cookie sessions; delete it.

## One-time setup

```text
/srv/app/stg/
├── app          Linux binary
├── hash.txt     next to the binary
├── config/      staging.yaml only
├── site/        target/site-release
└── secrets.env  root-only, loaded by the unit
```

Everything is root's and read-only for the app. The only writable place is
`/var/lib/app-stg`, where the SQLite file lives.

### Step 0: Port free, glibc new enough?

Is the port free?

```bash
ssh <server> "ss -tlnp | grep ':5151\b' || echo '5151 free'"
```

The server's glibc:

```bash
ssh <server> "ldd --version | head -1"
```

A different port goes in two places: `PORT=` in the unit and
`reverse_proxy` in Caddy. It stays inside the project's block, 5150 to
5159, which the loopback rule names ("The app's ports on loopback").
For glibc, see Step 0 in `docs/production.md`.

### Step 1: Directory, user, files

```bash
ssh <server> "mkdir -p /srv/app/stg/config && useradd --system --user-group --no-create-home --shell /usr/sbin/nologin app-stg"
```

Build `dist/` with lines 2 to 7 of the deploy chain, then:

```bash
scp dist/app <server>:/srv/app/stg/app &&
scp dist/hash.txt <server>:/srv/app/stg/hash.txt &&
scp -r dist/site <server>:/srv/app/stg/ &&
scp config/staging.yaml <server>:/srv/app/stg/config/ &&
scp secrets.staging.env <server>:/srv/app/stg/secrets.env &&
ssh <server> "chmod +x /srv/app/stg/app && chmod 600 /srv/app/stg/secrets.env"
```

### Step 2: The unit

```bash
ssh <server> -t "nano /etc/systemd/system/app-stg.service"
```

```ini
[Unit]
Description=app staging
After=network.target

[Service]
Type=simple
User=app-stg
WorkingDirectory=/srv/app/stg
ExecStart=/srv/app/stg/app start
Restart=always
RestartSec=5
TimeoutStopSec=135
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
StateDirectory=app-stg
StateDirectoryMode=0700
UMask=0077
CapabilityBoundingSet=
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6 AF_NETLINK
SystemCallFilter=@system-service
SystemCallErrorNumber=EPERM
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
LockPersonality=yes
ProtectProc=invisible
PrivateDevices=yes
ProtectClock=yes
ProtectHostname=yes
SystemCallArchitectures=native
RemoveIPC=yes
IPAddressDeny=link-local multicast
MemoryDenyWriteExecute=yes
SystemCallFilter=~@privileged @resources
Environment=DATABASE_URL=sqlite:///var/lib/app-stg/app_staging.sqlite?mode=rwc
Environment=LOCO_ENV=staging
Environment=BINDING=127.0.0.1
Environment=PORT=5151
Environment=LEPTOS_OUTPUT_NAME=app
Environment=LEPTOS_SITE_ROOT=site
Environment=LEPTOS_SITE_PKG_DIR=pkg
Environment=LEPTOS_ENV=PROD
EnvironmentFile=/srv/app/stg/secrets.env

[Install]
WantedBy=multi-user.target
```

- **Keep `start`.** Without it the binary prints its help and
  `Restart=always` loops.
- **Keep `Restart=always`.** The app stops itself every night at
  `nightly_restart.hour` (03:00 UTC as shipped) and the unit brings it
  back. The journal shows `nightly restart scheduled for 03:00 UTC` at
  boot.
- **Keep `TimeoutStopSec=135`.** A stop lets the longest upload (110 s)
  finish, then waits 15 s for the mails after it (`src/after.rs`);
  systemd's own 90 s would cut both.
- **Secrets never go in the unit.** Anyone on the box can read unit files.
- **The lines from `StateDirectoryMode` on keep the service to what it
  needs.** Its database readable by its own user alone (three units share
  the box), no capabilities, an ordinary service's system calls and
  sockets, no devices, clock or hostname to change, no 32-bit calls, no
  memory both writable and executable, and no link-local address, so not a
  cloud's metadata service at `169.254.169.254`. A call refused answers
  `Operation not permitted` (the security review of 2026-10-31).
- A server set up before them: the lines in, then the files closed once.
  It prints `active`, then 700 for the folder and 600 for the database; a
  stopped unit stays stopped:

```bash
ssh <server> "chmod 700 /var/lib/app-stg && find /var/lib/app-stg -maxdepth 1 -name 'app_staging.sqlite*' -exec chmod 600 {} + && systemctl daemon-reload && systemctl try-restart app-stg && systemctl is-active app-stg && stat -c '%a %U %n' /var/lib/app-stg /var/lib/app-stg/*"
```

### Step 3: Start

```bash
ssh <server> "systemctl daemon-reload && systemctl enable --now app-stg && systemctl status app-stg"
```

Its hardening score, `1.3 OK`; higher means a hardening line is missing
from the unit:

```bash
ssh <server> "systemd-analyze security app-stg --no-pager | tail -1"
```

| Boot error | Cause |
|---|---|
| `the site folder ... is missing` | `site/` not uploaded next to the binary |
| `two site folders` | `LEPTOS_SITE_ROOT=` in the unit and the config's `static.folder.path` name different folders |
| `a hashed build must be deployed together with its hash file` | `hash.txt` missing |
| `the hash file is stale` | `hash.txt` and `site/` from different builds |
| `settings.mail.from is not a sender` | `MAILER_FROM` must read `Name <address>` |
| `invalid settings: block: failed to parse timezone` | `nightly_restart.zone` isn't an IANA name (`UTC`, `Europe/Zagreb`) |
| `unable to open database file` | `StateDirectory=` or `DATABASE_URL=` missing |
| `the uploads' folder … can't be made` | `settings.uploads.path` outside the unit's `StateDirectory`, the one place it may write; the default is `/var/lib/app-stg/uploads` |
| `Operation not permitted` | a hardening line refuses a call, which the kernel does not log: the app's own error in `journalctl -u app-stg` says what failed, then the hardening lines out one by one, the last added first |
| `version GLIBC_2.31 not found` | server too old, see Step 0 |

### Step 4: Caddy

Cloudflare DNS: an `A` record for `<domain>` to the server, proxied. The
origin key must already be set up (`docs/production.md`).

The shared `/etc/caddy/Caddyfile` starts with this, once per server: the
global block ("Caddy's admin socket" and "Caddy's log", below), the
origin key's snippet (`docs/production.md`) and Cloudflare's addresses'
("Cloudflare's addresses", below). A site's block goes below it, never
above:

```text
{
        admin unix//run/caddy/admin.sock
        log default {
                format filter {
                        request>headers>X-Origin-Key delete
                }
        }
}

import /etc/caddy/origin-check.caddy
import /etc/caddy/cloudflare-peer.caddy
```

Add this block to `/etc/caddy/Caddyfile` (never replace the file):

```bash
ssh <server> -t "nano /etc/caddy/Caddyfile"
```

```text
<domain>:80, <domain>:443 {
        import origin_check
        import cloudflare_peer
        reverse_proxy 127.0.0.1:5151 {
                header_up -X-Origin-Key
        }
        encode gzip zstd
}
```

```bash
ssh <server> "caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy"
```

Then add `<domain>` to the Cloudflare rules `Staging hosts: challenge` and
`Paths without a browser: skip challenge`. Until then the host is open to
scanners.

### Caddy's admin socket

Once per server, for every site on it: Caddy's admin API is a unix socket
only the `caddy` user and root can reach. On its default, `127.0.0.1:2019`,
any process on the box could read the live config, the origin key with it,
and load another or stop Caddy.

Check (`0`, then the socket, `s-w------- caddy caddy`):

```bash
ssh <server> "ss -ltn | grep -c ':2019 '; ls -l /run/caddy/admin.sock"
```

On a box without it, first the global block's admin line, as in Step 4, at
the very top of the Caddyfile, above the `import`:

```bash
ssh <server> -t "nano /etc/caddy/Caddyfile"
```

Then the `caddy` user's `/run/caddy`, and one restart (a reload would still
ask 2019). The reload after it proves the socket answers:

```bash
ssh <server> "mkdir -p /etc/systemd/system/caddy.service.d && printf '[Service]\nRuntimeDirectory=caddy\n' > /etc/systemd/system/caddy.service.d/admin-socket.conf && caddy validate --config /etc/caddy/Caddyfile && systemctl daemon-reload && systemctl restart caddy && systemctl reload caddy && systemctl is-active caddy"
```

- **A `caddy` command run by hand needs `--config /etc/caddy/Caddyfile`.**
  It reads the socket from there; without it, it asks 2019 and fails.
  `systemctl reload caddy` already passes it.
- **Never `admin off`.** Reloads then stop working, and every change is a
  restart that takes every site down if the Caddyfile is wrong.
- **Never `caddy fmt --overwrite`.** It rewrites every site's block in the
  shared file.
- If the check fails: delete the global block and
  `/etc/systemd/system/caddy.service.d/admin-socket.conf`, then
  `systemctl daemon-reload && systemctl restart caddy`.

### Caddy's hardening

Once per server, for every site on it: Caddy, the one process facing the
internet, runs behind the same walls as the app's unit. Its certificates in
`/var/lib/caddy` are the only thing it may write. An override file beside
`admin-socket.conf`, so a package upgrade keeps it.

Check its score, about 2, where the package alone scores 8.8:

```bash
ssh <server> "systemd-analyze security caddy --no-pager | tail -1"
```

Then each site's code through Caddy, the key never printed:

```bash
ssh <server> 'K=$(grep -o "[0-9a-f]\{64\}" /etc/caddy/origin-check.caddy); for h in $(grep -E "^[a-z].*\{$" /etc/caddy/Caddyfile | cut -d: -f1); do printf "X-Origin-Key: %s\n" "$K" | curl -sk -m 5 --resolve $h:443:127.0.0.1 -H @- -o /dev/null -w "%{http_code} $h\n" https://$h/; done'
```

**The key never goes on a command line.** A command's arguments are visible to every process on the box, so the checks hand it to curl on its standard input (`-H @-`).

Each host's certificate end date, read on the box; it prints the host and
`notAfter=`:

```bash
ssh <server> 'for h in $(grep -E "^[a-z].*\{$" /etc/caddy/Caddyfile | grep -oE "[a-z0-9.-]+:443" | cut -d: -f1); do printf "%s " $h; echo | openssl s_client -connect 127.0.0.1:443 -servername $h 2>/dev/null | openssl x509 -noout -enddate; done'
```

On a box without it, the file and one restart, every site cut for a second
or two:

```bash
ssh <server> "printf '%s\n' '[Service]' 'NoNewPrivileges=yes' 'ProtectSystem=strict' 'ReadWritePaths=/var/lib/caddy' 'ProtectHome=yes' 'PrivateDevices=yes' 'UMask=0077' 'CapabilityBoundingSet=CAP_NET_BIND_SERVICE CAP_NET_ADMIN' 'RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6 AF_NETLINK' 'SystemCallArchitectures=native' 'SystemCallFilter=@system-service' 'SystemCallErrorNumber=EPERM' 'MemoryDenyWriteExecute=yes' 'ProtectKernelTunables=yes' 'ProtectKernelModules=yes' 'ProtectKernelLogs=yes' 'ProtectControlGroups=yes' 'ProtectClock=yes' 'ProtectHostname=yes' 'ProtectProc=invisible' 'RestrictNamespaces=yes' 'RestrictRealtime=yes' 'RestrictSUIDSGID=yes' 'LockPersonality=yes' 'RemoveIPC=yes' 'IPAddressDeny=link-local multicast' > /etc/systemd/system/caddy.service.d/hardening.conf && systemctl daemon-reload && systemctl restart caddy && sleep 2 && systemctl is-active caddy && systemctl reload caddy && systemd-analyze security caddy --no-pager | tail -1"
```

- **A new site that serves files from disk or logs to a file needs its
  path.** Files outside `/home` and `/root`, a log file's folder added to
  `ReadWritePaths`: everything else is read-only to Caddy.
- Caddy keeps two capabilities: ports 80 and 443, and HTTP/3's buffers
  (`CAP_NET_ADMIN`).
- **Certificates renew in the background,** weeks before they expire. A day
  after the change, and after the next renewal,
  `journalctl -u caddy --since yesterday | grep -iE 'renew|obtain' | grep -i error`
  prints nothing.
- **Each end date more than 10 days away.** Caddy renews with a third of a
  certificate's life left, so a closer date means the renewals fail.
- If the check fails: delete
  `/etc/systemd/system/caddy.service.d/hardening.conf`, then
  `systemctl daemon-reload && systemctl restart caddy`.

### Caddy's log

Once per server, for every site on it: Caddy writes a request's headers
into the journal with every error, `X-Origin-Key` and its value among them.
The global block's `log default` drops that header from every line.

Check (`0`, a day after the change; never print these lines):

```bash
ssh <server> "journalctl -u caddy --since '-1 day' --no-pager | grep -c 'X-Origin-Key'"
```

On a box without it, the global block's `log default`, as in Step 4, at the
top of the Caddyfile under the `admin` line:

```bash
ssh <server> -t "nano /etc/caddy/Caddyfile"
```

Then the reload; a config Caddy refuses leaves the old one serving:

```bash
ssh <server> "caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy && systemctl is-active caddy"
```

- **Never grep Caddy's journal for a header and print the lines.** Before
  this change they hold the key. Count them (`grep -c`).

### Cloudflare's addresses

Once per server, for every site on it: the app keys each visitor on the
`CF-Connecting-IP` Caddy hands it, and Caddy passes that header on from
any sender, so a process on the box holding the origin key can send each
request with a made-up address and a fresh bucket (an islands app on this
stack's security audit, 2026-12-07: 200 of 200 let through). The snippet
`cloudflare_peer`, which every site's block imports under `origin_check`
(Step 4), takes the header off any request not from Cloudflare's
addresses: the app then keys it on Caddy's own address, one bucket for
all, and real visitors are untouched.

Check its mode, `644 root:root`:

```bash
ssh <server> "stat -c '%a %U:%G' /etc/caddy/cloudflare-peer.caddy"
```

Its list against Cloudflare's, from the Mac; it prints
`cloudflare-peer.caddy: in step`, otherwise the ranges that differ:

```bash
diff <(ssh <server> "grep -Eo '[0-9a-f:.]+/[0-9]+' /etc/caddy/cloudflare-peer.caddy" | sort) <({ curl -sf https://www.cloudflare.com/ips-v4/; echo; curl -sf https://www.cloudflare.com/ips-v6/; echo; } | grep . | sort) && echo "cloudflare-peer.caddy: in step"
```

The hosts whose block imports it:

```bash
ssh <server> "grep -E '^[a-z]|import cloudflare_peer' /etc/caddy/Caddyfile | grep -B1 'import cloudflare_peer' | grep '^[a-z]' | cut -d: -f1"
```

On a box without it, the file:

```bash
ssh <server> -t "nano /etc/caddy/cloudflare-peer.caddy"
```

Its text, Cloudflare's lists as cloudflare.com/ips gives them (read
2026-12-07):

```text
# Cloudflare's addresses, the same list as the firewall's
# Any other peer loses CF-Connecting-IP: the app keys it on Caddy's own address, one bucket for all
(cloudflare_peer) {
	@not_cloudflare not remote_ip 173.245.48.0/20 103.21.244.0/22 103.22.200.0/22 103.31.4.0/22 141.101.64.0/18 108.162.192.0/18 190.93.240.0/20 188.114.96.0/20 197.234.240.0/22 198.41.128.0/17 162.158.0.0/15 104.16.0.0/13 104.24.0.0/14 172.64.0.0/13 131.0.72.0/22 2400:cb00::/32 2606:4700::/32 2803:f800::/32 2405:b500::/32 2405:8100::/32 2a06:98c0::/29 2c0f:f248::/32
	request_header @not_cloudflare -CF-Connecting-IP
}
```

Then its import under the origin key's at the top of the Caddyfile, and
`import cloudflare_peer` in each of the app's blocks (Step 4):

```bash
ssh <server> -t "nano /etc/caddy/Caddyfile"
```

Check and reload, only while Caddy can read the file:

```bash
ssh <server> "runuser -u caddy -- test -r /etc/caddy/cloudflare-peer.caddy && caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy"
```

The proof: 200 requests through Caddy from the box, the key on stdin,
each with a different made-up `CF-Connecting-IP`, all in Caddy's one
bucket of 120, so `429`s among the answers (before the change, every one
`200`). The box's own checks wait two minutes after it, the bucket
refilling:

```bash
ssh <server> 'K=$(grep -o "[0-9a-f]\{64\}" /etc/caddy/origin-check.caddy); for i in $(seq 1 200); do printf "X-Origin-Key: %s\nCF-Connecting-IP: 203.0.113.%s\n" "$K" "$i" | curl -sk -m 5 --resolve <domain>:443:127.0.0.1 -H @- -o /dev/null -w "%{http_code}\n" https://<domain>/robots.txt; done | sort | uniq -c'
```

- **Never delete or rename `/etc/caddy/cloudflare-peer.caddy` while the
  Caddyfile imports it.** Caddy then refuses to start, and every site on
  the box with it.
- **The file and the firewall hold the same list.** A change to
  Cloudflare's goes into the file first, then the firewall
  (`docs/production.md`, "Firewall"), then the list's check above; a
  range the firewall lets in and the file lacks puts all its visitors in
  one bucket.
- A request without the header never fails: the app puts it in the one
  shared bucket (`src/middleware/rate_limit.rs`).
- **Only if something breaks, never after a good check:** take
  `import cloudflare_peer` out of the app's blocks, then the check and
  reload line above.

### The app's ports on loopback

Once per server, for every site on it: the app keys each visitor on the
`CF-Connecting-IP` Caddy hands it, so any process on the box that opens
`127.0.0.1:5150` itself names whatever address it likes to the rate
limiter. A table of nftables' own lets only root and Caddy open the
project's ports, 5150 to 5159 (its block, `docs/decisions.md`).

Check, a running site `root 200, nobody 000` once it is on, `nobody 200`
before:

```bash
ssh <server> 'for p in 5150 5151 5152; do printf "%s root %s, nobody %s\n" $p "$(curl -s -o /dev/null -m 3 -w "%{http_code}" http://127.0.0.1:$p/)" "$(runuser -u nobody -- curl -s -o /dev/null -m 3 -w "%{http_code}" http://127.0.0.1:$p/)"; done'
```

On a box without it, first a table that only counts, refusing nothing,
gone at the next reboot; it prints the table, `packets 0`:

```bash
ssh <server> 'nft add table inet app_count && nft add chain inet app_count output "{ type filter hook output priority 0; policy accept; }" && nft add rule inet app_count output oif lo tcp dport 5150-5159 meta skuid != "{ root, caddy }" counter && nft list table inet app_count'
```

A day later, what it counted (`packets 0`: only root and Caddy opened the
ports):

```bash
ssh <server> "nft list table inet app_count | grep -o 'packets [0-9]*'"
```

Then the rule's file:

```bash
ssh <server> -t "nano /etc/nftables-app.nft"
```

```
table inet app_loopback
delete table inet app_loopback

table inet app_loopback {
	chain output {
		type filter hook output priority 0; policy accept;
		oif "lo" tcp dport 5150-5159 meta skuid != { root, caddy } counter reject with tcp reset
	}
}
```

And its unit, which loads it at every boot:

```bash
ssh <server> -t "nano /etc/systemd/system/app-loopback.service"
```

```ini
[Unit]
Description=app: only root and Caddy open the app's ports
After=nftables.service

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/sbin/nft -f /etc/nftables-app.nft

[Install]
WantedBy=multi-user.target
```

And a drop-in for `nftables.service`, which loads the file again after
the service's own start, reload and stop, each of which flushes every
table:

```bash
ssh <server> "mkdir -p /etc/systemd/system/nftables.service.d" && ssh <server> -t "nano /etc/systemd/system/nftables.service.d/app-loopback.conf"
```

```ini
[Service]
ExecStartPost=-/usr/sbin/nft -f /etc/nftables-app.nft
ExecReload=-/usr/sbin/nft -f /etc/nftables-app.nft
ExecStopPost=-/usr/sbin/nft -f /etc/nftables-app.nft
```

Load it only while the count is 0, Caddy runs as `caddy` and the file
reads right; it prints the table:

```bash
ssh <server> 'if nft list table inet app_count | grep -q "packets 0 " && [ "$(ps -o user= -C caddy | sort -u)" = caddy ] && nft -c -f /etc/nftables-app.nft; then nft delete table inet app_count && systemctl daemon-reload && systemctl enable --now app-loopback && nft list table inet app_loopback; else echo "app-loopback: nothing changed"; fi'
```

On a box where the table is already loaded, only the drop-in and the
unit running, while the file reads right; it prints the drop-in's path
and `active`:

```bash
ssh <server> 'if nft list table inet app_loopback >/dev/null && nft -c -f /etc/nftables-app.nft; then systemctl daemon-reload && systemctl enable --now app-loopback && systemctl show -p DropInPaths nftables && systemctl is-active app-loopback; else echo "app-loopback: nothing changed"; fi'
```

Then the check above, and each site through Caddy ("Caddy's hardening").

- **A new service that must reach the app** (a monitor, a backup's check)
  runs as root, or its user goes into the rule's set.
- **A second app on the box** takes a block of its own, and a table, unit
  and drop-in named after it.
- **`nftables.service` flushes every table** at its start, reload and stop
  (Debian's unit since Debian 11, its `/etc/nftables.conf` opening with
  `flush ruleset`): the drop-in loads this one again after each, the unit
  at boot. `PartOf=` would not: it passes on only a stop and a restart. A
  flush by hand: `systemctl restart app-loopback`.
- **Never stop `nftables.service` once it runs:** its stop flushes every
  project's table on the box, and only those with a drop-in come back.
- **Each drop-in line starts with `-`:** a failing file then fails neither
  `nftables.service` nor the other projects' lines after it.
- The app's answers leave from its ports, not to them, so the rule never
  meets them.
- **Only if something breaks, never after a good check:** `nft delete table inet app_loopback && systemctl disable --now app-loopback && rm -f /etc/systemd/system/nftables.service.d/app-loopback.conf && systemctl daemon-reload`.

## Manual run (without systemd)

```bash
ssh <server> -t "systemctl stop app-stg && cd /srv/app/stg && { pkill -f '^/srv/app/stg/app ' || true; } && set -a && . ./secrets.env && set +a && LOCO_ENV=staging BINDING=127.0.0.1 PORT=5151 LEPTOS_OUTPUT_NAME=app LEPTOS_SITE_ROOT=site LEPTOS_SITE_PKG_DIR=pkg LEPTOS_ENV=PROD DATABASE_URL=sqlite:///var/lib/app-stg/app_staging.sqlite?mode=rwc nohup runuser -u app-stg -- /srv/app/stg/app start > /srv/app/stg/app.log 2>&1 & sleep 1; tail -f /srv/app/stg/app.log"
```

- **Always `pkill -f '^/full/path '`.** A bare `pkill app` also kills
  production and the dev server.
- At the nightly restart hour the app exits and stays down. Fine for a
  short session; `systemctl start app-stg` when done.
