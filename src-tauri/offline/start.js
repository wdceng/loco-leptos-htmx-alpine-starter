// The start page's script (index.html beside it, which loads it last): the
// site opened once its /up answers, else why not and a retry. A file of its
// own so `npm run lint` checks it, ESLint and its types alike, and the JS
// unit tests run it (tests/js/start.test.mjs). It runs only here, in the
// app, never on the site, whose own are the two helpers in public/js/.

// The site this app opens. Its address lives here alone, and in the
// `connect-src` of tauri.conf.json.
const SITE = "https://example.com";
// The site's own answer that it is up: exactly `ok`, and readable from this
// page, which is not the site's origin (the route allows any origin).
const UP = SITE + "/up";
// How long one check may take, and the wait before the next one.
const TIMEOUT_MS = 5000;
const RETRY_MS = 5000;
// How long the hand-over to the site may take before the page, still
// here, says the site isn't reachable: past a slow load.
const HANDOVER_MS = 30000;
// The phone apps' word in the user agent, the site's `APP_AGENT`
// (src/views/layout.rs; tests/one_job.rs holds the copies the same), and
// how long the hand-over waits for it, a look at a time.
const APP_AGENT = " oxisle-app";
const NAMED_WITHIN_MS = 1000;
const NAMED_LOOK_MS = 50;

// The word in the user agent before the site is opened: the iOS app's
// comes a moment after this page starts (AppMarkPlugin.swift reads the
// webview's own and adds it), Android's is there at once. On a phone or a
// tablet alone (its user agent names Android, an iPhone or an iPad, or a
// Mac with touch points, an iPad asking for the desktop site), a second at
// most: a desktop app has none, a touch screen PC included, and a phone
// whose word never comes still opens the site.
async function named() {
  const agent = navigator.userAgent;
  const phone =
    /Android|iPhone|iPad/.test(agent) ||
    (agent.includes("Macintosh") && navigator.maxTouchPoints > 0);
  if (!phone) return;
  for (let waited = 0; waited < NAMED_WITHIN_MS; waited += NAMED_LOOK_MS) {
    if (navigator.userAgent.includes(APP_AGENT)) return;
    await new Promise((done) => setTimeout(done, NAMED_LOOK_MS));
  }
}

// Why the site does not open: no network at all, or a network but no site
// (the server down, or an error page from what stands in front of it,
// Cloudflare or Caddy).
const MESSAGES = {
  offline: [
    "No internet connection",
    "Check your connection. The app will try again by itself.",
  ],
  unreachable: [
    "The site isn't reachable right now",
    "The server isn't answering. The app will try again by itself.",
  ],
};

// The page's own parts (index.html), there before this script runs.
/** @param {string} id */
const part = (id) => /** @type {HTMLElement} */ (document.getElementById(id));
const connecting = part("connecting");
const problem = part("problem");
const problemTitle = part("problem-title");
const problemText = part("problem-text");
const retry = part("retry");
let timer = 0;
let checking = false;
// Whether the focus was on "Try again" as a shown check hid it, so a
// failure puts it back there, not on the page's top.
let refocus = false;

// Only the site's own `ok` opens it; anything else, an error page included,
// counts as no answer. `quiet`: the automatic retries keep the message up
// rather than flashing "Connecting…" every few seconds. A click while a
// quiet check is on its way still shows "Connecting…", and that check's
// outcome takes it over.
/** @param {boolean} quiet */
async function check(quiet) {
  if (!quiet) {
    // A keyboard's focus on the button about to be hidden comes back to it
    // too, whatever started the check (the network's return).
    refocus = refocus || document.activeElement === retry;
    connecting.hidden = false;
    problem.hidden = true;
  }
  if (checking) return;
  checking = true;
  clearTimeout(timer);
  // A controller rather than `AbortSignal.timeout`, which WebKit got in
  // Safari 16: a Mac left on an older system would never connect.
  const abort = new AbortController();
  const stop = setTimeout(() => abort.abort(), TIMEOUT_MS);
  try {
    const res = await fetch(UP, {
      mode: "cors",
      cache: "no-store",
      signal: abort.signal,
    });
    if (!res.ok || (await res.text()).trim() !== "ok")
      throw new Error("not the site");
    await named();
    // Replaced, not followed: the start page leaves no step to go back to.
    location.replace(SITE);
    // Apple's webviews keep this page where the load fails (no error page
    // of their own), and so does every platform where the app calls the
    // load off: still here after a slow load's time, it says so and tries
    // again, never sooner, which would start a slow load over.
    timer = setTimeout(failed, HANDOVER_MS);
  } catch {
    failed();
  } finally {
    clearTimeout(stop);
    checking = false;
  }
}

// The site not opened: why, "Try again", and the quiet retries.
function failed() {
  // `onLine` false is certain; true only means some network is there.
  const [title, text] = navigator.onLine
    ? MESSAGES.unreachable
    : MESSAGES.offline;
  // Unchanged text stays as it is, so a screen reader is not told again.
  if (problemTitle.textContent !== title) problemTitle.textContent = title;
  if (problemText.textContent !== text) problemText.textContent = text;
  connecting.hidden = true;
  problem.hidden = false;
  if (refocus) {
    refocus = false;
    retry.focus();
  }
  timer = setTimeout(check, RETRY_MS, true);
}

// A tap sets it itself: WebKit leaves the focus on the page's body after a
// tap on a button.
retry.addEventListener("click", () => {
  refocus = true;
  check(false);
});
// iOS draws `:active`, the button's press, only on a page that listens for
// touches.
document.addEventListener("touchstart", () => {}, { passive: true });
window.addEventListener("online", () => check(false));
check(false);
