# SEO audit: the starter's own list

Read by `/seo-audit`.

## Site

- A template, not live: production's address is `server.host`, `https://example.com` until a project sets its own (`config/production.yaml`).
- Hidden on purpose: development, test, dev-server and staging send `Disallow: /` (`src/controllers/robots.rs`); production `Allow: /` and its `Sitemap:` line.
- The kind: a plain web app with accounts, no shop, no location, no YMYL content. One language (`lang` from the page's meta, `src/views/layout.rs`).
- Rendered on the server (Leptos islands); htmx moves between pages, every link a plain `href`.
- `/sitemap.xml` lists the public pages (`PUBLIC_PAGES`, `src/controllers/public_pages.rs`), named by production's `/robots.txt`; the home page's `WebSite` JSON-LD names the site (2026-11-30).

## Templates

The head for all: `shell` in `src/views/layout.rs` from each page's `PageMeta` (title, description, `robots`, `canonical`, the JSON-LD, Open Graph with a 1200×630 `og:image` once `OG_IMAGE` is set), through `render_page` (`src/render.rs`).

| Template | Route | Index |
|---|---|---|
| Home | `/` (`src/controllers/home.rs`) | yes |
| Sign-in | `/login` (`login.rs`) | yes |
| Register | `/register` (`register.rs`) | yes |
| Forgot | `/forgot` (`forgot.rs`) | yes |
| Reset, verify | `/reset`, `/verify` (`reset.rs`, `verify.rs`) | `noindex` |
| Account | `/account` (`account.rs`) | `noindex` |
| Not found, the error page | any (`not_found.rs`, `src/middleware/error_page.rs`) | `noindex` |
| The browser tests' parts | `/e2e/parts` (`parts.rs`) | `noindex` |
| `/llms.txt`, `/robots.txt`, `/sitemap.xml` | `llms.rs`, `robots.rs`, `sitemap.rs` | text, XML |

## Decided

- `/llms.txt` lists every public page (`CLAUDE.md`, "A new public page"): kept, though no search engine reads it.
- 2026-11-30: the sitemap carries no `<lastmod>`: the template's pages have no day they changed, and Google reads it only where it is accurate.
- 2026-11-30: http goes to https at Cloudflare (Always Use HTTPS, production's go-live step 4), not by dropping Caddy's `:80` addresses.
- 2026-11-30: the header links the sign-in on every page, so a crawler reaches the public pages from `/`; a project may move it, never drop the link from `/`. A page that knows its visitor is signed in (`PageMeta::signed_in`: the account page, the sign-in page while signed in) leaves it out; those pages are `noindex` or `no-store`, never a crawler's.
- 2026-11-30: staging and the dev server keep `Disallow: /` beside their `X-Robots-Tag: noindex`; Google never reads the header there, and that is accepted.
- 2026-11-30: the home page's title is the tagline, then the app's name (`TAGLINE`); the site's name stays `APP_NAME` in the `WebSite` JSON-LD.

## Trade

None: no products, no locations.

## Last audit

2026-11-30, the whole site, tip main `389beff`: 0 Critical, 0 High, 0 Medium, 5 Low, all five fixed the same day (production refuses a non-https `server.host`; Always Use HTTPS at go-live; the header's sign-in link; the staging and dev-server comments on `noindex`; the home title's tagline). Deferred until live: field data, the live reports, off-site.
