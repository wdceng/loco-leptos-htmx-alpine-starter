//! The iOS app's own tests, the iOS app lanes' alone (`e2e/run.sh app-ios-27`,
//! then `app-ipad-27`, the same app on an iPad): what the app does that no
//! browser lane sees, its start page handing over to the site and its
//! "Try again", another site's link and a new tab's leaving the app while
//! the app stays on its page, and a scheme the app hands to nobody
//! (src-tauri/src/lib.rs, `destination`). Each session starts the app
//! afresh, one of them with the lane's site paused, the page in its
//! webview; the system's side through Appium (e2e/src/device_ios.rs).
//! Skipped in every other lane. As an islands app on this stack tests its
//! own.

use std::time::Duration;

use app_e2e::{Browser, app_package, app_started, browse_app, browse_app_offline};

/// The app started over the last green build and fresh before the tests
/// (`e2e/run.sh`): no crash on either path, an update or a first launch.
#[test]
fn the_app_starts_over_its_last_build_and_fresh() {
    if let Err(said) = app_started() {
        panic!("{said}");
    }
}

/// Safari's bundle id, the app another site's link goes to.
const SAFARI: &str = "com.apple.mobilesafari";

/// The app opened from the home screen: its start page, then the site's
/// home page within half a minute, in the app (Tauri's `isTauri` on every page
/// it shows); on the iPhone's lane an iPhone's agent too. The iPad's agent
/// may be a desktop's, so its lane checks no agent.
#[tokio::test]
async fn the_app_opens_the_site_from_its_start_page() {
    browse_app(|page| async move {
        page.app_arrives("/").await?;
        let inside = page.eval("return window.isTauri === true").await?;
        assert_eq!(inside, true, "the site inside the app's webview");
        let mark = page
            .eval("return document.documentElement.dataset.app ?? null")
            .await?;
        assert_eq!(mark, "", "the page drawn as the iOS app's (`data-app`)");
        if page.browser == Browser::IphoneApp {
            let agent = page.text("return navigator.userAgent").await?;
            assert!(agent.contains("iPhone"), "an iPhone's agent: {agent}");
        }
        Ok(())
    })
    .await;
}

/// Opened with the site down, the start page says so, and goes on to the
/// site once it answers again (src-tauri/offline/index.html): the app
/// started with the lane's site paused, as the Simulator shares the Mac's
/// network and has no airplane mode of its own.
#[tokio::test]
async fn the_start_page_says_the_site_is_unreachable_and_goes_on_once_its_back() {
    browse_app_offline(|page| async move {
        page.until_within(
            "the start page saying the site isn't reachable",
            "const problem = document.getElementById('problem');
             return !!problem && !problem.hidden
                 && document.getElementById('problem-title').textContent === \"The site isn't reachable right now\"",
            Duration::from_secs(30),
        )
        .await?;
        page.app_online().await?;
        page.app_arrives("/").await
    })
    .await;
}

/// The start page's button opens the site once it is back
/// (`Page::app_start_page_tries_again_on_its_button`).
#[tokio::test]
async fn the_start_pages_button_tries_again() {
    browse_app_offline(|page| async move { page.app_start_page_tries_again_on_its_button().await })
        .await;
}

/// A new tab's link to another site opens another app, the app kept on its
/// page (`Page::app_hands_a_new_tab_to_the_phone`).
#[tokio::test]
async fn a_new_tabs_link_opens_another_app() {
    browse_app(|page| async move { page.app_hands_a_new_tab_to_the_phone().await }).await;
}

/// A scheme the app hands to nobody leaves the page where it was
/// (`Page::app_opens_no_other_scheme`).
#[tokio::test]
async fn no_other_scheme_opens() {
    browse_app(|page| async move { page.app_opens_no_other_scheme().await }).await;
}

/// Another site's link goes to Safari, and the app stays on its page: woken
/// from its icon, it shows the same document the link was on, never a new
/// start, which would show "/" too (src-tauri/src/lib.rs, `destination`).
/// The click is a script's, sent after the call has answered, as the
/// driver would wait on a load the app cancels.
#[tokio::test]
async fn another_sites_link_goes_to_safari_and_the_app_stays() {
    browse_app(|page| async move {
        page.app_arrives("/").await?;
        page.add_link("https://example.com/").await?;
        page.mark().await?;
        page.app_follows_out("document.getElementById('e2e-link').click()")
            .await?;
        page.until_on_top("Safari", |top| top == SAFARI, Duration::from_secs(15))
            .await?;
        page.app_back().await?;
        let app = app_package();
        page.until_on_top("the app", |top| top == app, Duration::from_secs(10))
            .await?;
        page.app_arrives("/").await?;
        assert!(
            page.in_place().await?,
            "the app still on the document the link was on, not started again"
        );
        Ok(())
    })
    .await;
}
