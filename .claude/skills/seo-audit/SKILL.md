---
name: seo-audit
description: Use when the maintainer asks for an SEO audit, "how well is the site SEO optimised", "will Google index it", "check the structured data", or before and after a go-live or a big template change. A white-box audit of a web app's source (and its live site once it is live) the community's way, by page template: scope and templates first, then crawling and indexing, structured data, content and trust (YMYL where it applies), local and Shopping, speed, the live reports and off-site. Only how search engines and AI search find, read and show the site; each finding checked against a search engine's own documentation and the site's own meaning, ranked Critical to Low, a do-now list of at most ten; the project's list (.claude/seo.md) first. Read-only, no edit until the maintainer's go.
---

# SEO audit

**SEO is one thing** (the maintainer's definition, 2026-11-28): how Google, Bing, other search engines and AI search (ChatGPT search, Perplexity, Apple's and Google's AI answers, their crawlers) find, read and show the site. Nothing else is reported, not even as Low: no law or regulator's rule (a rulebook, a mark or logo the law requires, a legal notice), no business fact checked for its truth, no check that the app works, no accessibility for its own sake.

An audit's first goal, Google's own words: "make sure no technical issues prevent or interfere with crawling or indexing" (Martin Splitt, Search Central, via SEJ 2025-11-06). Checklists and tools are input, adapted to the site: "don't follow your tools blindly". Read-only.

With ultracode on, a workflow: one agent a pass, every finding checked by a second agent; the report written in a fresh context from the passes' notes, not by the agents that collected them (Sitebulb's AI-audit write-up, 2026-06-04). With it off, inline, one pass, one subagent at most (the maintainer's rules: `CLAUDE.local.md`, `~/.claude/CLAUDE.md`). An agent runs no cargo command, starts no server and edits nothing.

## The project's list first

Read `.claude/seo.md` in the project's root: the production domain and whether it is live, the environments hidden on purpose, the page templates and their routes, the dated decisions (a noindex, a canonical rule) and the business facts the maintainer confirmed, the trade's rules that touch search (a Merchant Center policy for the trade and the country), what the last audit found and what was done. **The list beats the code:** a fact in its Decided list, or one the maintainer gives, beats a code comment, a doc, a sample value or a recall; a comment that disagrees is never a finding, at most one line to the maintainer outside the report. No list: say so, run anyway, and propose one at the end (a new project copies the starter's).

## Scope: what changed, not the whole site again

The whole audit runs once, then only on the maintainer's word, after a big template change or at go-live (2026-11-29: three full audits in two days, each a fresh dig into code nobody had touched, kept finding "new" polish). Every other audit reads only what changed since the last audit's tip (`.claude/seo.md`, Last audit): `git diff <tip>..main`, the templates those files draw and the passes they touch, named at the top of the report with the tip. No tip recorded: say so and ask, never a full audit by default.

## Sources

Opened before quoted, each time, current: Google Search Central (developers.google.com/search), its blog and its documentation updates page (developers.google.com/search/updates, every entry since the last audit read), Google's "AI features and your website", Apple's About Applebot (support.apple.com/119829), OpenAI's crawlers page (platform.openai.com/docs/bots), Perplexity's crawlers page (docs.perplexity.ai), schema.org, web.dev, Bing Webmaster's guidelines and docs, Google's Merchant Center policies (only for what may appear in Shopping and free listings) and the Business Profile guidelines (only for local results). The Search Quality Rater Guidelines' latest edition only as what Google's systems aim for, never as a ranking factor ("Rater data is not used directly in our ranking algorithms", Google's helpful-content page). Practitioners (Sitebulb, Semrush, Ahrefs, Aleyda Solis, BrightLocal, Whitespark) for practice, said so; never a vendor's score as a rule. **Never a source:** a law, a regulator, a chamber's rulebook or an accessibility standard; a finding only such a source supports is dropped.

## Passes

In this order: the fundamentals before templates and content, speed after them (Semrush 2026-04, Ahrefs, Sitebulb). Each pass marks a check from the code, the live site, or both; one the site cannot have yet (not live) is listed as deferred, never guessed.

### 0. Scope and templates (code)

- The stack: how pages render (on the server or by script), the routing, where the head, the robots meta, the canonical and any structured data are written, which environment is live.
- The site's kind: a health or money site is YMYL, where Google's systems give more weight to E-E-A-T and content should be "consistent with established expert consensus" (Google's helpful-content page; E-E-A-T itself is no ranking factor); said at the top of the report.
- **The templates** (home, category, product, filtered list, sorted list, paginated list, search, location, post, plain pages, basket, checkout, account, 404), each with the number of URLs it makes (a database count), so every finding carries its reach.
- The site against Google's crawl-budget brackets (a million pages weekly, ten thousand daily, many "Discovered – currently not indexed").
- What does not apply, one line each (hreflang on a one-language site).

### 1. Crawling and indexing (code)

- HTTPS: every http address a 301 or 308 to https, HSTS sent, no mixed content (no `http://` in the views, the markup or the sitemap); live, the CDN's "Always Use HTTPS" at go-live.
- robots.txt: crawling, never indexing; nothing the page needs to render blocked; the sitemap named; production's apart from the other environments'.
- Every `noindex`, `nosnippet`, `data-nosnippet`, `max-snippet` in the source, each intended (they limit AI features too, Google's gen-AI controls page and Applebot's answers alike); none set or removed by script.
- Canonicals per template: absolute, self-referencing, the redirect, the canonical and the sitemap naming one URL; never noindex or robots.txt used to choose one.
- The sitemap: canonical, indexable 200 URLs only, absolute; 50,000 URLs or 50 MB a file, an index above; `lastmod` the last real change, never the build time; `priority` and `changefreq` no fix.
- Status codes: 301 or 308 for a move, no chains, 404 or 410 for a removed product, no soft 404, no 5xx or 429 under normal load.
- Faceted navigation: filter URLs kept out of crawling (robots.txt, Google's advice), or else one order, `&` separators, no duplicates, a 404 for an empty or nonsensical combination; nofollow only where every anchor carries it.
- Pagination: each page its own canonical, never page 1's; a plain `<a href>` to the next; no page in a `#` fragment; `rel=next/prev` not relied on. A sorted variant noindex or disallowed.
- Internal links: every page meant to rank reached by an `<a href>`; categories link their products and subcategories; nothing reachable only through search or script; orphans.
- Rendering: the main content, the links, the canonical, the robots meta and the structured data in the server's HTML; the same on every screen size and user agent (mobile-first indexing). A script the page needs to work is no finding while that HTML is there.
- Each template's HTML well under Googlebot's 2 MB, the content and the structured data early.
- AI crawlers: search bots (OAI-SearchBot, PerplexityBot, Applebot) apart from training controls (GPTBot, Google-Extended, Applebot-Extended, CCBot); a CDN's managed bot rules checked for blocking the first by accident. The training controls are a choice the project's list records, never a finding either way. Google-Extended and Applebot-Extended are no Search control; Applebot-Extended crawls nothing.
- Applebot: with no group of its own it follows Googlebot's; it ignores `crawl-delay`; it may render, so nothing a page needs blocked.
- IndexNow for Bing and the others (not Google), where products change often.

### 2. Structured data and the head (both)

- A buyable product: merchant-listing markup, `Product` with `Offer` (price, `priceCurrency`, availability as the page shows it; `shippingDetails`, `hasMerchantReturnPolicy` recommended; `gtin` on the Product); a unit price as `UnitPriceSpecification`; a struck price `StrikethroughPrice`, the sale's dates in order (`validFrom` to `validThrough` or `priceValidUntil`); `category`, a Google product category where one fits; `hasAdultConsideration` on an adult-oriented product.
- `Organization` (its most specific type, `OnlineStore`) with the shipping and return policy once; a product's own only where it differs.
- Each physical location its own `LocalBusiness` subtype (`Store`, `Restaurant`…): address, geo, `openingHoursSpecification`, telephone, the url of its own page (Google's local business doc); each value the same on the page, in the markup and on its listings, the facts themselves from the project's list.
- `BreadcrumbList` from the same trail the page draws (Google's breadcrumb doc).
- Never review stars on the business's own Organization or LocalBusiness; only reviews shown on that page, none imported, none incentivised.
- Every marked-up value visible on the page; no type Google no longer shows (FAQ for most sites, ClaimReview, Course Info, Special Announcement, Vehicle Listing…) counted as a gain.
- Images, for image search (Google's image SEO page): every content image an `<img>` with a fallback `src` in the server's HTML, never a CSS background; an `alt` that says what it shows, as Google reads it; `srcset` for its sizes; near the text it belongs to. A file name gives only "very light clues": low, and never against a hashed name the cache needs. An image sitemap only for images Google might otherwise miss.
- The head per template: a unique `<title>` and a description (Google's title-link and snippet docs); a clear main heading (Google allows any number of `h1`); `lang`; the site's name (Google's site-names doc); Open Graph with the page's own large image (Google Discover reads `og:image`); the icons (Google's favicon doc). Never meta keywords.
- Live: each template through the Rich Results Test and URL Inspection; eligibility reported, a rich result never promised.

### 3. Content and trust (code)

- Trust on a YMYL site (Google's helpful-content page: trust is the most important part of E-E-A-T): who runs the site, who wrote or checked the content, how to reach them, clear from every template (the footer is enough). The fields a legal notice or a regulator requires are not checked.
- The customer-service pages (contact, payment, returns, delivery) reachable from every page and agreeing with the checkout, the markup and Search Console's shipping and returns settings, as Google's merchant listings read them.
- Google's Who, How and Why: an author where readers expect one; how automation or AI was used; made for people first.
- Health text: a byline linked to an author's page; "reviewed by" a professional, linked, where one checked it (Google's helpful-content page). An easily verified factual error, or a claim against established expert consensus, is a trust finding; the audit does no medical review of its own.
- Supplier copy: the share of product pages with the supplier's text alone, and what each template adds of its own (unit price, stock, a professional's note, pack details). A fix adds value, never spinning or rewording.
- AI-written copy at scale is a scaled-content risk (Google's spam policies); health copy checked by a person, titles and alt texts too.
- Each category page a short text of its own in the server's HTML; product text in the words shoppers search with (brand, ingredient, form, pack): practitioners' advice, said so, Medium at most.
- A health article shows its date, on the page and in its markup (`datePublished`, `dateModified`; Google's byline-date doc); no date asked of a product or a plain page.
- Never word count or a target length.

### 4. Local and Shopping (both)

- Code: one page per real location, the name, address and phone exactly as on its listings, its hours, special days included, the same on the page, in `openingHoursSpecification` and on its listings; no pages for towns without one (doorways). The facts come from the project's list; only a mismatch is a finding, never their truth.
- Code: which products Google lets appear in Shopping and free listings, under Merchant Center's policies for the trade and the country (Healthcare and medicines, Unapproved substances, Misrepresentation for health claims, where they apply), before any feed is planned.
- Live: one Business Profile per location, the real name (no keywords), the same primary category, each linking to its page; reviews asked for within Google's Business Profile review policy (no incentive, no gating, no staff), their number and score counting toward prominence (Google's local ranking help).
- Live: Bing Places and Apple Business per location, their cards checked.
- Ranked by what moves local results (Whitespark's survey): the primary category, the name, the address, accurate hours; proximity is no fix.

### 5. Speed and page experience (both)

- Code and lab per template: the LCP element and its priority (only the LCP resource's own `fetchpriority` or preload), the shifts (image sizes, fonts and their fallback metrics), the main thread's work on every page as it bears on INP, caching and compression. Lab numbers (Lighthouse, TBT) are diagnostics, never the Core Web Vitals verdict; Lighthouse cannot measure INP.
- **Never lower, defer or drop what the page needs to work** (a script, a style, a font) for a speed gain, nor go against a priority the project's list records as decided.
- Live: field data at the 75th percentile, mobile and desktop apart: LCP 2.5 s, INP 200 ms, CLS 0.1. A new site with little traffic has no CrUX data: said so, measured with its own real-user data until it has.
- Never a perfect Lighthouse score as an SEO goal: speed is reported as Google's Core Web Vitals field data measure it.

### 6. The live site (live, once it is live)

- Search Console's Page indexing: every important page's canonical indexed; the site's own causes first; intended exclusions confirmed, never listed as errors.
- URL Inspection's live test for what Googlebot fetches and renders now; never proof of the canonical or of ranking.
- Crawl stats (over about a thousand pages): mostly 200, the response time, the host's status.
- The server's logs: Googlebot verified by reverse and forward DNS or Google's IP ranges, Applebot by `*.applebot.apple.com` or Apple's ranges, Bingbot by DNS, OAI-SearchBot and PerplexityBot by their published IP lists, never a user agent; crawled URLs by template, status and parameter, against the audit's own crawl; Google Search's visits told by their `Referer`, as Google's page on it says.
- A full crawl with an HTML crawler (Screaming Frog, Sitebulb; a JavaScript crawler only where script changes the content); every count explained before it is a finding (404s after removed products are normal).
- Bing Webmaster Tools, the same; its AI Performance report. Search Console's generative-AI report, and its "Search generative AI" setting recorded as a choice.
- Search Console's shipping and returns settings and any Merchant feed against the markup; a conflict named with the source Google will use.
- Dated against Google's update calendar; before and after compared a full week after a core update ends.

### 7. Off-site (live)

- The locations' reviews (prominence, Google's local ranking help) and what the press and other sites say about the business (reputation); few reviews read with care. Mentions reported as correlated with AI visibility, never as a lever.

## Proof

Every finding, of every severity, carries one line on why it is SEO: the search engine's or AI search's own documentation that ties it to search (Google Search Central, Bing Webmaster, Apple's Applebot, OpenAI's and Perplexity's crawler docs, schema.org, web.dev, Merchant Center, Business Profile), quoted and linked with its date; a finding without one is dropped before its severity is set. Then it is checked against this site's meaning, read from the project's list first; a finding that fails either check is dropped. Each from the code by file and line, or from the live site by the report or URL that shows it; a doubt is reported as a doubt.

## Never reported

Anything outside SEO (the definition at the top): a law or regulator's duty, a legal notice, a business fact's truth, the app working, accessibility for its own sake; a tool's health score or a perfect Lighthouse score as a goal; lab INP or TBT as the verdict; meta keywords; word count; a missing llms.txt, content chunked or rewritten for AI, a separate "GEO" checklist; `priority` or `changefreq`; intended exclusions as errors; raw 404 counts; a rich result promised; FAQ or another retired type added; supplier text spun; city pages without a location; keywords in a Business Profile's name; Shopping or free listings for products Merchant Center's policy bars in the country; traffic compared across a core update's rollout; a training crawler allowed or blocked; what the project's list records as decided, unless a search engine's documentation shows its reason wrong, quoted (a code comment, a doc or a recall never reopens it).

## Severity

| | Meaning |
|---|---|
| Critical | blocks crawling or indexing of revenue pages (products, categories) |
| High | loses revenue pages' visibility, or on a YMYL site a gap Google's helpful-content page names (who runs the site, how to reach them, who wrote or checked it), many URLs |
| Medium | weakens a template's results, or a few revenue pages |
| Low | polish, or a page that earns little |

Set from search alone, from four things (Sitebulb, 2026-05): the impact on revenue pages, the number of URLs, whether it blocks or only weakens, and the cost of the fix. Uncontrolled faceted or parameter URLs rank high. A legal or regulator's duty never sets or raises one.

## Report

- The top: the site's kind, the audit's goal (found, read and shown by search engines and AI search, nothing else), its scope (the whole site, or the diff from its tip), what is live and what was deferred; counts by severity. No score.
- **Lows counted, not listed:** Critical, High and Medium each in full; the Lows one line, their count and their templates, written out only when the maintainer asks for them.
- **Do now**: at most ten, high impact and low effort first (Aleyda Solis); the rest a later round.
- One section a template, each fix said once with the URLs it reaches, then one for the site-wide issues.
- Each finding in three parts: the symptom with a data point, the root cause, the action; its file link with the line, and the search engine's or AI search's doc that ties it to search, linked with its date.
- An implementation table: the finding, the owner (the code, the maintainer, the client), the effort, what it waits on, and the test that will pin the fix (a request test, a unit test, a browser test).
- An appendix for the detail (canonical rules, the sitemap's shape, the JSON-LD) the findings point to.
- What was done well, in one table; what was not checked, and why.
- Then one question: "go all", "go 1, 3" or "skip". Nothing is edited before the go; the fixes go to the working session as sub-tasks.
- **What the maintainer drops or decides is written down:** each finding the maintainer skips, drops or settles goes into `.claude/seo.md`'s Decided list with its date, and the audit's tip and date into Last audit, in the same task as the fixes (or a task of its own where there are none), so no later audit raises it again.
- After a release that touched what a pass checks, that pass again, on the diff alone (Scope, above); after a migration or a big template change, the whole audit. Each finding of the last audit then graded fixed, partly fixed or not fixed, with its evidence (the file and line, or the test that pins it).

## The list's shape

`.claude/seo.md`, in the project's git, short: `## Site` (the domain, live or not, the hidden environments, the kind), `## Templates` (each with its route and where its head is written), `## Decided` (each dated call a pass would otherwise report, and the business facts the maintainer confirmed, which beat any code comment), `## Trade` (only what a search engine's own policy rules for the trade and the country, such as a Merchant Center bar), `## Last audit` (the date, the tip, the open findings). A project's own facts (the scripts it needs, its hours, its country's bar) go there, never into this skill. Task ids stay out of it where the project's guard keeps them in its plan alone.
