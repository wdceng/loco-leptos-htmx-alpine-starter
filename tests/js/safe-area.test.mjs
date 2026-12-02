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
