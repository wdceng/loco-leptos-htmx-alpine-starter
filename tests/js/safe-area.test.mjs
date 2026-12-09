// public/js/safe-area.js's mark, run on Node's own test runner against a
// page of its own (script.mjs, `run`): the screen, the window's size,
// <html>'s dataset and the listeners, each case reading the side it marks.
// `npm test` runs it.
import assert from "node:assert/strict";
import { test } from "node:test";
import { run } from "./script.mjs";

/**
 * A page of `width` by `height` on a phone whose screen is 390 by 844 at
 * `angle`, the script run on it; `turn` gives it a new angle and size and
 * sends `event`, `mark` reads <html>'s mark.
 * @param {{ angle: number, width: number, height: number }} at
 */
const page = (at) => {
  /** @type {Record<string, () => void>} */
  const listeners = {};
  /** @type {Record<string, string>} */
  const dataset = {};
  const orientation = {
    angle: at.angle,
    /** @param {string} name @param {() => void} listener */
    addEventListener(name, listener) {
      listeners[`orientation:${name}`] = listener;
    },
  };
  const globals = run("public/js/safe-area.js", {
    screen: { width: 390, height: 844, orientation },
    innerWidth: at.width,
    innerHeight: at.height,
    document: { documentElement: { dataset } },
    /** @param {string} name @param {() => void} listener */
    addEventListener(name, listener) {
      listeners[name] = listener;
    },
  });
  return {
    mark: () => dataset.safeArea,
    /**
     * @param {{ angle: number, width: number, height: number }} to
     * @param {string} event
     */
    turn(to, event) {
      orientation.angle = to.angle;
      globals.innerWidth = to.width;
      globals.innerHeight = to.height;
      listeners[event]();
    },
  };
};

const UPRIGHT = { angle: 0, width: 390, height: 844 };
const LEFT = { angle: 90, width: 844, height: 390 };
const RIGHT = { angle: 270, width: 844, height: 390 };

test("upright, nothing is marked", () => {
  assert.equal(page(UPRIGHT).mark(), undefined);
});

test("at 90 degrees the camera is on the left", () => {
  assert.equal(page(LEFT).mark(), "left");
});

test("at 270 degrees the camera is on the right", () => {
  assert.equal(page(RIGHT).mark(), "right");
});

test("a page short of the glass is marked none", () => {
  assert.equal(page({ angle: 90, width: 724, height: 390 }).mark(), "none");
});

test("the glass is reached within 2 px of the screen's long side, no further", () => {
  assert.equal(page({ angle: 90, width: 842, height: 390 }).mark(), "left");
  assert.equal(page({ angle: 270, width: 842, height: 390 }).mark(), "right");
  assert.equal(page({ angle: 90, width: 841, height: 390 }).mark(), "none");
});

test("a page on its side by its shape, the angle not there yet, is marked none or nothing", () => {
  assert.equal(page({ angle: 0, width: 844, height: 390 }).mark(), undefined);
  assert.equal(page({ angle: 0, width: 724, height: 390 }).mark(), "none");
});

test("each turn marks the new side, and upright takes the mark away", () => {
  const phone = page(UPRIGHT);
  phone.turn(LEFT, "orientation:change");
  assert.equal(phone.mark(), "left");
  phone.turn(RIGHT, "resize");
  assert.equal(phone.mark(), "right");
  phone.turn(UPRIGHT, "orientation:change");
  assert.equal(phone.mark(), undefined);
});

test("a page brought back from the browser's cache is marked again", () => {
  const phone = page(UPRIGHT);
  phone.turn(LEFT, "pageshow");
  assert.equal(phone.mark(), "left");
});

/**
 * A page in the Android app, upright, its tab's storage `tab` where one is
 * given: `fire` sends it the app's word, `inset` reads what the style holds.
 * @param {Map<string, string>} [tab]
 */
const appPage = (tab = new Map()) => {
  /** @type {Record<string, string>} */
  const properties = {};
  /** @type {Record<string, (event: { detail?: unknown }) => void>} */
  const listeners = {};
  run("public/js/safe-area.js", {
    screen: { width: 393, height: 852, orientation: undefined },
    innerWidth: 393,
    innerHeight: 852,
    document: {
      documentElement: {
        dataset: {},
        style: {
          /** @param {string} name @param {string} value */
          setProperty: (name, value) => {
            properties[name] = value;
          },
        },
      },
    },
    sessionStorage: {
      /** @param {string} key */
      getItem: (key) => tab.get(key) ?? null,
      /** @param {string} key @param {string} value */
      setItem: (key, value) => void tab.set(key, value),
    },
    addEventListener: (
      /** @type {string} */ name,
      /** @type {(event: { detail?: unknown }) => void} */ listener
    ) => {
      listeners[name] = listener;
    },
  });
  return {
    /** @param {string} side */
    inset: (side) => properties[`--app-inset-${side}`],
    /** @param {unknown} detail */
    fire: (detail) => listeners["app:bars"]({ detail }),
  };
};

test("the Android app's bars set the page's own insets, every side", () => {
  const page = appPage();
  page.fire({ top: 24, bottom: 48, left: 0, right: 55 });
  assert.equal(page.inset("top"), "24px");
  assert.equal(page.inset("bottom"), "48px");
  assert.equal(page.inset("left"), "0px");
  assert.equal(page.inset("right"), "55px");
});

test("the app's bars are kept for the tab's next page", () => {
  const tab = new Map();
  appPage(tab).fire({ top: 24, bottom: 48, left: 0, right: 0 });
  assert.equal(appPage(tab).inset("top"), "24px");
});

test("a value that is no length is passed over", () => {
  const page = appPage();
  page.fire({ top: -1, bottom: "48", left: Number.NaN, right: 8 });
  assert.equal(page.inset("top"), undefined);
  assert.equal(page.inset("bottom"), undefined);
  assert.equal(page.inset("left"), undefined);
  assert.equal(page.inset("right"), "8px");
});
