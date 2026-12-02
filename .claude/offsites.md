# Offsites: the starter's own list

Read by `/offsites`. The checks' lines: `docs/production.md`, `docs/staging.md`, `docs/dev-server.md` (Deploy, Unit commands, Server, One-time setup); the app's: `docs/development.md`, The app.

## Box

The template's environments, as its deploy docs set them up; the box's address, where one exists, in the maintainer's `CLAUDE.local.md`.

| Environment | Unit | Port | Directory | Database | Host | Live |
|---|---|---|---|---|---|---|
| dev-server | `app-dev` | 5152 | `/srv/app/dev` | `/var/lib/app-dev/app_dev-server.sqlite` | `dev.<domain>` | no |
| staging | `app-stg` | 5151 | `/srv/app/stg` | `/var/lib/app-stg/app_staging.sqlite` | `staging.<domain>` | no |
| production | `app-prod` | 5150 | `/srv/app/prod` | `/var/lib/app-prod/app_production.sqlite` | `<domain>` | no |

## Stores

| Store | App | Live |
|---|---|---|
| App Store, Google Play | `com.example.app`, a placeholder ("Start a new project", `docs/development.md`) | no |

## Set aside

- Every check while nothing is live: the template is copied, not deployed. A project made from it fills this list at its first deploy.
- The backups' off-box machine (`<backup-folder>`) and the uptime monitor (`<monitor>`, `<alert address>`): placeholders in `docs/production.md` until a project picks them (2026-12-02).
