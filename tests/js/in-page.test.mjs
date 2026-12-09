// The scripts the app runs in the page (src-tauri/in-page/), each run on
// Node's own test runner against a page of its own (script.mjs, `run`):
// the theme-color that matches, the app's bars sent as one event, Bold
// text's mark. `npm run lint` runs it. As an islands app on this stack
// tests its own.
import assert from "node:assert/strict";
import { test } from "node:test";
import { run } from "./script.mjs";

/** A `<meta name="theme-color">`. */
class Meta {
  /** @param {string} content @param {string} [media] */
  constructor(content, media = "") {
    this.content = content;
    this.media = media;
  }
}

/**
 * The theme-color read with the night's scheme on or off.
 * @param {unknown[]} tags
 * @param {boolean} night
 */
const color = (tags, night) =>
  run("src-tauri/in-page/theme-color.js", {
    document: { querySelectorAll: () => tags },
    HTMLMetaElement: Meta,
    matchMedia: (/** @type {string} */ query) => ({
      matches: night && query === "(prefers-color-scheme: dark)",
    }),
  }).themeColor();

test("the theme-color is the first whose media matches", () => {
  const tags = [
    new Meta("#0f172a", "(prefers-color-scheme: dark)"),
    new Meta("#f8fafc"),
  ];
  assert.equal(color(tags, true), "#0f172a");
  assert.equal(color(tags, false), "#f8fafc");
});

test("no theme-color tag gives none", () => {
  assert.equal(color([], false), null);
});

test("a tag that is not a meta element is passed over", () => {
  assert.equal(color([{ content: "#000000", media: "" }], false), null);
});

test("the app's bars go to the page as one event, every side", () => {
  /** @type {{ type: string, detail: unknown }[]} */
  const sent = [];
  class CustomEvent {
    /** @param {string} type @param {{ detail: unknown }} init */
    constructor(type, init) {
      this.type = type;
      this.detail = init.detail;
    }
  }
  const page = run("src-tauri/in-page/bars.js", {
    CustomEvent,
    window: {
      dispatchEvent: (/** @type {{ type: string, detail: unknown }} */ e) =>
        void sent.push(e),
    },
  });
  page.bars(24, 48, 0, 55);
  // As JSON: the script's objects are its own context's.
  assert.equal(
    JSON.stringify(sent.map(({ type, detail }) => ({ type, detail }))),
    JSON.stringify([
      {
        type: "app:bars",
        detail: { top: 24, bottom: 48, left: 0, right: 55 },
      },
    ])
  );
});

test("Bold text marks the open page and takes the mark off", () => {
  /** @type {string[]} */
  const said = [];
  const page = run("src-tauri/in-page/bold-text.js", {
    document: {
      documentElement: {
        /** @param {string} name @param {boolean} on */
        toggleAttribute: (name, on) => void said.push(`${name} ${on}`),
      },
    },
  });
  page.boldText(true);
  page.boldText(false);
  assert.deepEqual(said, ["data-bold-text true", "data-bold-text false"]);
});

test("The agent is WebKit's own, as the iOS app mark reads it", () => {
  const own = "Mozilla/5.0 (iPhone) AppleWebKit/605.1.15";
  const page = run("src-tauri/in-page/agent.js", {
    navigator: { userAgent: own },
  });
  assert.equal(page.agent(), own);
});
