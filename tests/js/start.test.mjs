// The app's start page script, src-tauri/offline/start.js, on Node's own
// test runner (script.mjs, `run`): its page's parts, the network and the
// clock its own, each case reading what the page says, whether it opens
// the site and when it tries again. `npm run lint` runs it. As an islands
// app on this stack tests its own.
import assert from "node:assert/strict";
import { test } from "node:test";
import { run } from "./script.mjs";

const SITE = "https://example.com";
const OFFLINE = "No internet connection";
const UNREACHABLE = "The site isn't reachable right now";

/** A part of the page, counting what is written into it. */
const part = () => {
  let text = "";
  const element = {
    hidden: false,
    writes: 0,
    focused: 0,
    focus() {
      element.focused += 1;
    },
    /** @type {Record<string, () => void>} */
    listeners: {},
    get textContent() {
      return text;
    },
    set textContent(said) {
      text = said;
      element.writes += 1;
    },
    /** @param {string} name @param {() => void} listener */
    addEventListener(name, listener) {
      element.listeners[name] = listener;
    },
  };
  return element;
};

/**
 * The start page with the site answering by `answers` in turn (a body, a
 * status, `"hold"` an answer kept until `release`, `"offline"`, or
 * `"silent"` no answer until the check's own time limit aborts it), the
 * script run and its first check let finish.
 * `touch`: a phone's screen, its user agent `agent`.
 * @param {{ answers: (string | number)[], online?: boolean, touch?: boolean, agent?: string }} at
 */
const start = async ({ answers, online = true, touch = false, agent = "" }) => {
  const parts = {
    connecting: part(),
    problem: part(),
    "problem-title": part(),
    "problem-text": part(),
    retry: part(),
  };
  parts.problem.hidden = true;
  /** @type {{ quiet: boolean, again: () => void }[]} */
  const timers = [];
  /** @type {string[]} */
  const replaced = [];
  let asked = 0;
  /** @type {(() => void)[]} */
  const held = [];
  const navigator = {
    onLine: online,
    maxTouchPoints: touch ? 5 : 0,
    userAgent: agent,
  };
  /** @type {Record<string, { listener: () => void, options: { passive?: boolean } | undefined }>} */
  const documentListeners = {};
  const document = {
    /** @type {unknown} */
    activeElement: null,
    /** @param {keyof typeof parts} id */
    getElementById: (id) => parts[id],
    /** @param {string} name @param {() => void} listener @param {{ passive?: boolean }} [options] */
    addEventListener(name, listener, options) {
      documentListeners[name] = { listener, options };
    },
  };
  /** @type {Record<string, () => void>} */
  const windowListeners = {};
  run("src-tauri/offline/start.js", {
    document,
    window: {
      /** @param {string} name @param {() => void} listener */
      addEventListener(name, listener) {
        windowListeners[name] = listener;
      },
    },
    navigator,
    location: {
      replace: (/** @type {string} */ url) => void replaced.push(url),
    },
    AbortController,
    // A retry is the one timer handed `quiet`, the check's own argument.
    /** @param {(...args: unknown[]) => void} again @param {number} _wait @param {...unknown} args */
    setTimeout: (again, _wait, ...args) => {
      timers.push({ quiet: args[0] === true, again: () => again(...args) });
      return timers.length;
    },
    clearTimeout() {},
    /** @param {string} _url @param {{ signal: AbortSignal }} init */
    fetch: async (_url, init) => {
      const answer = answers[Math.min(asked, answers.length - 1)];
      asked += 1;
      if (answer === "offline") throw new TypeError("offline");
      if (answer === "silent")
        await new Promise((_done, fail) =>
          init.signal.addEventListener("abort", () =>
            fail(new DOMException("timed out", "AbortError"))
          )
        );
      if (answer === "hold")
        await new Promise((done) => held.push(() => done(undefined)));
      const status = typeof answer === "number" ? answer : 200;
      const body =
        typeof answer === "string" && answer !== "hold" ? answer : "ok";
      return { ok: status < 400, text: async () => body };
    },
  });
  const settle = () => new Promise((done) => setImmediate(done));
  await settle();
  return {
    parts,
    navigator,
    document,
    documentListeners,
    replaced,
    timers,
    asked: () => asked,
    settle,
    release: () => held.splice(0).forEach((done) => done()),
    /** The window's listener for `name` (`online`), run. */
    fire: async (/** @type {string} */ name) => {
      windowListeners[name]?.();
      await settle();
    },
    /** The last retry the page set, run. */
    retryLater: async () => {
      const retry = [...timers].reverse().find((timer) => timer.quiet);
      retry?.again();
      await settle();
    },
    /** The last check's own time limit, run: its request aborted. */
    timeLimit: async () => {
      const stop = [...timers].reverse().find((timer) => !timer.quiet);
      stop?.again();
      await settle();
    },
  };
};

test("the site's own ok opens the site", async () => {
  const page = await start({ answers: ["ok"] });
  assert.deepEqual(page.replaced, [SITE]);
});

test("on a phone the site waits for the app's word in the user agent", async () => {
  const page = await start({
    answers: ["ok"],
    touch: true,
    agent: "Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit",
  });
  assert.deepEqual(page.replaced, [], "opened before the word came");
  page.navigator.userAgent += " oxisle-app";
  const look = [...page.timers].reverse().find((timer) => !timer.quiet);
  look?.again();
  await page.settle();
  assert.deepEqual(page.replaced, [SITE]);
  const named = await start({
    answers: ["ok"],
    touch: true,
    agent: "Android oxisle-app",
  });
  assert.deepEqual(
    named.replaced,
    [SITE],
    "a word there at once waits for nothing"
  );
});

test("a desktop with a touch screen opens the site at once", async () => {
  const page = await start({
    answers: ["ok"],
    touch: true,
    agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Edg/140.0",
  });
  assert.deepEqual(page.replaced, [SITE], "waited for a word no desktop adds");
  const ipad = await start({
    answers: ["ok"],
    touch: true,
    agent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit",
  });
  assert.deepEqual(
    ipad.replaced,
    [],
    "an iPad asking for the desktop site waits"
  );
});

test("a hand-over that never leaves says so and tries again", async () => {
  const page = await start({ answers: ["ok", "ok"] });
  assert.deepEqual(page.replaced, [SITE]);
  assert.equal(page.parts.problem.hidden, true, "nothing said while it loads");
  const handover = [...page.timers].reverse().find((timer) => !timer.quiet);
  handover?.again();
  await page.settle();
  assert.equal(page.parts["problem-title"].textContent, UNREACHABLE);
  assert.equal(page.parts.problem.hidden, false);
  assert.deepEqual(page.replaced, [SITE], "no second load started early");
  await page.retryLater();
  assert.deepEqual(
    page.replaced,
    [SITE, SITE],
    "the quiet retry hands over again"
  );
});

test("an error page is no answer: the site unreachable, tried again", async () => {
  const page = await start({ answers: ["<html>502 Bad Gateway</html>"] });
  assert.deepEqual(page.replaced, []);
  assert.equal(page.parts["problem-title"].textContent, UNREACHABLE);
  assert.equal(page.parts.problem.hidden, false);
  assert.equal(page.parts.connecting.hidden, true);
  assert.ok(
    page.timers.some((timer) => timer.quiet),
    "a quiet retry set"
  );
  const failed = await start({ answers: [502] });
  assert.equal(failed.parts["problem-title"].textContent, UNREACHABLE);
});

test("with no network it says so", async () => {
  const page = await start({ answers: ["offline"], online: false });
  assert.equal(page.parts["problem-title"].textContent, OFFLINE);
});

test("a quiet retry keeps the message, its words written once", async () => {
  const page = await start({
    answers: ["offline", "offline", "ok"],
    online: false,
  });
  const title = page.parts["problem-title"];
  const writes = title.writes;
  await page.retryLater();
  assert.equal(page.parts.connecting.hidden, true, "no Connecting… flash");
  assert.equal(page.parts.problem.hidden, false);
  assert.equal(title.writes, writes, "unchanged words not written again");
  await page.retryLater();
  assert.deepEqual(page.replaced, [SITE]);
});

test("a quiet retry on its way leaves the message up, no Connecting…", async () => {
  const page = await start({ answers: ["offline", "hold"], online: false });
  await page.retryLater();
  assert.equal(page.asked(), 2, "the quiet retry asked");
  assert.equal(page.parts.connecting.hidden, true, "no Connecting… while held");
  assert.equal(page.parts.problem.hidden, false, "the message stays");
  page.release();
  await page.settle();
  assert.deepEqual(page.replaced, [SITE]);
});

test("the network coming back asks at once", async () => {
  const page = await start({ answers: ["offline", "ok"], online: false });
  assert.equal(page.asked(), 1);
  await page.fire("online");
  assert.equal(page.asked(), 2, "asked on `online`, not at the next retry");
  assert.deepEqual(page.replaced, [SITE]);
});

test("a check with no answer is cut at its time limit and tried again", async () => {
  const page = await start({ answers: ["silent"] });
  assert.equal(page.parts.connecting.hidden, false, "still connecting");
  await page.timeLimit();
  assert.equal(page.parts["problem-title"].textContent, UNREACHABLE);
  assert.equal(page.parts.problem.hidden, false);
  assert.ok(
    page.timers.some((timer) => timer.quiet),
    "a quiet retry set"
  );
});

test("a tap while a check is on its way shows Connecting… and asks once", async () => {
  const page = await start({ answers: ["offline", "hold"], online: false });
  await page.retryLater();
  assert.equal(page.asked(), 2);
  page.parts.retry.listeners.click();
  assert.equal(page.parts.connecting.hidden, false);
  assert.equal(page.parts.problem.hidden, true);
  assert.equal(page.asked(), 2, "no second request beside the one on its way");
  page.release();
  await page.settle();
  assert.deepEqual(page.replaced, [SITE]);
});

test("a tap that fails puts the focus back on Try again, a quiet retry never", async () => {
  const page = await start({ answers: ["offline"], online: false });
  const retry = page.parts.retry;
  page.document.activeElement = retry;
  retry.listeners.click();
  await page.settle();
  assert.equal(page.parts.problem.hidden, false);
  assert.equal(retry.focused, 1, "the focus left on the page's top");
  await page.retryLater();
  assert.equal(retry.focused, 1, "a quiet retry took the focus");
});

test("a tap that fails puts the focus back on Try again where WebKit left it on the body", async () => {
  const page = await start({ answers: ["offline"], online: false });
  const retry = page.parts.retry;
  // A tap in WebKit leaves the focus on the body, never on the button.
  page.document.activeElement = null;
  retry.listeners.click();
  await page.settle();
  assert.equal(page.parts.problem.hidden, false);
  assert.equal(retry.focused, 1, "the focus left on the page's top");
});

test("a keyboard's focus on Try again comes back to it when the network's return fails", async () => {
  const page = await start({ answers: ["offline"], online: false });
  const retry = page.parts.retry;
  page.document.activeElement = retry;
  await page.fire("online");
  assert.equal(page.parts.problem.hidden, false);
  assert.equal(retry.focused, 1, "the keyboard's focus left on the body");
});

test("the page listens for touches, so iOS draws Try again's press", async () => {
  const page = await start({ answers: ["offline"], online: false });
  const touch = page.documentListeners.touchstart;
  assert.ok(touch, "no touchstart listener: iOS draws no :active");
  // The page's own object, from another realm: its field read, not compared.
  assert.equal(
    touch.options?.passive,
    true,
    "a touch listener that blocks scrolling"
  );
});
