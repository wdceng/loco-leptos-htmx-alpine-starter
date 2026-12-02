// tests/js/alpine.mjs's verdicts on Node's own test runner: what the CSP
// build reads, what it refuses and why. `npm test` runs it.
import assert from "node:assert/strict";
import { test } from "node:test";
import { refused } from "./alpine.mjs";

test("the expressions the views write are read", () => {
  for (const [name, value] of [
    ["x-data", "{ sending: false, failed: false }"],
    ["x-on:htmx:before:request", "sending = true"],
    ["x-bind:aria-busy", "sending"],
    ["x-on:change", "invalid = !$el.checkValidity()"],
    ["x-show", "!invalid"],
    ["x-data", ""],
  ]) {
    assert.equal(refused(name, value), null, `${name}="${value}"`);
  }
});

test("what the CSP build cannot read is refused, with why", () => {
  assert.equal(refused("x-html", "page"), "x-html is refused by the CSP build");
  assert.match(
    refused("x-text", "'a\\x41'") ?? "",
    /an escape the CSP build mangles/
  );
  assert.notEqual(refused("x-on:click", "sending = "), null);
  assert.notEqual(refused("x-data", "{ open: false"), null);
});

test("attributes whose value is no expression are left alone", () => {
  assert.equal(refused("x-ref", "field"), null);
  assert.equal(refused("x-transition:enter", "fade in"), null);
});
