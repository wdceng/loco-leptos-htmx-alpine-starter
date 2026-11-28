# SEO audit: the starter's own list

Read by `/seo-audit`.

## Site

- A template, not live: production's address is `server.host`, `https://example.com` until a project sets its own (`config/production.yaml`).
- Hidden on purpose: development, test, dev-server and staging send `Disallow: /` (`src/controllers/robots.rs`); production `Allow: /`.
- The kind: a plain web app with accounts, no shop, no location, no YMYL content. One language (`lang` from the page's meta, `src/views/layout.rs`).
- Rendered on the server (Leptos islands); htmx moves between pages, every link a plain `href`.
- No sitemap and no structured data yet.

## Templates

The head for all: `Meta` and `Head` in `src/views/layout.rs` (title, description, `robots`, `canonical`, Open Graph with a 1200×630 `og:image`), through `render_page` (`src/render.rs`).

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
| `/llms.txt`, `/robots.txt` | `llms.rs`, `robots.rs` | text |

## Decided

- `/llms.txt` lists every public page (`CLAUDE.md`, "A new public page"): kept, though no search engine reads it.

None else yet: the maintainer's calls go here, dated.

## Trade

None: no products, no locations.

## Last audit

None yet.
