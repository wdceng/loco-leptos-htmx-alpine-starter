# Production

|            |                                          |
| ---------- | ---------------------------------------- |
| Server     | `<server>`, the SSH login, e.g. `root@203.0.113.10` |
| Directory  | `/srv/app/prod`                          |
| Unit, user | `app-prod.service`, `app-prod`           |
| Port       | 5150                                     |
| URL        | `https://<domain>`, e.g. `https://example.com` |

Replace `<server>` and `<domain>` in the commands below. The directory, unit,
user and port are suggestions; if you change one, change it everywhere in
this file.

The port is the project's block of ten, its last digit the environment:
production 5150, staging 5151, the dev-server 5152, a release build tried
locally 5153 (`docs/decisions.md`). A second app on the box takes a block
of its own.

Deployed: the `app` binary, `hash.txt` next to it, `config/production.yaml`,
`site/`, `secrets.env`.

The reference setup is Cloudflare in front of Caddy in front of Loco. Caddy
alone works too, see "Without Cloudflare" at the end.

## Deploy

### Checks

The deployed commit's run, read from the run checkout (`testing.md`, The
runs at a hash); a merge's own commit reads the branch tip it merged,
where their trees are the same. Prints the green line, or the red one and
fails; where there is no run, runs `ci/check.sh`:

```bash
tip=$(git rev-parse -q --verify HEAD^2 || git rev-parse HEAD); verdict=''; if [ "$(git rev-parse 'HEAD^{tree}')" = "$(git rev-parse "$tip^{tree}")" ]; then verdict=$(git -C ~/Developer/oxisle-ci notes --ref=ci show "$tip" 2>/dev/null | head -1); fi; if [ -z "$verdict" ]; then ci/check.sh; else echo "$verdict" && test "${verdict#green: }" != "$verdict"; fi
```

The template's placeholders must be gone ("Start a new project" in `development.md`),
and `secrets.production.env` must exist and hold real values. Both checks
must print nothing.

The template's placeholders:

```bash
grep -Hn 'example\.com\|TODO App\|"TODO:' config/production.yaml src/views/layout.rs src/controllers/home.rs src/views/home.rs | grep -vE '^[^:]+:[0-9]+:[[:space:]]*(#|//)'
```

- **Comments don't count:** the config's own comments name `example.com`
  as the template's placeholder, and stay.
- **The chain counts the lines left with `grep -q .`:** macOS's grep
  answers `-v` with `-q` with the wrong status.

The secrets file's placeholders:

```bash
test -s secrets.production.env && grep -n "replace_me" secrets.production.env
```

The second prints nothing when the file is ready. If the file is missing it
says nothing either, so check that `ls secrets.production.env` finds it.
The deploy chain below checks both.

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
cargo audit && ! grep -Hn 'example\.com\|TODO App\|"TODO:' config/production.yaml src/views/layout.rs src/controllers/home.rs src/views/home.rs | grep -vE '^[^:]+:[0-9]+:[[:space:]]*(#|//)' | grep -q . &&
test -s secrets.production.env && ! grep -q "replace_me" secrets.production.env &&
cargo clippy --all-targets && cargo test &&
LEPTOS_HASH_FILES=true LEPTOS_SITE_ROOT=target/site-release cargo leptos build --release --split --frontend-only &&
CARGO_TARGET_DIR=target/zig cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31 &&
rm -rf dist && mkdir dist &&
cp target/zig/x86_64-unknown-linux-gnu/release/app dist/app &&
cp target/release/hash.txt dist/hash.txt &&
cp -r target/site-release dist/site &&
ssh <server> "mkdir -p /srv/app/prod/config" &&
ssh <server> "systemctl stop app-prod" &&
ssh <server> "cd /srv/app/prod && { [ -f app ] && cp app app.prev; [ -f hash.txt ] && cp hash.txt hash.txt.prev; [ -d site ] && rm -rf site.prev && mv site site.prev; true; }" &&
ssh <server> "[ -d /var/lib/app-prod ] || exit 0; cd /var/lib/app-prod && rm -rf db.prev && mkdir -m 700 db.prev && { cp -p app_production.sqlite* db.prev/ 2>/dev/null; true; }" &&
scp dist/app <server>:/srv/app/prod/app &&
scp dist/hash.txt <server>:/srv/app/prod/hash.txt &&
scp -r dist/site <server>:/srv/app/prod/ &&
ssh <server> "find /srv/app/prod/site -name '.DS_Store' -delete" &&
scp config/production.yaml <server>:/srv/app/prod/config/ &&
scp secrets.production.env <server>:/srv/app/prod/secrets.env &&
ssh <server> "chmod 600 /srv/app/prod/secrets.env && systemctl start app-prod" &&
ssh <server> "journalctl -u app-prod -f"
```

- The first two lines are the production gates: `cargo audit`, no
  template placeholders, and a `secrets.production.env` that exists and
  has no `replace_me` left. A placeholder mail account would boot fine and
  only fail when the first mail is sent. A missing file would fail at the
  upload, after the service was already stopped.
- A failing step stops the chain. A failed build never touches the server.
- `--release` is a full, slow build every time. `.2.31` is the oldest glibc
  the binary needs (Step 0); `target/zig` keeps this build apart from the
  Mac's own.
- The previous deploy is kept as `*.prev` for the rollback below, the
  database as `/var/lib/app-prod/db.prev/`, copied while the app is
  stopped (its `-wal` and `-shm` with it).
- **`db.prev/` is no backup:** one generation on the same disk (Backups,
  below). The uploads' folder is neither copied nor rolled back.
- `hash.txt` must travel with the binary and match `site/`, or the app
  won't start.

### Rollback

Only past a deploy that ran a new migration, first the database back; it
lists the files put back and leaves the app stopped for the next line:

```bash
ssh <server> 'cd /var/lib/app-prod && if [ -s db.prev/app_production.sqlite ]; then systemctl stop app-prod && rm -rf db.bad && mkdir -m 700 db.bad && mv app_production.sqlite* db.bad/ && cp -p db.prev/* . && ls -l app_production.sqlite*; else echo "database rollback: nothing changed"; fi'
```

The binary, `hash.txt` and `site/` back; it prints the unit's status:

```bash
ssh <server> 'cd /srv/app/prod && if [ -f app.prev ] && [ -f hash.txt.prev ] && [ -d site.prev ]; then systemctl stop app-prod && mv app app.bad && mv app.prev app && mv hash.txt hash.txt.bad && mv hash.txt.prev hash.txt && rm -rf site.bad && mv site site.bad && mv site.prev site && systemctl start app-prod && systemctl status app-prod --no-pager; else echo "rollback: nothing changed"; fi'
```

- The binary, `hash.txt` and `site/` always move together.
- **An older binary refuses a database with a migration it doesn't
  know,** hence the database first. Accounts made since the deploy are not
  in the old copy; `db.bad/` keeps them.
- The second line says `nothing changed` and the first ran: start the app
  again, `systemctl start app-prod`.

### Smoke test

On the server, straight at the app, so a Cloudflare challenge can't get in
the way:

```bash
ssh <server> 'cd /srv/app/prod && for p in / /robots.txt $(ls site/pkg | grep -v "\.ts$" | sed "s|^|/pkg/|"); do printf "%-40s " "$p"; curl -s -o /dev/null -w "%{http_code}\n" "http://127.0.0.1:5150$p"; done && curl -s http://127.0.0.1:5150/ | grep -o "href=\"/pkg/[^\"]*\"" && curl -s http://127.0.0.1:5150/robots.txt && echo "X-Robots-Tag (must be empty):" && curl -sI http://127.0.0.1:5150/ | grep -i x-robots-tag; true'
```

- All 200, the linked `href` values among the listed files, `robots.txt`
  says `Allow: /`, no `X-Robots-Tag`.
- `https://<domain>` in the browser with the console open: no errors.
  `https://www.<domain>` lands on `https://<domain>`.
- The mail account logs in: right after every start the app logs in to
  SMTP once, sending nothing, and the journal says how it went.
  `ssh <server> "journalctl -u app-prod -b | grep 'smtp login check'"`
  should show `the mail server accepted the login`. A failure is a warning
  with the reason (wrong host, port or password) and the site keeps
  running, so look for it.
- Register a test account: the welcome mail arrives. If not,
  `journalctl -u app-prod` says why.

### Config-only change

```bash
scp config/production.yaml <server>:/srv/app/prod/config/ &&
ssh <server> "systemctl restart app-prod"
```

## Unit commands

Restart:

```bash
ssh <server> "systemctl restart app-prod"
```

Its state:

```bash
ssh <server> "systemctl status app-prod"
```

Follow its log:

```bash
ssh <server> "journalctl -u app-prod -f"
```

Down until the next reboot:

```bash
ssh <server> "systemctl stop app-prod"
```

Down across reboots:

```bash
ssh <server> "systemctl disable --now app-prod"
```

Back:

```bash
ssh <server> "systemctl enable --now app-prod"
```

Last night's restart: `nightly restart: stopping` at the hour, then the
unit's `Started` and the fresh boot's `nightly restart scheduled`:

```bash
ssh <server> "journalctl -u app-prod --since '-1 day' --no-pager -o short-iso | grep -E 'nightly restart|Started'"
```

The database, read as its own user, so SQLite never leaves a root-owned
`-shm` behind; it prints `ok`, then the file's size and its `-wal`'s:

```bash
ssh <server> "runuser -u app-prod -- sqlite3 /var/lib/app-prod/app_production.sqlite 'PRAGMA integrity_check;' && du -h /var/lib/app-prod/app_production.sqlite*"
```

- **The `-wal` stays at a few MB.** SQLite folds it back every 1000 pages;
  one that keeps growing means a reader never lets go.

## Server

- Debian 11 or Ubuntu 20.04 or newer (see the glibc check in Step 0).
- Caddy installed on the box, shared by every site on it.
- Cloudflare in front, proxied, SSL/TLS mode Full (strict).
- The firewall lets in only Cloudflare's addresses, and the origin key
  blocks other Cloudflare accounts. Both are below.
- The app keys each visitor on `CF-Connecting-IP`
  (`remote_ip.source: CfConnectingIp` in the config).
- **`/up` answers the app's start page.** Production has no gate,
  so nothing to let past. Check: `curl -s https://<domain>/up` prints `ok`.
- **An uptime monitor watches `https://<domain>/up`** every few minutes
  and alerts `<alert address>` when it isn't `ok`: `<monitor>`, a service
  the maintainer picks. A Cloudflare or Caddy error page in front of a
  stopped app is not `ok`, so it catches the app down, not only the box.
- Cloudflare adds HSTS and `X-Content-Type-Options` itself. To see what the
  app sends: `curl -sI http://127.0.0.1:5150/` on the server.
- Shared with other projects? Touch only this app's directory, unit, port
  and Caddy block.

| `LOCO_ENV` | Where           | Bind             | URL                        |
| ---------- | --------------- | ---------------- | -------------------------- |
| dev-server | `/srv/app/dev`  | `127.0.0.1:5152` | `https://dev.<domain>`     |
| staging    | `/srv/app/stg`  | `127.0.0.1:5151` | `https://stg.<domain>`     |
| production | `/srv/app/prod` | `127.0.0.1:5150` | `https://<domain>`         |

## Environment variables

In the unit: `LOCO_ENV`, `BINDING`, `PORT`, `LEPTOS_*`, `DATABASE_URL`. The
domain is `server.host` in `config/production.yaml`; `HOST=` in the unit
overrides it. Change one:

```bash
ssh -t <server> "nano /etc/systemd/system/app-prod.service" &&
ssh <server> "systemctl daemon-reload && systemctl restart app-prod"
```

- Keep `BINDING=127.0.0.1`. `0.0.0.0` would bypass Caddy.
- Secrets live in `secrets.production.env` in the repo root on your
  machine. It's git-ignored and every deploy uploads it as `secrets.env`.
  Staging has its own, `secrets.staging.env`. Never share one between the
  two.
- Production has no defaults for `MAILER_HOST`, `MAILER_USER`,
  `MAILER_PASSWORD` and `MAILER_FROM`. A missing one stops the boot.

Create the file once from its example, then put your real mail account in
place of each `replace_me`:

```bash
umask 077 && cp secrets.production.env.example secrets.production.env
```

- **An old `JWT_SECRET` line does nothing.** No config reads it since
  sign-in moved to cookie sessions; delete it.

- `MAILER_FROM` is the sender, `Name <address>`, in double quotes: the
  manual run reads the file with the shell. A sender the mailer would
  reject, such as a name with a bare comma, stops the boot.
- **Gmail:** `MAILER_USER` is the address, `MAILER_PASSWORD` an app
  password (Google account, Security, 2-Step Verification, App passwords),
  never the account password. `MAILER_FROM` must use the same address, or
  Gmail rewrites it.
- **Postmark, SES, Mailgun** and the like want a sender they've verified.
- **Port:** 587 with STARTTLS. For implicit TLS on 465, add
  `MAILER_PORT=465` to the file and set `tls: implicit` under
  `mailer.smtp` in the config.
- A changed secret goes up with the next deploy, or right away:
  `scp secrets.production.env <server>:/srv/app/prod/secrets.env && ssh <server> "chmod 600 /srv/app/prod/secrets.env && systemctl restart app-prod"`.

## One-time setup

```text
/srv/app/prod/
├── app          Linux binary
├── hash.txt     next to the binary
├── config/      production.yaml only
├── site/        target/site-release
└── secrets.env  root-only, loaded by the unit
```

Everything is root's and read-only for the app. The only writable place is
`/var/lib/app-prod`, where the SQLite file lives. Back it up as its own
user with
`runuser -u app-prod -- sqlite3 /var/lib/app-prod/app_production.sqlite ".backup <copy>"`,
never by copying the file; the nightly one is in Backups, below.

### Step 0: Port free, glibc new enough?

Is the port free?

```bash
ssh <server> "ss -tlnp | grep ':5150\b' || echo '5150 free'"
```

The server's glibc:

```bash
ssh <server> "ldd --version | head -1"
```

A different port goes in two places: `PORT=` in the unit and
`reverse_proxy` in Caddy. It stays inside the project's block, 5150 to
5159, which the loopback rule names ("The app's ports on loopback").

The server's glibc must be at least the one the binary needs. The build
names it: `.2.31` on the target in every deploy chain, so Debian 11 and
Ubuntu 20.04 or newer work. An older server needs a lower number there.
Once `dist/` is built, this prints what the binary needs:

```bash
strings dist/app | grep -oE 'GLIBC_[0-9.]+' | sort -Vu | tail -1
```

### Step 1: Directory, user, files

```bash
ssh <server> "mkdir -p /srv/app/prod/config && useradd --system --user-group --no-create-home --shell /usr/sbin/nologin app-prod"
```

Build `dist/` with lines 4 to 9 of the deploy chain, then:

```bash
scp dist/app <server>:/srv/app/prod/app &&
scp dist/hash.txt <server>:/srv/app/prod/hash.txt &&
scp -r dist/site <server>:/srv/app/prod/ &&
scp config/production.yaml <server>:/srv/app/prod/config/ &&
scp secrets.production.env <server>:/srv/app/prod/secrets.env &&
ssh <server> "chmod +x /srv/app/prod/app && chmod 600 /srv/app/prod/secrets.env"
```

### Step 2: The unit

```bash
ssh <server> -t "nano /etc/systemd/system/app-prod.service"
```

```ini
[Unit]
Description=app production
After=network.target

[Service]
Type=simple
User=app-prod
WorkingDirectory=/srv/app/prod
ExecStart=/srv/app/prod/app start
Restart=always
RestartSec=5
TimeoutStopSec=135
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
StateDirectory=app-prod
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
Environment=DATABASE_URL=sqlite:///var/lib/app-prod/app_production.sqlite?mode=rwc
Environment=LOCO_ENV=production
Environment=BINDING=127.0.0.1
Environment=PORT=5150
Environment=LEPTOS_OUTPUT_NAME=app
Environment=LEPTOS_SITE_ROOT=site
Environment=LEPTOS_SITE_PKG_DIR=pkg
Environment=LEPTOS_ENV=PROD
EnvironmentFile=/srv/app/prod/secrets.env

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
ssh <server> "chmod 700 /var/lib/app-prod && find /var/lib/app-prod -maxdepth 1 -name 'app_production.sqlite*' -exec chmod 600 {} + && systemctl daemon-reload && systemctl try-restart app-prod && systemctl is-active app-prod && stat -c '%a %U %n' /var/lib/app-prod /var/lib/app-prod/*"
```

### Step 3: Start

```bash
ssh <server> "systemctl daemon-reload && systemctl enable --now app-prod && systemctl status app-prod"
```

Its hardening score, `1.3 OK`; higher means a hardening line is missing
from the unit:

```bash
ssh <server> "systemd-analyze security app-prod --no-pager | tail -1"
```

| Boot error | Cause |
|---|---|
| `the site folder ... is missing` | `site/` not uploaded next to the binary |
| `two site folders` | `LEPTOS_SITE_ROOT=` in the unit and the config's `static.folder.path` name different folders |
| `a hashed build must be deployed together with its hash file` | `hash.txt` missing |
| `the hash file is stale` | `hash.txt` and `site/` from different builds |
| a `get_env` error naming `MAILER_*` | `secrets.env` missing or incomplete |
| `settings.mail.from is not a sender` | `MAILER_FROM` must read `Name <address>` |
| `production won't start: MAILER_HOST, … empty or still replace_me` | a secret is set but not filled in (`src/deploy_checks.rs`) |
| `production won't start: server.host is still …example.com` | the default in `config/production.yaml` never changed |
| `production won't start: server.host … is not an https:// address` | `host:` in `config/production.yaml` without `https://` |
| `invalid settings: block: failed to parse timezone` | `nightly_restart.zone` isn't an IANA name (`UTC`, `Europe/Zagreb`) |
| `settings.nightly_restart.hour must be 0 to 23` | restart hour out of range |
| `unable to open database file` | `StateDirectory=` or `DATABASE_URL=` missing |
| `the uploads' folder … can't be made` | `settings.uploads.path` outside the unit's `StateDirectory`, the one place it may write; the default is `/var/lib/app-prod/uploads` |
| `Operation not permitted` | a hardening line refuses a call, which the kernel does not log: the app's own error in `journalctl -u app-prod` says what failed, then the hardening lines out one by one, the last added first |
| `version GLIBC_2.31 not found` | server too old, see Step 0 |

### Step 4: Caddy

The origin key (below) must exist on the box and in the domain's Cloudflare
zone first, or Caddy drops every request.

The shared `/etc/caddy/Caddyfile` starts with this, once per server: the
global block ("Caddy's admin socket" and "Caddy's log", below), the
origin key's snippet ("The origin key", below) and Cloudflare's
addresses' ("Cloudflare's addresses", below). A site's block goes below
it, never above:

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

Add this block to `/etc/caddy/Caddyfile`. Never replace the file, other
sites may share it. Without `www`, leave out the two `www.` addresses and
the redirect:

```bash
ssh <server> -t "nano /etc/caddy/Caddyfile"
```

```text
<domain>:80, <domain>:443, www.<domain>:80, www.<domain>:443 {
        import origin_check
        import cloudflare_peer
        @www host www.<domain>
        redir @www https://<domain>{uri} permanent
        reverse_proxy 127.0.0.1:5150 {
                header_up -X-Origin-Key
        }
        encode gzip zstd
}
```

```bash
ssh <server> "caddy validate --config /etc/caddy/Caddyfile && systemctl reload caddy"
```

If validation fails, Caddy keeps running on the old config.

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
  Cloudflare's goes into the file first, then the firewall ("Firewall",
  below), then the list's check above; a range the firewall lets in and
  the file lacks puts all its visitors in one bucket.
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

## Firewall (once per server)

Only Cloudflare may reach ports 80 and 443, and only your own address port
22. Otherwise a request straight to the server's IP can fake
`CF-Connecting-IP` and dodge the rate limiter, and anyone may try SSH.

```bash
ssh <server> 'apt install -y ufw && ufw allow from <your-address> to any port 22 proto tcp && for ip in $(curl -s https://www.cloudflare.com/ips-v4) $(curl -s https://www.cloudflare.com/ips-v6); do ufw allow proto tcp from $ip to any port 80,443; done && ufw --force enable && ufw status'
```

Strangers' SSH tries in the last day, 0 once the rule is in:

```bash
ssh <server> 'journalctl -u ssh --since -1day --no-pager | grep -ciE "invalid user|preauth"'
```

- **The SSH rule comes first.** Without it, enabling the firewall locks you
  out.
- **A new address at home locks SSH out.** Change the rule from your
  provider's web console, which works from anywhere.
- Shared box? Every site on it now needs Cloudflare in front.
- Cloudflare's list rarely changes. If it does, change
  `/etc/caddy/cloudflare-peer.caddy` first ("Cloudflare's addresses"),
  then run the loop again.

## Log retention (once per server)

The app's logs go to the journal. They name accounts by `pid`, never by
email, but a request log still holds IP addresses: keep 30 days and at
most 1 GB, then let them go.

```bash
ssh <server> 'mkdir -p /etc/systemd/journald.conf.d && printf "[Journal]\nMaxRetentionSec=30day\nMaxFileSec=1week\n" > /etc/systemd/journald.conf.d/retention.conf && printf "[Journal]\nSystemMaxUse=1G\n" > /etc/systemd/journald.conf.d/size.conf && systemctl restart systemd-journald && journalctl --disk-usage'
```

Check the oldest line, under 37 days old, and the size, under 1 GB:

```bash
ssh <server> "journalctl -u app-prod -o short-iso | head -1 && journalctl --disk-usage"
```

- It covers every unit on the box, the app's three included.
- **Whole files go, a week at a time,** so the oldest line can be up to a
  week past 30 days.
- A different period? Change `30day` and run it again. Privacy law usually
  asks for "no longer than needed": write down why yours is the length it
  is.

## Backups (once per server)

Every night at 02:30 UTC, before the restart, a timer backs up every app
database on the box, each environment's, with its uploads' folder:
`.backup` as the database's own user, then `age`-encrypted to a public key
whose private half never touches the box, seven nights kept. Then a
machine off the box pulls them.

The key pair, made once on your own machine, never on the box; it prints
the public key, `age1…`:

```bash
umask 077 && age-keygen -o <backup-key-file>
```

The tools on the box:

```bash
ssh <server> "apt install -y sqlite3 age"
```

The public key on the box, one `age1…` line:

```bash
ssh <server> -t "nano /etc/app-backup.pub"
```

The script:

```bash
ssh <server> -t "nano /usr/local/sbin/app-backup"
```

```bash
#!/bin/bash
set -euo pipefail
out=/var/backups/app
day=$(date -u +%F)
mkdir -p -m 700 "$out"
for db in /var/lib/app-*/app_*.sqlite; do
  dir=$(dirname "$db")
  env=$(basename "$dir")
  rm -f "$dir/backup.sqlite"
  runuser -u "$(stat -c %U "$db")" -- sqlite3 "$db" ".backup $dir/backup.sqlite"
  extra=
  [ -d "$dir/uploads" ] && extra=uploads
  tar -C "$dir" -cf - backup.sqlite $extra | age -R /etc/app-backup.pub > "$out/$env-$day.tar.age.part"
  mv "$out/$env-$day.tar.age.part" "$out/$env-$day.tar.age"
  rm -f "$dir/backup.sqlite"
done
find "$out" -name '*.tar.age' -mtime +6 -delete
```

Its unit:

```bash
ssh <server> -t "nano /etc/systemd/system/app-backup.service"
```

```ini
[Unit]
Description=app: every database on the box backed up, encrypted

[Service]
Type=oneshot
ExecStart=/usr/local/sbin/app-backup
```

Its timer:

```bash
ssh <server> -t "nano /etc/systemd/system/app-backup.timer"
```

```ini
[Unit]
Description=app: the nightly backup

[Timer]
OnCalendar=*-*-* 02:30:00 UTC
Persistent=true

[Install]
WantedBy=timers.target
```

Turn it on and run it once now; it prints the timer's next run and the
night's files:

```bash
ssh <server> "chmod 700 /usr/local/sbin/app-backup && systemctl daemon-reload && systemctl enable --now app-backup.timer && systemctl start app-backup && systemctl list-timers app-backup --no-pager && ls -l /var/backups/app"
```

Off the box, every night after 02:30, on a machine of the maintainer's
choice (`<backup-folder>` there, a placeholder until it is picked): the
copies pulled, `0600`, the newest seven of each environment kept:

```bash
rsync -a <server>:/var/backups/app/ <backup-folder>/ && chmod 600 <backup-folder>/*.tar.age && for e in app-prod app-stg app-dev; do ls -1t <backup-folder>/$e-*.tar.age 2>/dev/null | tail -n +8 | xargs rm -f --; done
```

A restore tried, on the machine with the private key; it prints `ok` and
the number of accounts:

```bash
d=$(mktemp -d) && age -d -i <backup-key-file> <backup-folder>/app-prod-<date>.tar.age | tar -C "$d" -xf - && sqlite3 "$d/backup.sqlite" "PRAGMA integrity_check; SELECT count(*) FROM users;" && rm -rf "$d"
```

Last restore tried: not yet. Write its date here each time, at least once
a quarter.

- **As the database's own user,** so SQLite never leaves a root-owned
  `-shm` the app can't open.
- **The box holds no key to the copies off it:** they are pulled, so a
  taken box can't delete them.
- A failed night shows in `systemctl status app-backup --no-pager`; the
  timer runs a missed night at the next boot (`Persistent=true`).
- A real restore is Rollback's database line, with the decrypted
  `backup.sqlite` as `app_production.sqlite` in place of `db.prev/`'s, and
  the `uploads/` folder beside it.

## The box (once per server)

SSH, the kernel and the services, for every project on the box. As an
islands app on this stack set its box, 2026-11-01.

SSH: no forwarding, three tries, the ed25519 host key alone; checked
before the reload, then a new login tried:

```bash
ssh <server> "printf 'X11Forwarding no\nAllowTcpForwarding no\nMaxAuthTries 3\nHostKey /etc/ssh/ssh_host_ed25519_key\n' > /etc/ssh/sshd_config.d/01-hardening.conf && sshd -t && systemctl reload ssh" && ssh <server> true && echo "new login ok"
```

The kernel: no ICMP redirects, faked senders dropped and logged, its own
addresses hidden; it prints the 13 lines:

```bash
ssh <server> "printf 'net.ipv4.conf.all.accept_redirects = 0\nnet.ipv4.conf.default.accept_redirects = 0\nnet.ipv6.conf.all.accept_redirects = 0\nnet.ipv6.conf.default.accept_redirects = 0\nnet.ipv4.conf.all.send_redirects = 0\nnet.ipv4.conf.default.send_redirects = 0\nnet.ipv4.conf.all.rp_filter = 2\nnet.ipv4.conf.default.rp_filter = 2\nnet.ipv4.conf.all.log_martians = 1\nnet.ipv4.conf.default.log_martians = 1\nkernel.kptr_restrict = 1\nkernel.yama.ptrace_scope = 1\nnet.core.bpf_jit_harden = 2\n' > /etc/sysctl.d/90-hardening.conf && sysctl -p /etc/sysctl.d/90-hardening.conf"
```

One-time jobs off, since nothing uses them; it prints `disabled`:

```bash
ssh <server> "systemctl disable --now atd && systemctl is-enabled atd"
```

The disk, then the journal's share and each environment's database and
uploads; under 80% used:

```bash
ssh <server> "df -h / && journalctl --disk-usage && du -sh /var/lib/app-* /var/backups/app"
```

Security updates installed by themselves, once; it prints both settings
`"1"`:

```bash
ssh <server> "apt install -y unattended-upgrades && echo 'unattended-upgrades unattended-upgrades/enable_auto_updates boolean true' | debconf-set-selections && dpkg-reconfigure -f noninteractive unattended-upgrades && apt-config dump | grep -E 'Periodic::(Update-Package-Lists|Unattended-Upgrade) '"
```

Their last run, and a reboot a new kernel waits for (`no reboot waiting`,
or the packages that want it):

```bash
ssh <server> "systemctl is-enabled unattended-upgrades && tail -3 /var/log/unattended-upgrades/unattended-upgrades.log; if [ -f /var/run/reboot-required ]; then cat /var/run/reboot-required.pkgs; else echo 'no reboot waiting'; fi"
```

- **Keys only first:** password logins off in the box's own setup
  (`PasswordAuthentication no`); `01-hardening.conf` sits beside it.
- **VS Code's Remote-SSH needs `AllowTcpForwarding`.** Drop that line
  before using it on the box.
- The RSA and ECDSA host key files stay on disk unused: Debian makes them
  again at every boot.
- **A reboot takes every site on the box down for a minute:** pick a quiet
  hour, then each site's code through Caddy ("Caddy's hardening").

## The origin key (once per server)

Cloudflare adds a secret header, `X-Origin-Key`, to every request. Caddy's
`origin_check` snippet drops requests without it. This stops another
Cloudflare account from reaching your server through Cloudflare's own
addresses.

Create the key and the snippet on the box; it prints the file's mode and
owner, `640 root:caddy`, never the key:

```bash
ssh <server> 'K=$(openssl rand -hex 32) && printf "(origin_check) {\n\t@no_key not header X-Origin-Key %s\n\tabort @no_key\n}\n" "$K" > /etc/caddy/origin-check.caddy && chown root:caddy /etc/caddy/origin-check.caddy && chmod 640 /etc/caddy/origin-check.caddy && stat -c "%a %U:%G" /etc/caddy/origin-check.caddy'
```

Then add `import /etc/caddy/origin-check.caddy` near the top of
`/etc/caddy/Caddyfile`, once: after the global options block `{ ... }` if
there is one, before any site block.

**The key lives only on the server and in Cloudflare's rules.** Never in
git, a chat or a screenshot. A new key means editing every zone's rule.

In each Cloudflare zone that points at this server: Rules, Create rule,
Request Header Transform Rule, name `Origin key`, all incoming requests,
set static header `X-Origin-Key`, value from the clipboard:

```bash
ssh <server> 'grep -o "[0-9a-f]\{64\}" /etc/caddy/origin-check.caddy' | tr -d '\n' | pbcopy && echo "key copied to the clipboard"
```

Check it, with the key masked in the output: the snippet with `<key>` in
its place, then `000` without the key, `200` with it.

```bash
ssh <server> 'sed "s/[0-9a-f]\{64\}/<key>/" /etc/caddy/origin-check.caddy; K=$(grep -o "[0-9a-f]\{64\}" /etc/caddy/origin-check.caddy); h=<domain>; curl -sk -m 5 --resolve $h:443:127.0.0.1 -o /dev/null -w "without key: %{http_code}\n" https://$h/; printf "X-Origin-Key: %s\n" "$K" | curl -sk -m 5 --resolve $h:443:127.0.0.1 -H @- -o /dev/null -w "with key: %{http_code}\n" https://$h/'
```

The key file readable by root and Caddy alone; it prints `640 root:caddy`:

```bash
ssh <server> "stat -c '%a %U:%G' /etc/caddy/origin-check.caddy"
```

Where it says anything else:

```bash
ssh <server> "chown root:caddy /etc/caddy/origin-check.caddy && chmod 640 /etc/caddy/origin-check.caddy && stat -c '%a %U:%G' /etc/caddy/origin-check.caddy"
```

## Manual run (without systemd)

```bash
ssh <server> -t "systemctl stop app-prod && cd /srv/app/prod && { pkill -f '^/srv/app/prod/app ' || true; } && set -a && . ./secrets.env && set +a && LOCO_ENV=production BINDING=127.0.0.1 PORT=5150 LEPTOS_OUTPUT_NAME=app LEPTOS_SITE_ROOT=site LEPTOS_SITE_PKG_DIR=pkg LEPTOS_ENV=PROD DATABASE_URL=sqlite:///var/lib/app-prod/app_production.sqlite?mode=rwc nohup runuser -u app-prod -- /srv/app/prod/app start > /srv/app/prod/app.log 2>&1 & sleep 1; tail -f /srv/app/prod/app.log"
```

- **Always `pkill -f '^/full/path '`.** A bare `pkill app` also kills
  staging and the dev server.
- At the nightly restart hour the app exits and stays down. Fine for a
  short session; `systemctl start app-prod` when done.

## Go-live (once)

1. The origin-key rule in the domain's Cloudflare zone.
2. A rollback rehearsed while nothing points at the site: a second deploy
   (Build and deploy), so the `*.prev` files and `db.prev/` exist, then
   both lines of Rollback, the database's first, then the Smoke test's
   server line, all 200; then deploy again.
3. DNS for `<domain>` (and `www`) to the server, proxied. Leave any MX,
   SPF and verification records alone.
4. The Caddy block (Step 4), validated and reloaded.
5. Once https works: Cloudflare, SSL/TLS, Edge Certificates, HSTS 12
   months, subdomains and preload on. That matches the header in
   `config/production.yaml`. There too, Always Use HTTPS on: an
   `http://` address answers a 301 to its https one, the address search
   engines keep. The check prints `301` and an `https://` location:

   ```bash
   curl -sI http://<domain>/login | grep -iE '^(HTTP|location)'
   ```
6. The backups (Backups, above): the timer on, the first night's files
   pulled off the box, a restore tried and its date written there.
7. The uptime monitor on `https://<domain>/up` and its alert (Server,
   above).
8. Search engines, once `https://<domain>` answers:
   - Google Search Console, Add property, Domain: `<domain>`, without
     `https://` or `www`. Add the TXT record it gives to the zone (name
     `@`), then Verify. **Keep the record:** Search Console checks it
     again and, after a warning and a grace period, ends your access
     without it.
   - There, Sitemaps: submit `https://<domain>/sitemap.xml`. URL
     Inspection on `https://<domain>/`: Request indexing.
   - Bing Webmaster Tools, My Sites, Import: sign in with the Google
     account that owns the property. The site comes verified, with its
     sitemap.
   - PageSpeed Insights on `/` and `/login`, Mobile and Desktop: LCP 2.5 s
     or less, CLS 0.1 or less. A new site has no field data yet: check
     Search Console's Core Web Vitals report 28 days later; a small site
     may still have none.
9. Submit `<domain>` at https://hstspreload.org. **Last on purpose:** from
   then on every subdomain must be https, and removal takes months.

## Without Cloudflare

With only Caddy in front, `CfConnectingIp` breaks the rate limiter: any
client can send its own `CF-Connecting-IP` and pick its bucket, and every
client that sends none shares Caddy's. The limiter also refuses to start a
deployed environment keyed on the TCP peer, which behind a proxy is the
proxy.

- Leave out the firewall loop, both snippets' imports and the `header_up`
  line.
- Leave out the two `:80` addresses: Caddy then answers `http://` itself
  with a redirect to https, the address search engines keep. Go-live step
  5's `curl` check shows it.
- Switch to `X-Forwarded-For`, which Loco calls `RightmostXForwardedFor`:
  extend `KeySource` and its config-to-key mapping in
  `src/middleware/rate_limit.rs`, and update the limiter's request tests and
  `tests/config.rs`, which pin the current behaviour.
