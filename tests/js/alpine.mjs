// Every Alpine attribute the request tests render, checked the way the
// browser's Alpine reads it: its CSP build's own parser (`@alpinejs/csp` at
// the vendored version, byte for byte), each attribute turned into the
// expression Alpine evaluates first. Run by the Rust request test that
// renders the pages (tests/requests/alpine.rs), its attributes on standard
// input as JSON, `[{ page, name, value }]`; it prints what it checked and
// what failed, `{ checked, failed: [{ page, name, value, why }] }`. Parsed
// only, never run: a name the page's data lacks shows in a browser alone.
// As an islands app on this stack checks its own.
import { generateRuntimeFunction } from "@alpinejs/csp/src/parser.js";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// Attributes of Alpine's whose value is no expression: a name, a selector,
// classes, or nothing.
const NOT_EXPRESSIONS = /^x-(ref|cloak|ignore|teleport|transition)(\b|:|\.|$)/;

// The escapes the CSP build's string reader mangles, its backslash dropped
// (alpinejs/alpine#4943, open 2026-11-07): refused until Alpine reads them.
// An odd run of backslashes alone: `\\b` is a backslash and a `b`.
const MANGLED = /(?<!\\)(?:\\\\)*\\(x|u\{|b|f|v|0)/;

/**
 * The expression Alpine evaluates for attribute `name` holding `value`,
 * none where the attribute holds none.
 * @param {string} name
 * @param {string} value
 * @returns {string | null}
 */
const expressionOf = (name, value) => {
  const directive = name.startsWith("@")
    ? "x-on"
    : name.startsWith(":")
      ? "x-bind"
      : name;
  if (NOT_EXPRESSIONS.test(directive) || value.trim() === "") {
    return null;
  }
  if (directive.startsWith("x-model")) {
    return `${value} = __placeholder`;
  }
  if (directive === "x-for") {
    const items = /^[\s\S]*?\b(?:in|of)\b([\s\S]*)$/.exec(value);
    return items ? items[1] : value;
  }
  return value;
};

/**
 * Why Alpine refuses `name`'s `value`, none where it reads it.
 * @param {string} name
 * @param {string} value
 * @returns {string | null}
 */
export const refused = (name, value) => {
  if (name === "x-html") {
    return "x-html is refused by the CSP build";
  }
  const expression = expressionOf(name, value);
  if (expression === null) {
    return null;
  }
  if (MANGLED.test(expression)) {
    return "an escape the CSP build mangles (alpinejs/alpine#4943)";
  }
  try {
    generateRuntimeFunction(expression);
    return null;
  } catch (error) {
    return error instanceof Error ? error.message : String(error);
  }
};

// Run as a script, not imported: every Node 24 (`import.meta.main` came
// in 24.2).
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  /** @type {{ page: string, name: string, value: string }[]} */
  const attributes = JSON.parse(readFileSync(0, "utf8"));
  const failed = attributes.flatMap(({ page, name, value }) => {
    const why = refused(name, value);
    return why === null ? [] : [{ page, name, value, why }];
  });
  process.stdout.write(
    JSON.stringify({ checked: attributes.length, failed }) + "\n"
  );
}
