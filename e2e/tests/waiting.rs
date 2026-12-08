//! A move waiting and a move that never loaded (docs/architecture.md,
//! "Moves in place"): the loading bar shows 200ms into a move alone, Back's
//! too, grows towards four fifths of the screen and shows whole at once
//! under Reduce Motion (`#page-loading`, style/tailwind.css); a move the
//! network loses stays on the page and says so, read out, the next move or
//! a move's page hiding the line (`PAGE_NOT_LOADED`, src/islands.rs; shown
//! by src/islands/waiting.rs). The answers are held or failed in the page
//! itself ([`Page::answer_with`]), so every browser runs them. As an
//! islands app on this stack tests them.

use std::time::Duration;

use app_e2e::{
    HOME_LINK, NO_ANSWER_LOGGED, NOT_LOADED_SHOWN, Page, RESET, WebDriverResult, browse,
};
use serde_json::Value;

/// What a move that never loaded says (`PAGE_NOT_LOADED_SAYS`,
/// src/views/layout.rs).
const NOT_LOADED_SAYS: &str = "The page didn't load. Check your connection and try again.";

/// An [`Page::answer_with`] answer: the real one, three seconds late, so a
/// move is still waiting when the bar is read.
const HELD: &str = "await new Promise(done => setTimeout(done, 3000));
     return original(...args);";

/// The address an element with its own request asks for, answered in the
/// page alone ([`HELD_EMPTY`]), so no method the site refuses reaches it.
const OWN: &str = "/reset?token=e2e-own";

/// An [`Page::answer_with`] answer: nothing to swap, three seconds late.
const HELD_EMPTY: &str = "await new Promise(done => setTimeout(done, 3000));
     return new Response(null, { status: 204 });";

/// The page itself reads the loading bar 600ms after `sender` (a selector)
/// takes htmx's request class, past the bar's 200ms delay and its 150ms
/// fade, into `window.__e2eBar`: its opacity, its width, the screen's and
/// its transition's length. Read in the page, so a slow lane's own round
/// trips never move the moment.
async fn read_bar_when_sent(page: &Page, sender: &str) -> WebDriverResult<()> {
    let sent = format!("{sender}.htmx-request");
    page.eval(&format!(
        "window.__e2eBar = null;
         const bar = document.getElementById('page-loading');
         const watch = new MutationObserver(() => {{
             if (!document.querySelector({sent:?})) return;
             watch.disconnect();
             setTimeout(() => {{
                 const style = getComputedStyle(bar);
                 window.__e2eBar = {{ opacity: parseFloat(style.opacity),
                     width: Math.round(bar.getBoundingClientRect().width),
                     screen: document.documentElement.clientWidth,
                     duration: style.transitionDuration }};
             }}, 600);
         }});
         watch.observe(document.body, {{ attributes: true, attributeFilter: ['class'], subtree: true }});
         return true"
    ))
    .await
    .map(drop)
}

/// `pressed` pressed, `sender`'s answer held ([`HELD`]), the bar read while
/// it waits ([`read_bar_when_sent`]), then the answer let in.
async fn bar_while_held(page: &Page, sender: &str, pressed: &str) -> WebDriverResult<Value> {
    read_bar_when_sent(page, sender).await?;
    page.press(pressed).await?;
    page.until(
        "the bar read while the request waits",
        "return window.__e2eBar !== null",
    )
    .await?;
    let bar = page.eval("return window.__e2eBar").await?;
    page.settled().await?;
    Ok(bar)
}

/// The loading bar for a move alone: a link with its own GET (`hx-get`) or
/// another method's (`hx-delete`), and a form with its own post
/// (`hx-post`), wait with none; a link's move waiting shows it.
#[tokio::test]
async fn the_loading_bar_shows_for_a_move_alone() {
    browse(|page| async move {
        page.open("/").await?;
        page.answer_with(RESET, HELD).await?;
        page.answer_with(OWN, HELD_EMPTY).await?;
        page.eval(&format!(
            "for (const [id, method] of [['e2e-get', 'hx-get'], ['e2e-delete', 'hx-delete']]) {{
                 const a = document.createElement('a');
                 a.href = {OWN:?}; a.id = id; a.textContent = id;
                 a.setAttribute(method, {OWN:?}); a.setAttribute('hx-swap', 'none');
                 document.querySelector('main').append(a);
             }}
             const form = document.createElement('form');
             form.id = 'e2e-post';
             form.setAttribute('hx-post', {OWN:?}); form.setAttribute('hx-swap', 'none');
             const send = document.createElement('button');
             send.type = 'submit'; send.textContent = 'e2e';
             form.append(send);
             document.querySelector('main').append(form)"
        ))
        .await?;
        for (what, sender, pressed) in [
            ("a link with its own GET", "#e2e-get", "#e2e-get"),
            ("a link with another method", "#e2e-delete", "#e2e-delete"),
            ("a form with its own post", "#e2e-post", "#e2e-post button"),
        ] {
            let own = bar_while_held(&page, sender, pressed).await?;
            assert_eq!(own["opacity"], 0.0, "{what}: {own}");
        }
        page.add_link(RESET).await?;
        let moved = bar_while_held(&page, "#e2e-link", "#e2e-link").await?;
        assert_eq!(moved["opacity"], 1.0, "a move: {moved}");
        Ok(())
    })
    .await;
}

/// Back's request shows the bar too: htmx sends it from `<body>`, which
/// names the bar its indicator, so the bar takes the request class itself
/// (src/views/layout.rs). Back's answer held, the bar read while it waits.
#[tokio::test]
async fn the_loading_bar_shows_for_back() {
    browse(|page| async move {
        page.open("/").await?;
        page.add_link(RESET).await?;
        page.move_to("#e2e-link", RESET).await?;
        page.answer_with("/", HELD).await?;
        read_bar_when_sent(&page, "#page-loading").await?;
        page.eval("history.back()").await?;
        page.until(
            "the bar read while Back's answer waits",
            "return window.__e2eBar !== null",
        )
        .await?;
        let back = page.eval("return window.__e2eBar").await?;
        page.until(
            "the home page back",
            "return location.pathname === '/' && !document.querySelector('form[action=\"/reset\"]')",
        )
        .await?;
        page.settled().await?;
        assert_eq!(back["opacity"], 1.0, "Back waiting: {back}");
        Ok(())
    })
    .await;
}

/// The loading bar waits 200ms before it shows, so a fast move shows none,
/// and grows towards four fifths of the screen over 4 s: from the moment a
/// move's request is on its way the page samples the bar every frame for
/// 150ms, its opacity 0 throughout, and 600ms in, its width some of the
/// way and short of four fifths.
#[tokio::test]
async fn the_loading_bar_waits_200ms_and_grows_over_seconds() {
    browse(|page| async move {
        page.open("/").await?;
        page.answer_with(RESET, HELD).await?;
        page.add_link(RESET).await?;
        page.eval(
            "window.__e2eBar = { early: [], late: null };
             const bar = document.getElementById('page-loading');
             const watch = new MutationObserver(() => {
                 if (!document.querySelector('#e2e-link.htmx-request')) return;
                 watch.disconnect();
                 const started = performance.now();
                 const frame = () => {
                     window.__e2eBar.early.push(parseFloat(getComputedStyle(bar).opacity));
                     if (performance.now() - started < 150) requestAnimationFrame(frame);
                 };
                 frame();
                 setTimeout(() => {
                     window.__e2eBar.late = { width: bar.getBoundingClientRect().width,
                         screen: document.documentElement.clientWidth };
                 }, 600);
             });
             watch.observe(document.body, { attributes: true, attributeFilter: ['class'], subtree: true });
             return true",
        )
        .await?;
        page.press("#e2e-link").await?;
        page.until(
            "the bar read 600ms in",
            "return window.__e2eBar.late !== null",
        )
        .await?;
        let seen = page.eval("return window.__e2eBar").await?;
        page.settled().await?;
        let early = seen["early"].as_array().cloned().unwrap_or_default();
        assert!(
            !early.is_empty() && early.iter().all(|opacity| opacity.as_f64() == Some(0.0)),
            "no bar in the first 150ms: {seen}"
        );
        let width = seen["late"]["width"].as_f64().unwrap_or_default();
        let screen = seen["late"]["screen"].as_f64().unwrap_or_default();
        assert!(
            width > 0.0 && width < screen * 0.8 - 2.0,
            "growing, short of four fifths 600ms in: {seen}"
        );
        Ok(())
    })
    .await;
}

/// Under Reduce Motion the bar still says a move waits, whole at once: no
/// fade, no growing (style/tailwind.css). The setting DevTools' own, so
/// Chrome and Edge alone.
#[tokio::test]
async fn under_reduce_motion_the_loading_bar_shows_whole_at_once() {
    browse(|page| async move {
        if !page.browser.has_devtools() {
            page.skip("no emulated Reduce Motion");
            return Ok(());
        }
        page.emulate("prefers-reduced-motion", "reduce").await?;
        page.open("/").await?;
        page.answer_with(RESET, HELD).await?;
        page.add_link(RESET).await?;
        let moved = bar_while_held(&page, "#e2e-link", "#e2e-link").await?;
        let width = moved["width"].as_i64().unwrap_or_default();
        let screen = moved["screen"].as_i64().unwrap_or_default();
        assert_eq!(moved["opacity"], 1.0, "the bar shown: {moved}");
        assert_eq!(moved["duration"], "0s", "no fade, no growing: {moved}");
        assert!(
            (width - screen * 4 / 5).abs() <= 1,
            "the bar at its full four fifths at once: {moved}"
        );
        Ok(())
    })
    .await;
}

/// A GET form to [`RESET`] put in `<main>` as `#e2e-form`, its button the
/// press: boosted as the page's own forms are (public/js/htmx-islands.js).
const GET_FORM: &str = "const form = document.createElement('form');
     form.action = '/reset'; form.method = 'get'; form.id = 'e2e-form';
     const token = document.createElement('input');
     token.type = 'hidden'; token.name = 'token'; token.value = 'e2e';
     const send = document.createElement('button');
     send.type = 'submit'; send.textContent = 'e2e';
     form.append(token, send);
     document.querySelector('main').append(form)";

/// A move the network loses stays on the page and says so, a link's and a
/// GET form's: the page and its address as they were, the line on the
/// screen and its words read out; the next move hides it (`waiting`,
/// src/islands/waiting.rs).
#[tokio::test]
async fn a_move_the_network_loses_says_so() {
    browse(|page| async move {
        page.allow_logged(NO_ANSWER_LOGGED);
        for (what, sender, pressed) in [
            ("a link", "e2e-link", "#e2e-link"),
            ("a GET form", "e2e-form", "#e2e-form button"),
        ] {
            page.open("/").await?;
            page.mark().await?;
            assert_eq!(
                page.eval(&format!("return {NOT_LOADED_SHOWN}")).await?,
                Value::Bool(false),
                "{what}: no line before a move fails"
            );
            page.answer_with(RESET, "throw new TypeError('Failed to fetch');")
                .await?;
            if sender == "e2e-form" {
                page.eval(GET_FORM).await?;
            } else {
                page.add_link(RESET).await?;
            }
            page.press(pressed).await?;
            page.until(
                &format!("{what}: the line saying the page didn't load, read out"),
                &format!(
                    "return {NOT_LOADED_SHOWN}
                         && document.getElementById('page-announce').textContent === {NOT_LOADED_SAYS:?}"
                ),
            )
            .await?;
            page.settled().await?;
            assert!(page.in_place().await?, "{what}: the page left as it was");
            assert_eq!(page.path().await?, "/", "{what}: the address unchanged");
            assert_eq!(
                page.eval(&format!("return !!document.getElementById({sender:?})"))
                    .await?,
                Value::Bool(true),
                "{what}: the page's region as it was"
            );
            page.press(HOME_LINK).await?;
            page.until(
                &format!("{what}: the line gone with the next move"),
                &format!("return !({NOT_LOADED_SHOWN})"),
            )
            .await?;
            page.settled().await?;
            assert!(page.in_place().await?, "{what}: the next move in place");
        }
        Ok(())
    })
    .await;
}

/// The lost link pressed, then the other once the lost one's request is on
/// its way: two quick taps on Android lost one click (a probe, 2026-12-08).
async fn press_both(page: &Page) -> WebDriverResult<()> {
    page.press("#e2e-lost").await?;
    page.until(
        "the lost link's request on its way",
        "return window.__e2eAsked === true",
    )
    .await?;
    page.press("#e2e-link").await
}

/// Two links' moves on their way at once, the first lost and the second's
/// page arriving at once after, within the line's wait: the line never
/// shows, its wait called off by the page's arrival (`not_loaded`,
/// src/islands/waiting.rs).
#[tokio::test]
async fn a_lost_moves_line_never_shows_when_another_moves_page_arrives_first() {
    browse(|page| async move {
        page.allow_logged(NO_ANSWER_LOGGED);
        page.open("/").await?;
        page.mark().await?;
        page.eval(&format!(
            "window.__e2eSecond = false;
             window.__e2eLost = false;
             addEventListener('htmx:before:request', event => {{
                 if (event.detail?.ctx?.sourceElement?.id === 'e2e-link') window.__e2eSecond = true;
             }});
             addEventListener('htmx:error', () => {{ window.__e2eLost = true; }});
             const a = document.createElement('a');
             a.href = {LOST:?}; a.id = 'e2e-lost'; a.textContent = 'e2e lost';
             document.querySelector('main').append(a)"
        ))
        .await?;
        page.answer_with(
            LOST,
            "window.__e2eAsked = true;
             await new Promise(done => {
                 const wait = () => window.__e2eSecond ? done() : setTimeout(wait, 20);
                 wait();
             });
             throw new TypeError('Failed to fetch');",
        )
        .await?;
        page.answer_with(
            RESET,
            "await new Promise(done => {
                 const started = Date.now();
                 const wait = () => window.__e2eLost || Date.now() - started > 10000
                     ? done() : setTimeout(wait, 5);
                 wait();
             });
             return original(...args);",
        )
        .await?;
        page.add_link(RESET).await?;
        page.eval(&format!(
            "window.__e2eLineSeen = false;
             new MutationObserver(() => {{ if ({NOT_LOADED_SHOWN}) window.__e2eLineSeen = true; }})
                 .observe(document.getElementById('page-not-loaded'), {{ attributes: true }});"
        ))
        .await?;
        press_both(&page).await?;
        page.until(
            "the second move's page in place",
            &format!("return location.pathname + location.search === {RESET:?}"),
        )
        .await?;
        page.settled().await?;
        // Past the line's wait: nothing comes after the page's arrival.
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(page.in_place().await?, "the second move in place");
        assert_eq!(
            page.eval("return window.__e2eLost").await?,
            Value::Bool(true),
            "the first move lost"
        );
        assert_eq!(
            page.eval("return window.__e2eLineSeen").await?,
            Value::Bool(false),
            "no line at any moment"
        );
        Ok(())
    })
    .await;
}

/// Two links' moves on their way at once, as htmx queues by the element:
/// the first lost while the second waits shows the line, and the second's
/// page arriving hides it, never left over a page that did load
/// (`waiting::arrived`, src/islands/waiting.rs). The first fails once the
/// second has started; the second answers once the line is up.
#[tokio::test]
async fn a_lost_moves_line_goes_when_another_moves_page_arrives() {
    browse(|page| async move {
        page.allow_logged(NO_ANSWER_LOGGED);
        page.open("/").await?;
        page.mark().await?;
        page.eval(&format!(
            "window.__e2eSecond = false;
             addEventListener('htmx:before:request', event => {{
                 if (event.detail?.ctx?.sourceElement?.id === 'e2e-link') window.__e2eSecond = true;
             }});
             const a = document.createElement('a');
             a.href = {LOST:?}; a.id = 'e2e-lost'; a.textContent = 'e2e lost';
             document.querySelector('main').append(a)"
        ))
        .await?;
        page.answer_with(
            LOST,
            "window.__e2eAsked = true;
             await new Promise(done => {
                 const wait = () => window.__e2eSecond ? done() : setTimeout(wait, 20);
                 wait();
             });
             throw new TypeError('Failed to fetch');",
        )
        .await?;
        page.answer_with(
            RESET,
            &format!(
                "await new Promise(done => {{
                     const started = Date.now();
                     const wait = () => ({NOT_LOADED_SHOWN}) || Date.now() - started > 10000
                         ? done() : setTimeout(wait, 20);
                     wait();
                 }});
                 return original(...args);"
            ),
        )
        .await?;
        page.add_link(RESET).await?;
        // The line shows for the few milliseconds the second page takes once
        // let through, shorter than a poll: the page itself marks it shown.
        page.eval(&format!(
            "window.__e2eLineSeen = false;
             new MutationObserver(() => {{ if ({NOT_LOADED_SHOWN}) window.__e2eLineSeen = true; }})
                 .observe(document.getElementById('page-not-loaded'), {{ attributes: true }});"
        ))
        .await?;
        press_both(&page).await?;
        page.until(
            "the first move's line, the second on its way",
            "return window.__e2eLineSeen",
        )
        .await?;
        page.until(
            "the second move's page in place",
            &format!("return location.pathname + location.search === {RESET:?}"),
        )
        .await?;
        page.settled().await?;
        assert!(page.in_place().await?, "the second move in place");
        assert_eq!(
            page.eval(&format!("return {NOT_LOADED_SHOWN}")).await?,
            Value::Bool(false),
            "no line over the page that arrived"
        );
        Ok(())
    })
    .await;
}

/// The first of two moves, the one the network loses
/// ([`a_lost_moves_line_goes_when_another_moves_page_arrives`]).
const LOST: &str = "/reset?token=e2e-lost";
