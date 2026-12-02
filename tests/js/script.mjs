// The JS unit tests' one way to run a hand-written script: the file read
// from the repo and run as the classic script it is, in a context of its
// own whose globals are `globals`, the few of a page it reads. The context
// is handed back: what the script changes on `globals` is seen. Named by
// its whole path, so Node's coverage counts it as that file (`node --test
// --experimental-test-coverage`). As an islands app on this stack runs its
// own.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { runInNewContext } from "node:vm";

/**
 * @param {string} path the script's path from the repo's root
 * @param {Record<string, unknown>} globals
 * @returns {Record<string, any>}
 */
export const run = (path, globals) => {
  const file = fileURLToPath(new URL(`../../${path}`, import.meta.url));
  runInNewContext(readFileSync(file, "utf8"), globals, { filename: file });
  return globals;
};
