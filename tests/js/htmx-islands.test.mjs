// public/js/htmx-islands.js, run on Node's own test runner against a page
// of its own (script.mjs, `run`): `parseHTMLUnsafe` taken away, the
// islands woken after a swap once each, the islands taken off the page
// freed once, a moved one kept, and what is added later processed by htmx
// and woken. `npm test` runs it.
import assert from "node:assert/strict";
import { test } from "node:test";
import { run } from "./script.mjs";

/** An element, enough for the script: its kind, its place, its children. */
class Element {
  /**
   * @param {{ island?: boolean, link?: boolean, connected?: boolean, children?: Element[] }} [is]
   */
  constructor(is = {}) {
    this.island = is.island ?? false;
    this.link = is.link ?? false;
    this.isConnected = is.connected ?? false;
    this.children = is.children ?? [];
    this.dataset = { component: "Island" };
    /** @type {(() => void) | undefined} */
    this.$$dispose = undefined;
    this.$$hydrated = false;
  }
  /** @param {string} selector */
  matches(selector) {
    if (selector === "leptos-island") return this.island;
    return this.link;
  }
  /** @param {string} selector @returns {Element[]} */
  querySelectorAll(selector) {
    return this.children.flatMap((child) => [
      ...(child.matches(selector) ? [child] : []),
      ...child.querySelectorAll(selector),
    ]);
  }
  /** @param {string} selector */
  querySelector(selector) {
    return this.querySelectorAll(selector)[0] ?? null;
  }
}

/**
 * The script run on a page holding `islands`; `swap` sends htmx's
 * `htmx:after:swap`, `mutate` the observer's records, `hydrated` the
 * islands Leptos was asked to wake, `processed` what htmx processed.
 * @param {{ islands?: Element[], wasm?: boolean, htmx?: boolean, readyState?: string }} [on]
 */
const page = (on = {}) => {
  const islands = on.islands ?? [];
  /** @type {Record<string, () => void>} */
  const listeners = {};
  /** @type {[Element, string][]} */
  const hydrated = [];
  /** @type {unknown[]} */
  const processed = [];
  /** @type {(records: unknown[]) => void} */
  let observed = () => {};
  class Document {
    static parseHTMLUnsafe() {}
  }
  const globals = run("public/js/htmx-islands.js", {
    Document,
    Element,
    MutationObserver: class {
      /** @param {(records: unknown[]) => void} callback */
      constructor(callback) {
        observed = callback;
      }
      observe() {}
    },
    window: {
      htmx:
        on.htmx === false
          ? undefined
          : { process: (/** @type {unknown} */ node) => processed.push(node) },
      __hydrateIsland:
        on.wasm === false
          ? undefined
          : (/** @type {Element} */ island, /** @type {string} */ name) => {
              hydrated.push([island, name]);
              return Promise.resolve();
            },
    },
    document: {
      readyState: on.readyState ?? "complete",
      documentElement: {},
      /** @param {string} name @param {() => void} listener */
      addEventListener(name, listener) {
        listeners[name] = listener;
      },
      querySelectorAll: () => islands,
    },
  });
  return {
    Document,
    globals,
    hydrated,
    processed,
    swap: () => listeners["htmx:after:swap"](),
    /** @param {{ removedNodes?: unknown[], addedNodes?: unknown[] }[]} records */
    mutate: (records) =>
      observed(
        records.map((r) => ({
          removedNodes: r.removedNodes ?? [],
          addedNodes: r.addedNodes ?? [],
        }))
      ),
  };
};

test("parseHTMLUnsafe is taken away, so htmx parses with DOMParser", () => {
  const { Document } = page();
  assert.equal("parseHTMLUnsafe" in Document, false);
});

test("a swap wakes each island once, by its component's name", () => {
  const first = new Element({ island: true, connected: true });
  const second = new Element({ island: true, connected: true });
  second.dataset.component = "Dialogs";
  const { swap, hydrated } = page({ islands: [first, second] });
  swap();
  swap();
  assert.deepEqual(hydrated, [
    [first, "Island"],
    [second, "Dialogs"],
  ]);
});

test("an island that wakes after a swap took it off the page is freed then", async () => {
  let freed = 0;
  const gone = new Element({ island: true, connected: false });
  gone.$$dispose = () => {
    freed += 1;
  };
  const { swap } = page({ islands: [gone] });
  swap();
  await Promise.resolve();
  await Promise.resolve();
  assert.equal(freed, 1);
});

test("before the wasm is there, an island is marked and left to Leptos's first pass", () => {
  const island = new Element({ island: true, connected: true });
  const { swap, hydrated } = page({ islands: [island], wasm: false });
  swap();
  assert.equal(island.$$hydrated, true);
  assert.equal(hydrated.length, 0);
});

test("an island taken off the page is freed once, the islands inside it too", () => {
  /** @type {string[]} */
  const freed = [];
  const inner = new Element({ island: true });
  inner.$$dispose = () => freed.push("inner");
  const outer = new Element({ island: true, children: [inner] });
  outer.$$dispose = () => freed.push("outer");
  const { mutate } = page();
  mutate([{ removedNodes: [outer] }]);
  mutate([{ removedNodes: [outer] }]);
  assert.deepEqual(freed, ["outer", "inner"]);
});

test("an island a swap moved, back on the page, is kept", () => {
  let freed = false;
  const moved = new Element({ island: true, connected: true });
  moved.$$dispose = () => {
    freed = true;
  };
  const { mutate } = page();
  mutate([{ removedNodes: [moved] }]);
  assert.equal(freed, false);
});

test("a link added later is processed by htmx, never while the page parses", () => {
  const link = new Element({ link: true, connected: true });
  const parsed = page();
  parsed.mutate([{ addedNodes: [link, "text"] }]);
  assert.deepEqual(parsed.processed, [link]);
  const parsing = page({ readyState: "loading" });
  parsing.mutate([{ addedNodes: [link] }]);
  assert.deepEqual(parsing.processed, []);
});

test("an island added later is woken", () => {
  const island = new Element({ island: true, connected: true });
  const { mutate, hydrated } = page({ islands: [island] });
  mutate([{ addedNodes: [island] }]);
  assert.deepEqual(hydrated, [[island, "Island"]]);
});

test("where htmx was blocked, a link and an island added later throw nothing, the island woken", () => {
  const link = new Element({ link: true, connected: true });
  const island = new Element({ island: true, connected: true });
  const { mutate, hydrated, processed } = page({
    islands: [island],
    htmx: false,
  });
  assert.doesNotThrow(() => mutate([{ addedNodes: [link, island] }]));
  assert.deepEqual(processed, []);
  assert.deepEqual(hydrated, [[island, "Island"]]);
});
