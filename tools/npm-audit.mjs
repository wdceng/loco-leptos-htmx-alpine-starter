// npm's advisories held against the accepted list in .claude/deps.md: npm
// audit has no ignore file, so this passes while only accepted ones remain
// and fails on any other, naming it (docs/testing.md, Advisories).
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const GHSA = /GHSA(?:-[a-z0-9]{4}){3}/g;

/**
 * Each advisory `npm audit --json` reports, its GHSA id (or, without one,
 * its address or npm's number) to its package.
 * @param {string} json
 * @returns {Map<string, string>}
 */
export const reported = (json) => {
  const report = JSON.parse(json);
  if (report.error || !report.vulnerabilities) {
    throw new Error(
      report.error?.summary ?? "no vulnerabilities in its answer"
    );
  }
  /** @type {Map<string, string>} */
  const found = new Map();
  for (const vulnerability of Object.values(report.vulnerabilities)) {
    for (const via of vulnerability.via) {
      if (typeof via !== "object") continue;
      const id =
        String(via.url ?? "").match(GHSA)?.[0] ??
        via.url ??
        `npm ${via.source}`;
      found.set(id, via.name);
    }
  }
  return found;
};

/**
 * The GHSA ids in `.claude/deps.md`'s "Accepted advisories" section.
 * @param {string} markdown
 * @returns {Set<string>}
 */
export const accepted = (markdown) => {
  const section = markdown
    .split(/^## /m)
    .find((part) => part.startsWith("Accepted advisories"));
  if (section === undefined) {
    throw new Error("no Accepted advisories section in .claude/deps.md");
  }
  return new Set(section.match(GHSA) ?? []);
};

/**
 * The reported ones not accepted, the accepted ones still reported, and the
 * accepted ones npm no longer reports.
 * @param {Map<string, string>} found
 * @param {Set<string>} known
 */
export const verdict = (found, known) => ({
  fresh: [...found].filter(([id]) => !known.has(id)),
  kept: [...found].filter(([id]) => known.has(id)),
  gone: [...known].filter((id) => !found.has(id)),
});

/** @param {[string, string][]} pairs */
const named = (pairs) =>
  pairs.map(([id, name]) => `${id} (${name})`).join(", ");

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("..", import.meta.url));
  try {
    const audit = spawnSync("npm", ["audit", "--json"], {
      cwd: root,
      encoding: "utf8",
    });
    if (audit.error) throw audit.error;
    const known = accepted(readFileSync(`${root}.claude/deps.md`, "utf8"));
    const { fresh, kept, gone } = verdict(reported(audit.stdout), known);
    if (gone.length > 0) {
      console.log(
        `npm audit: no longer reported, out of .claude/deps.md: ${gone.join(", ")}`
      );
    }
    if (fresh.length > 0) {
      console.log(`npm audit: red, not accepted: ${named(fresh)}`);
      process.exitCode = 1;
    } else {
      console.log(`npm audit: green, accepted alone: ${named(kept) || "none"}`);
    }
  } catch (error) {
    console.log(
      `npm audit: red, no answer: ${error instanceof Error ? error.message : error}`
    );
    process.exitCode = 2;
  }
}
