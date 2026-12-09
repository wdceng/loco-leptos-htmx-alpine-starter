//! The HTML document every page is rendered into.
//!
//! Loco controllers own the routes; each one renders a page component inside
//! this shell. The shell is server-rendered HTML with htmx and Alpine in its
//! `<head>` ([`Scripts`]), and the two Leptos helpers: the hydration scripts
//! that load the islands bundle, and the dev-only auto-reload hook.
//!
//! Moves between pages happen in place: every link and form in the page's
//! region (`#page`) is boosted, so htmx fetches the next page and swaps its
//! region in, and the `Navigation` island (src/islands.rs) does what a
//! swap needs beyond that. Without htmx (blocked, not loaded yet) every
//! link and form still works as a plain one.

use chrono::Datelike;
use leptos::{
    attr::{
        any_attribute::{AnyAttribute, IntoAnyAttribute},
        custom::custom_attribute,
    },
    either::Either,
    prelude::*,
};

use crate::{
    assets::Assets,
    controllers::login,
    islands::{BUILD_META, Navigation, PAGE_ANNOUNCE, PAGE_NOT_LOADED, PAGE_REGION, PAGE_STATUSES},
    paths::{
        self,
        assets::{js, vendor},
    },
    views::pages,
};

/// htmx's settings, its `htmx-config` meta: no indicator styles of its own
/// (they'd be inline, which the CSP refuses); no swap of a 4xx or 5xx
/// unless the element names the status (the region names every status the
/// app answers with a page, [`PAGE_STATUSES`]); the Alpine and preload
/// extensions, the preload's own boost mode off (it would fetch a page for
/// every scroll a phone starts on a link); Back and Forward in place
/// (`history`), htmx fetching the earlier page again into the region
/// (`hx-history-elt`); a morph leaves islands alone; swaps go in at once, no
/// view transition, and no settle: htmx's default gives each new element
/// whose `id` matches an old one the old one's attributes for a frame, so
/// a menu with the same `id` on every page would arrive open and fade shut
/// over the new page (`defaultSettleDelay`; found in an islands app). The
/// loading bar is the stylesheet's, on htmx's request class ([`PAGE_LOADING`]).
pub const HTMX_CONFIG: &str = r#"{"includeIndicatorCSS":false,"noSwap":[204,304,"4xx","5xx"],"extensions":"alpine-compat,preload","preload":{"autoBoost":false},"history":true,"morphSkip":"[hx-morph-skip], leptos-island","transitions":false,"defaultSettleDelay":0}"#;

/// An upload's form's own wait in the browser, its `hx-config`
/// ([`BusyForm`]'s `config`), 115 s in place of htmx's 60: the one request
/// that may take long, a picture from a phone on mobile data, has 110 s on
/// the server (middleware/timeout.rs), which answers first. As an islands
/// app on this stack does it.
pub const UPLOAD_CONFIG: &str = r#"{"timeout":115000}"#;

/// The bar across the top of the screen while a move waits, by its id:
/// drawn by the stylesheet alone (style/tailwind.css names the id itself).
const PAGE_LOADING: &str = "page-loading";

/// What a move that never loaded says ([`PAGE_NOT_LOADED`]).
const PAGE_NOT_LOADED_SAYS: &str = "The page didn't load. Check your connection and try again.";

/// When a page a link leads to starts loading: at a mouse's press, the
/// click a moment later taking the answer already on its way (100 to 150 ms
/// saved per move). Never at a hover, which would fetch every link the
/// pointer crosses, nor at a touch, which starts most scrolls on a phone.
/// A POST is never fetched ahead.
pub const PRELOAD: &str = "mousedown";

/// How a move goes in: the answer's region in place of the page's own, the
/// page at its top. Carried by `hx-boost` it applies to boosted links and
/// forms alone, so an element with its own `hx-*` keeps its own target;
/// carried by a status, an error page from any request in the region shows
/// in the region.
const TO_REGION: &str =
    r##"{"target":"#page","select":"#page","swap":"outerHTML show:top showTarget:body"}"##;

/// The page's region's attributes, the part a move replaces: every link and
/// form in it boosted ([`TO_REGION`]), a GET started at a press
/// ([`PRELOAD`]), and every status the app answers with a page of its own
/// shown in it ([`PAGE_STATUSES`]), so a link to a missing page shows the
/// not-found page instead of doing nothing. htmx 4 inherits only what says
/// `:inherited`.
fn region_attributes() -> Vec<AnyAttribute> {
    [
        custom_attribute("hx-boost:inherited", TO_REGION).into_any_attr(),
        custom_attribute("hx-preload:inherited", PRELOAD).into_any_attr(),
    ]
    .into_iter()
    .chain(PAGE_STATUSES.iter().map(|status| {
        custom_attribute(format!("hx-status:{status}:inherited"), TO_REGION).into_any_attr()
    }))
    .collect()
}

/// A wait in words: "1 second", "2 seconds". The one way a page says one:
/// the 429 page's, the sign-in code's.
#[must_use]
pub fn seconds(n: u64) -> String {
    if n == 1 {
        "1 second".into()
    } else {
        format!("{n} seconds")
    }
}

/// Text as HTML and XML write it: `&` and the brackets as entities. The
/// one escape for text written by hand: the sitemap's, and a `<title>`'s,
/// which the shell writes as raw content (`inner_html`): the parser ends a
/// title at `</title>` and decodes character references in it, so the text
/// shows exactly as typed.
#[must_use]
pub fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// htmx's settings ([`HTMX_CONFIG`]), htmx, its Alpine and preload
/// extensions, the glue that wakes islands htmx swaps in
/// (`public/js/htmx-islands.js`) and Alpine's CSP build, each the way its
/// author documents it. htmx's way: plain tags, each extension after htmx.
/// They run while the page is still being read, so htmx waits for
/// `DOMContentLoaded` to set up the page, the extensions long in by then.
/// With `defer`, htmx started on a timer and could set up the first page
/// before preload's file had arrived, its links then without the press's
/// preload (htmx #4170). Alpine's way: `defer`, so it starts once the page
/// is read. Files from `script-src 'self'`, so no nonce. Alpine's CSP build
/// reads its attributes without `eval`, which the CSP refuses.
#[component]
fn Scripts() -> impl IntoView {
    view! {
        <meta name="htmx-config" content=HTMX_CONFIG/>
        <script src=vendor::HTMX_4_0_2_MIN_JS></script>
        <script src=vendor::HX_ALPINE_COMPAT_4_0_2_MIN_JS></script>
        <script src=vendor::HX_PRELOAD_4_0_2_MIN_JS></script>
        <script src=js::HTMX_ISLANDS_JS></script>
        <script src=vendor::ALPINEJS_CSP_3_17_5_MIN_JS defer></script>
    }
}

/// Shown in the header, the footer, the browser tab and under the icon on a
/// phone's home screen (the web manifest). One place to change when the
/// app gets its real name: a `TODO` left in it refuses production's boot
/// (src/deploy_checks.rs), and the browser tab shows the marker until then.
pub const APP_NAME: &str = "TODO App";

/// The app's name where a home screen has room for a word or two: the web
/// manifest's `short_name`, under the site's icon on an Android home
/// screen. The apps' own labels are set in their projects
/// ("Start a new project", docs/development.md). As an islands app on this
/// stack names it.
pub const SHORT_NAME: &str = "TODO App";

/// The page's surface colour as hex: `--color-surface` in
/// `style/tailwind.css` (Tailwind's white). Used where CSS can't reach: the
/// `theme-color` tag and the manifest's `background_color`. Change it
/// together with the stylesheet.
pub const SURFACE_HEX: &str = "#ffffff";

/// The primary colour as hex: `--color-primary` in `style/tailwind.css`
/// (Tailwind's blue-600, `oklch(54.6% 0.245 262.881)`). The manifest's
/// `theme_color`, the bars of the installed app. Change it together with
/// the stylesheet.
pub const BRAND_HEX: &str = "#155dfc";

/// The centred prose column shared by the landmarks: capped width, centred
/// by auto margins, side padding for narrow screens, at least the screen's
/// safe-area inset on each side (`--safe-area-left/right`,
/// style/tailwind.css), so a phone on its side keeps the text clear of its
/// camera. Defined once here; Tailwind's scanner picks the class names up
/// from this string. The 429 page (views/too_many_requests.rs) uses it too.
pub const COLUMN: &str = "mx-auto max-w-3xl pl-[max(1.5rem,var(--safe-area-left))] pr-[max(1.5rem,var(--safe-area-right))]";

/// The <body> classes, shared with the 429 page.
pub const BODY: &str = "min-h-dvh bg-surface text-ink";

/// A page's heading, its `<h1>`.
pub const TITLE: &str = "text-4xl font-bold tracking-tight";

/// The line under a page's heading.
pub const LEAD: &str = "mt-4 text-lg text-ink-muted";

/// A field's label, over it. A label after another field adds its margin
/// (`format!("mt-6 {LABEL}")`).
pub const LABEL: &str = "block font-semibold";

/// A text field, and its one refused look: red from its own
/// `aria-invalid`, which the server sets on a refused field and Alpine as
/// the visitor leaves one, so a screen reader hears what the eye sees.
pub const FIELD: &str = "mt-2 block min-h-11 w-full rounded-md border border-ink-muted px-3 py-2 aria-invalid:border-2 aria-invalid:border-danger";

/// The refusal's look: the line saying why a field was refused, above the
/// form, an alert the field's `aria-describedby` points at. A form's lines
/// add their margin (`mt-6`), the failed move's line its place.
pub const PROBLEM: &str = "font-semibold text-danger";

/// The line saying what was just done, above the form: read out politely,
/// never in the refusal's red.
pub const SAID: &str = "mt-6 font-semibold";

/// Alpine's check of a refused field as the visitor leaves it changed, its
/// `x-on:change`: the field's `invalid` follows the browser's own check, so
/// its mark (`x-bind:aria-invalid="invalid"`) and its [`ProblemLine`]
/// (`shown="invalid"`) go together once it passes.
pub const CLEARS: &str = "invalid = !$el.checkValidity()";

/// The line saying why a form was refused ([`PROBLEM`]), an alert: its
/// refused field is `aria-invalid` and points at `id` (`aria-describedby`).
/// Nothing where nothing was refused. `shown`, an Alpine expression, hides
/// it once the field's mark goes, so the line and the mark tell one story.
#[component]
pub fn ProblemLine(
    id: &'static str,
    problem: Option<String>,
    #[prop(optional)] shown: Option<&'static str>,
) -> impl IntoView {
    problem.map(|problem| {
        view! {
            <p id=id role="alert" class=format!("mt-6 {PROBLEM}") x-show=shown>
                {problem}
            </p>
        }
    })
}

/// The line saying what was just done ([`SAID`]), a status; nothing where
/// nothing was.
#[component]
pub fn SaidLine(said: Option<&'static str>) -> impl IntoView {
    said.map(|said| {
        view! {
            <p role="status" class=SAID>
                {said}
            </p>
        }
    })
}

/// A form posting to `action`, the one way every form is sent: a second
/// press sends nothing (`hx-sync`; htmx's default would queue one more
/// post), the form is `aria-busy` while on its way, and its button takes
/// the `busy:` look after 200 ms, so a fast answer never shows it. Never
/// `disabled`, which drops the button's name and value from the post.
/// Alpine's CSP build takes one expression per attribute. `class` its
/// place on the page; `enctype` for a file; `config` htmx's settings for
/// its request ([`UPLOAD_CONFIG`] for a file); `described_by` a line about
/// the whole form.
///
/// A failure a second try may cure (a timeout, the rate limit, the
/// server's error, a gateway's, no answer at all) keeps the form as it
/// was, what was typed in it too, and says so under it ([`NOT_SENT`]),
/// the next try clearing the line; as an islands app on this stack does
/// it. Any other refusal is its page in the region.
#[component]
pub fn BusyForm(
    #[prop(into)] action: String,
    #[prop(default = "mt-8 max-w-sm")] class: &'static str,
    #[prop(optional)] enctype: Option<&'static str>,
    #[prop(optional)] config: Option<&'static str>,
    #[prop(optional_no_strip)] described_by: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    view! {
        <form
            method="post"
            action=action
            enctype=enctype
            hx-config=config
            class=class
            aria-describedby=described_by
            hx-sync="this:drop"
            hx-status:408=KEEP_FORM
            hx-status:429=KEEP_FORM
            hx-status:500=KEEP_FORM
            hx-status:50x=KEEP_FORM
            x-data="{ sending: false, failed: false }"
            x-on:htmx:config:request="failed = false"
            x-on:htmx:before:request="sending = true"
            x-on:htmx:finally:request="sending = false"
            x-on:htmx:response:error="failed = true"
            x-on:htmx:error="failed = true"
            x-bind:aria-busy="sending"
        >
            {children()}
            <p
                role="alert"
                class=format!("mt-6 {PROBLEM} empty:hidden")
                x-text=format!("failed ? '{NOT_SENT}' : ''")
            ></p>
        </form>
    }
}

/// What [`BusyForm`] does with an answer a second try may cure: nothing,
/// so the form stays as it was, and its address too (htmx would push the
/// post's). htmx looks a status up whole, then as `50x`, then `5xx`, each
/// on the form and above it: `500` itself, or the region's would win;
/// `50x` for a gateway's, since `noSwap` takes every `5xx` first
/// (`HTMX_CONFIG`).
const KEEP_FORM: &str = "swap:none push:false";

/// What [`BusyForm`] says under its button when it didn't go through. In
/// Alpine's expression, so no `'` in it.
const NOT_SENT: &str = "It did not go through. Please try again.";

/// Every button's shape: a finger's height (`min-h-11`). A macro, so the
/// buttons below are whole literals the stylesheet's scan reads.
macro_rules! button_shape {
    () => {
        "mt-6 min-h-11 rounded-md px-4 py-2 font-semibold"
    };
}

/// A submit button's busy look: while htmx sends the form (`aria-busy` on
/// the form, through Alpine) after 200 ms, so a fast answer never shows it.
macro_rules! busy_look {
    () => {
        "transition-opacity busy:pointer-events-none busy:opacity-60 busy:delay-200"
    };
}

/// A form's submit button, with the busy look. Never `disabled`, which
/// drops the button's name and value from the post.
pub const BUTTON: &str = concat!(
    button_shape!(),
    " bg-primary text-on-primary ",
    busy_look!()
);

/// The main button of a step that can't be undone: [`BUTTON`] in the
/// danger colour, its busy look too.
pub const DANGER_BUTTON: &str =
    concat!(button_shape!(), " bg-danger text-on-danger ", busy_look!());

/// A button beside a form's main one that leaves without doing it: a
/// dialog's "Cancel". The main button's shape, its outline alone.
pub const QUIET_BUTTON: &str = concat!(button_shape!(), " border border-ink-muted text-ink");

/// A link standing on its own line, the next step from a page: the way
/// home under a notice, the sign-in page's ways to sign up or start over.
/// Never in running text, where a link is told by more than its colour.
/// A finger's height (`min-h-11`), as every control standing on its own.
pub const LINK: &str = "inline-flex min-h-11 items-center font-semibold text-primary";

/// The ways on from an auth form, under it: one link a line.
#[component]
pub fn NextSteps(links: Vec<(&'static str, &'static str)>) -> impl IntoView {
    view! {
        <ul class="mt-8 space-y-3">
            {links
                .into_iter()
                .map(|(href, words)| {
                    view! {
                        <li>
                            <a href=href class=LINK>
                                {words}
                            </a>
                        </li>
                    }
                })
                .collect_view()}
        </ul>
    }
}

/// The browser tab's title: the page's own name, then the app's. The one
/// place the app's name joins a title, the 429 page's too.
#[must_use]
pub fn full_title(name: &str) -> String {
    format!("{name} | {APP_NAME}")
}

/// Per-page values that go straight into `<head>`. The controller knows
/// the language and title of the page it is serving, so they are passed in
/// as plain data rather than collected from the component tree.
#[derive(Clone, Debug)]
pub struct PageMeta {
    /// BCP 47 tag for `<html lang>`.
    pub lang: &'static str,
    /// The page's own name, never the app's: the shell adds it
    /// ([`full_title`]). The tagline for the home page (`TAGLINE`).
    pub title: String,
    pub description: String,
    /// A `<meta name="robots">` value: `Some("noindex")` for pages that have
    /// no business in search results (the not-found page, the error page).
    /// `None` renders no tag: index and follow.
    pub robots: Option<&'static str>,
    /// The path of the page's one address for search engines and link
    /// previews; the shell makes it absolute (`server.host` first). An
    /// indexable page names its own, so a query (`?utm_source=…`) never
    /// makes a second; a page reached at several addresses (a list sorted
    /// or filtered, say) names the plain one. `None`: no
    /// `<link rel="canonical">`, and the preview's `og:url` is the address
    /// asked for, its query left out.
    pub canonical: Option<String>,
    /// The page's structured data, a JSON-LD block in the head (Google's
    /// structured data intro), made by [`json_ld`] alone: the home page's
    /// `WebSite` (controllers/home.rs). `None` renders none.
    pub structured: Option<JsonLd>,
    /// A page only a signed-in person sees, which knows it: `/account`.
    /// The header's sign-in link is left out
    /// there; every other page links it, whoever asks (a page that may be
    /// cached can't know).
    pub signed_in: bool,
}

/// A JSON-LD block's text, safe inside `<script>`, made by [`json_ld`]
/// alone (its field private), so no page puts raw text in the head's block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonLd(String);

impl JsonLd {
    /// The text the shell writes into the block.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// `value` as a JSON-LD block's text: every `<`, `>` and `&` as JSON's own
/// escape, so no value can end the block (`</script>`), and it reads the same.
#[must_use]
pub fn json_ld(value: &serde_json::Value) -> JsonLd {
    JsonLd(
        value
            .to_string()
            .replace('<', "\\u003c")
            .replace('>', "\\u003e")
            .replace('&', "\\u0026"),
    )
}

impl PageMeta {
    /// The same page refused a form: its title starts with "Error: ", the
    /// first thing a screen reader says after the answer. The one place a
    /// title says so.
    #[must_use]
    pub fn refused(mut self) -> Self {
        self.title = format!("Error: {}", self.title);
        self
    }
}

/// The phone app's word for the system's Bold text being on, at the end of
/// its user agent (Android's `MainActivity`, `BOLD_TEXT_AGENT`): a page
/// asked with it is drawn with `data-bold-text` on `<html>`, its text a
/// step bolder (style/tailwind.css), and the app marks the open page itself
/// when the setting changes. As an islands app on this stack.
pub const BOLD_TEXT_AGENT: &str = " app-bold-text";

/// The phone apps' word in their webview's user agent (Android's
/// `MainActivity`, the iOS app's `AppMarkPlugin.swift`): a page asked with
/// it gets `data-app` on `<html>` ("android" or empty, style/tailwind.css)
/// and the apps' viewport, no pinch; no browser carries it. A space before
/// it, so no other word that ends in it counts.
pub const APP_AGENT: &str = " oxisle-app";
const VIEWPORT: &str = "width=device-width, initial-scale=1, viewport-fit=cover";
const APP_VIEWPORT: &str =
    "width=device-width, initial-scale=1, maximum-scale=1, user-scalable=no, viewport-fit=cover";

/// Who asked, by the user agent (`render::asker`): a phone app's
/// `data-app` ([`APP_AGENT`]), and Bold text on ([`BOLD_TEXT_AGENT`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asker {
    pub app: Option<&'static str>,
    pub bold_text: bool,
}

/// The site's language, a BCP 47 tag: every page's `<html lang>`, the
/// mails', the 429 page's and the web manifest's. The start page built
/// into the app (`src-tauri/offline/index.html`) writes it once more.
pub const LANG: &str = "en";

/// The language of the link previews (`og:locale`), the same as
/// [`LANG`], written the way Open Graph asks (`language_TERRITORY`).
pub const OG_LOCALE: &str = "en_US";

/// The picture a link preview shows (`og:image`): 1200×630, a constant
/// from `paths::assets` once the file is in `public/`. `None` in the
/// template, so a preview is the small card without one.
/// TODO: the app's own picture, as `public/img/og.png`.
pub const OG_IMAGE: Option<&str> = None;

/// Where a page is served: the public origin (`server.host`) and the
/// path asked for, without its query (a mail link's token stays out of
/// every preview). Link previews and the canonical address are absolute.
#[derive(Clone, Debug)]
pub struct Address {
    pub host: String,
    pub path: String,
}

impl Address {
    /// `path` on this site, absolute.
    #[must_use]
    pub fn absolute(&self, path: &str) -> String {
        absolute(&self.host, path)
    }
}

/// `path` on the site whose public origin is `host` (`server.host`),
/// absolute: the one way a page, `/sitemap.xml`, `/robots.txt` and
/// `/llms.txt` write an address.
#[must_use]
pub fn absolute(host: &str, path: &str) -> String {
    format!("{}{path}", host.trim_end_matches('/'))
}

/// A link preview's `<meta property=…>`: Open Graph names its tags with
/// `property`, which Leptos's `<meta>` has no attribute for.
#[component]
fn OgMeta(property: &'static str, #[prop(into)] content: String) -> impl IntoView {
    leptos::html::meta()
        .attr("property", property)
        .attr("content", content)
}

/// Marks the `<head>` tags a move replaces ([`page_address`]).
const PAGE_HEAD: &str = "data-page-head";

/// The page's own address in the `<head>`, the one writer of both tags: its
/// canonical where it names one, and `og:url`, the canonical or else the
/// path without its query (a token never in it), each marked
/// [`PAGE_HEAD`]. What a phone's Share sends, so a move carries them
/// ([`moved_head`]).
fn page_address(address: &Address, canonical: Option<&str>) -> impl IntoView + use<> {
    let canonical = canonical.map(|path| address.absolute(path));
    let og_url = canonical
        .clone()
        .unwrap_or_else(|| address.absolute(&address.path));
    let og_url = leptos::html::meta()
        .attr("property", "og:url")
        .attr("content", og_url)
        .attr(PAGE_HEAD, "");
    // Either, never an `Option`, whose `None` leaves a marker (`<!>`) that
    // a move would add to the head each time.
    match canonical {
        Some(href) => Either::Left((
            leptos::html::link()
                .attr("rel", "canonical")
                .attr("href", href)
                .attr(PAGE_HEAD, ""),
            og_url,
        )),
        None => Either::Right(og_url),
    }
}

/// For a page htmx swaps in, which keeps only its `<title>` (htmx 4.0.1):
/// two htmx partials, read from the whole answer, a restore by Back or
/// Forward too, that take the first page's [`PAGE_HEAD`] tags out of the
/// `<head>` and put the new page's in, htmx's own way, no script of ours
/// (`template[hx]` partials, htmx 4). A page loaded whole leaves them
/// unread. An islands app on this stack does the same.
fn moved_head(address: &Address, canonical: Option<&str>) -> impl IntoView + use<> {
    // Built by hand: `view!` takes no attribute named `hx`.
    let partial = |target: String, swap: &'static str| {
        leptos::html::template()
            .attr("hx", "")
            .attr("type", "partial")
            .attr("hx-target", target)
            .attr("hx-swap", swap)
    };
    view! {
        {partial(format!("head [{PAGE_HEAD}]"), "delete")}
        {partial("head".into(), "beforeend").child(page_address(address, canonical))}
    }
}

/// Wraps `page` in the full document. `options` comes from
/// `[package.metadata.leptos]` (or the env vars cargo-leptos sets) and
/// tells the hydration scripts where the bundle lives. `assets` was resolved
/// at boot (`src/assets.rs`): the stylesheet's address, hashed in a release
/// build, and the build's name. `address` is where the page is served, for
/// the link previews. `fetched`: the answer to a GET, which htmx may swap in
/// as a move, so it carries its head's address for htmx ([`moved_head`]); a
/// post's answer stays at the address the browser is at, so it carries none.
/// `asker`: a browser, or a phone app and its Bold text ([`Asker`]).
pub fn shell(
    options: LeptosOptions,
    assets: Assets,
    address: Address,
    meta: PageMeta,
    fetched: bool,
    asker: Asker,
    page: impl IntoView,
) -> impl IntoView {
    let Asker { app, bold_text } = asker;
    // Rendered per request on the server, so the footer never goes stale.
    // UTC rather than the server's local zone: deterministic wherever it runs.
    let year = chrono::Utc::now().year();
    let title = full_title(&meta.title);
    let description = Some(meta.description).filter(|text| !text.is_empty());
    let page_head = page_address(&address, meta.canonical.as_deref());
    let moved = fetched.then(|| moved_head(&address, meta.canonical.as_deref()));
    let signed_in = meta.signed_in;
    let og_image = OG_IMAGE.map(|path| address.absolute(path));

    view! {
        <!DOCTYPE html>
        <html lang=meta.lang data-app=app data-bold-text=bold_text.then_some("")>
            <head>
                <meta charset="utf-8"/>
                // `viewport-fit=cover`: the page reaches the glass, its
                // background to every edge of a phone on its side and of the
                // home-screen app, while the content keeps clear of the
                // camera, the rounded corners and the app's status bar by
                // the safe-area insets (`COLUMN`, the skip link, the
                // header's top; style/tailwind.css).
                // No pinch in the phone apps, whose text follows the phone's
                // size (style/tailwind.css); a browser keeps it (WCAG 1.4.4).
                <meta name="viewport" content=if app.is_some() { APP_VIEWPORT } else { VIEWPORT }/>
                // The title as the element's own escaped text, never a child
                // view: a title holds characters alone, so the marker a dev
                // build's erased view leaves after its content (`<!>`)
                // showed in every tab, and htmx copies it on every swap.
                <title inner_html=escaped(&title)></title>
                {description.clone().map(|content| view! { <meta name="description" content=content/> })}
                {meta.robots.map(|content| view! { <meta name="robots" content=content/> })}
                {page_head}
                // A data block no browser runs, so the CSP's script rule
                // never applies to it; its text made safe by `json_ld`.
                {meta.structured.map(|json| view! {
                    <script r#type="application/ld+json" inner_html=json.0></script>
                })}
                // The link preview a chat or a social site draws (Open
                // Graph; X reads the same tags, `twitter:card` its own):
                // the title, the description, the address (`og:url`, with
                // the canonical above) and, once the app has one, the
                // picture (`OG_IMAGE`), the large card then; the small card
                // without it.
                <OgMeta property="og:type" content="website"/>
                <OgMeta property="og:site_name" content=APP_NAME/>
                <OgMeta property="og:locale" content=OG_LOCALE/>
                <OgMeta property="og:title" content=title/>
                {description.map(|content| view! { <OgMeta property="og:description" content/> })}
                {og_image.clone().map(|image| view! {
                    <OgMeta property="og:image" content=image/>
                    <OgMeta property="og:image:width" content="1200"/>
                    <OgMeta property="og:image:height" content="630"/>
                    <OgMeta property="og:image:alt" content=APP_NAME/>
                })}
                <meta
                    name="twitter:card"
                    content=if og_image.is_some() { "summary_large_image" } else { "summary" }
                />

                // Icons live in public/favicon, which cargo-leptos copies to
                // target/site/favicon. Browsers also probe /favicon.ico on
                // their own, so that one is linked explicitly. Each address
                // carries `?v=<hash>` of its file (src/paths.rs, build.rs),
                // so a changed icon gets past the year-long cache.
                <link rel="icon" href=paths::FAVICON sizes="any"/>
                <link rel="icon" r#type="image/png" sizes="32x32" href=paths::FAVICON_32/>
                <link rel="icon" r#type="image/png" sizes="16x16" href=paths::FAVICON_16/>
                // The 192px one for search results, which want an icon
                // larger than 48px (Google's favicon guide).
                <link rel="icon" r#type="image/png" sizes="192x192" href=paths::assets::favicon::ANDROID_CHROME_192X192_PNG/>
                <link rel="apple-touch-icon" sizes="180x180" href=paths::APPLE_TOUCH_ICON/>
                // `use-credentials`: a browser fetches the manifest without
                // cookies unless its link asks for them. Behind a Cloudflare
                // challenge (staging) that cookie-less fetch gets the
                // challenge page instead, which Chrome reports as a manifest
                // syntax error. Seen on another site's staging, same setup
                // as ours.
                <link rel="manifest" href=paths::MANIFEST crossorigin="use-credentials"/>
                // Tints the browser's own bars (Safari, Chrome on Android)
                // in the page's surface colour (SURFACE_HEX), so the bars
                // blend with the page; the manifest keeps the primary colour
                // as theme_color for the installed app. `type` is a Rust
                // keyword, hence `r#type` on the icon links above.
                <meta name="theme-color" content=SURFACE_HEX/>
                // Home-screen install, full-screen launch: the manifest's
                // `display: standalone` (Android, and iOS since 11.3) and
                // Chrome's current tag. Apple's `apple-mobile-web-app-capable`
                // is left out: Chrome reports it as deprecated, and iOS needs
                // it only for startup images, which this template does not
                // have. The label under the icon on an iPhone is the Apple
                // tag below, the short name, as the manifest's `short_name`
                // Android reads: a full name is cut there (an islands app on
                // this stack, 2026-11-03).
                <meta name="mobile-web-app-capable" content="yes"/>
                <meta name="apple-mobile-web-app-title" content=SHORT_NAME/>
                // Which side of a turned phone keeps its inset, marked on
                // <html> before the stylesheet draws anything, so nothing
                // moves on load: no `defer` (public/js/safe-area.js).
                <script src=js::SAFE_AREA_JS></script>
                <link rel="stylesheet" href=assets.stylesheet/>
                // The build this page loaded, which a move's answer is
                // compared with (`X-Build`, the `Navigation` island):
                // another after a deploy, and the move is a full load.
                <meta name=BUILD_META content=assets.build/>
                // Live reload while `cargo leptos watch` runs; renders
                // nothing in production.
                <AutoReload options=options.clone()/>
                <Scripts/>
                // Loads the WASM bundle and calls our `hydrate()`, which
                // wakes up only the `#[island]` components on the page.
                <HydrationScripts options islands=true/>
            </head>
            // Back and Forward's request comes from <body>, which htmx marks
            // no request on: the loading bar named its indicator, it shows
            // then too (style/tailwind.css). Not inherited, so the body's
            // own requests alone.
            <body class=BODY hx-indicator=format!("#{PAGE_LOADING}")>
                // What a move needs beyond htmx, for the whole visit: outside
                // the region, so a move never replaces it (src/islands.rs).
                // First in the body: Leptos wakes islands in the page's
                // order, waiting on each lazy one's chunk, so one in the
                // region would hold it back. It draws nothing.
                <Navigation/>
                // First focusable element: keyboard and screen-reader users
                // jump past the navigation. Invisible until it has focus.
                <a
                    href="#content"
                    class="sr-only focus:not-sr-only focus:absolute focus:left-[max(1rem,var(--safe-area-left))] focus:top-[calc(1rem+var(--safe-area-top))] focus:z-20 focus:rounded-md focus:bg-primary focus:px-4 focus:py-2 focus:text-on-primary"
                >
                    "Skip to content"
                </a>
                // The landmarks live here, once. Pages supply only what goes
                // inside <main>. All three share the prose column for now;
                // header and footer can take a wider frame later.
                //
                // The page's region: what a move replaces, and where Back
                // and Forward put the earlier page (`hx-history-elt`). Out of
                // the layout (`contents`), so the body still lays out the
                // header, `<main>` and the footer. `<main>` takes the focus
                // after a move (`Navigation`), out of the Tab order. An Alpine
                // root of its own (`x-data`): Alpine cleans up only the trees
                // it marked at its start, so the first page's region, and an
                // `x-on:…window` listener in it, is let go as it leaves.
                <div id=PAGE_REGION class="contents" hx-history-elt="" x-data="" {..region_attributes()}>
                    // Below a status bar lying over the page, the app's
                    // webview on a phone (`--safe-area-top`). The sign-in
                    // linked from every page, so a crawler reaches it from
                    // the home page (Google's link guide), but a page that
                    // knows its visitor is signed in (`signed_in`).
                    <header class=format!("{COLUMN} flex items-center justify-between gap-4 pt-[calc(1.5rem+var(--safe-area-top))] pb-6")>
                        <a href="/" class="inline-flex min-h-11 items-center font-semibold">
                            {APP_NAME}
                        </a>
                        {(!signed_in).then(|| view! {
                            <a href=login::PATH class="inline-flex min-h-11 shrink-0 items-center whitespace-nowrap">
                                {pages::SIGN_IN}
                            </a>
                        })}
                    </header>
                    <main id="content" tabindex="-1" class=format!("{COLUMN} py-16 outline-hidden")>
                        {page}
                    </main>
                    <footer class=format!("{COLUMN} py-6 text-sm text-ink-muted")>
                        {format!("© {year} {APP_NAME}")}
                    </footer>
                </div>
                // The new page's title, read out after a move in place, which
                // a screen reader doesn't announce as a page load.
                <p id=PAGE_ANNOUNCE role="status" class="sr-only"></p>
                // A move that never loaded, said in the refusal's look and
                // read out (`Navigation`); the region stays as it was. Under
                // the header (its 1.5rem, a 2.75rem link and 1.5rem below,
                // below the status bar's inset), so it covers none of its
                // links; taps go through it to whatever a scroll put there.
                // Holds while the header is one line of 2.75rem links: a
                // change of the header's padding moves this `top` with it.
                <p
                    id=PAGE_NOT_LOADED
                    hidden=true
                    class=format!("{PROBLEM} pointer-events-none fixed inset-x-0 top-[calc(5.75rem+var(--safe-area-top))] z-10 mx-auto w-max max-w-[calc(100%-2rem)] rounded-md bg-surface px-3 py-2 shadow-md")
                >
                    {PAGE_NOT_LOADED_SAYS}
                </p>
                // The bar while a move waits, drawn by the stylesheet alone.
                <div id=PAGE_LOADING></div>
                // The head's address for a move (`moved_head`).
                {moved}
            </body>
        </html>
    }
}

/// A page that only tells the visitor something: its heading, one line
/// under it and the way home. The not-found page, every error page, the
/// 429 page and the reset link's answers.
#[component]
pub fn Notice(heading: &'static str, #[prop(into)] lead: String) -> impl IntoView {
    view! {
        <h1 class=TITLE>{heading}</h1>
        <p class=LEAD>{lead}</p>
        <p class="mt-8">
            <a href="/" class=LINK>
                "Back to the home page"
            </a>
        </p>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_is_the_pages_name_then_the_apps() {
        assert_eq!(full_title("Reset"), format!("Reset | {APP_NAME}"));
    }

    #[test]
    fn a_refused_forms_title_starts_with_error() {
        let meta = PageMeta {
            lang: LANG,
            title: "Reset".into(),
            description: String::new(),
            robots: None,
            canonical: None,
            structured: None,
            signed_in: false,
        };
        assert_eq!(
            full_title(&meta.refused().title),
            format!("Error: Reset | {APP_NAME}")
        );
    }

    #[test]
    fn a_json_ld_block_cannot_be_ended_by_its_words() {
        let block = json_ld(&serde_json::json!({ "name": "</script><b>A & B</b>" }));
        let text = block.as_str();
        assert!(
            !text.contains('<') && !text.contains('>') && !text.contains('&'),
            "{text}"
        );
        let back: serde_json::Value = serde_json::from_str(text).expect("still JSON");
        assert_eq!(back["name"], "</script><b>A & B</b>");
    }

    #[test]
    fn a_title_shows_exactly_as_written() {
        assert_eq!(escaped("Reset · App"), "Reset · App");
        assert_eq!(
            escaped("A & B </title><script>x</script>"),
            "A &amp; B &lt;/title&gt;&lt;script&gt;x&lt;/script&gt;"
        );
    }

    #[test]
    fn seconds_take_the_right_number() {
        assert_eq!(seconds(1), "1 second");
        assert_eq!(seconds(2), "2 seconds");
        assert_eq!(seconds(21), "21 seconds");
    }
}
