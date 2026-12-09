// The one module the JS tests import that ships no types: Alpine's CSP
// parser, read from its source (tests/js/alpine.mjs).
declare module "@alpinejs/csp/src/parser.js" {
  export function generateRuntimeFunction(expression: string): unknown;
}
