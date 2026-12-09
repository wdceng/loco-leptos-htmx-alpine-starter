// The advisories at a hash (docs/testing.md, Advisories): cargo audit over
// each of the three locks, the accepted ones left out by .cargo/audit.toml,
// then npm's held against the accepted list in .claude/deps.md, since npm
// has no ignore file. Each runs whatever the one before found. Its last
// line is the results log's: "green: accepted alone", or "red:" and the
// ids no one accepted.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const LOCKS = ["Cargo.lock", "src-tauri/Cargo.lock", "e2e/Cargo.lock"];

const GHSA = /GHSA(?:-[a-z0-9]{4}){3}/g;

/**
 * The vulnerabilities `cargo audit --json` reports, its RustSec id to its
 * crate, and its warnings (unmaintained, yanked) as words.
 * @param {string} json
 */
export const crates = (json) => {
  const report = JSON.parse(json);
  if (!Array.isArray(report.vulnerabilities?.list)) {
    throw new Error("no vulnerabilities in its answer");
  }
  /** @type {Map<string, string>} */
  const found = new Map();
  for (const { advisory, package: crate } of report.vulnerabilities.list) {
    found.set(advisory.id, crate.name);
  }
  /** @type {string[]} */
  const warned = [];
  for (const [kind, list] of Object.entries(report.warnings ?? {})) {
    for (const { package: crate, advisory } of list) {
      warned.push(
        `${kind} ${crate.name} ${crate.version}${advisory ? ` (${advisory.id})` : ""}`
      );
    }
  }
  return { found, warned };
};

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

/**
 * A command's answer in this folder: its output, or why there is none.
 * @param {string} root
 * @param {string} command
 * @param {string[]} args
 */
const answer = (root, command, args) => {
  const ran = spawnSync(command, args, {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  });
  if (ran.error) throw ran.error;
  return ran.stdout;
};

/** @param {unknown} error */
const why = (error) => (error instanceof Error ? error.message : String(error));

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("..", import.meta.url));
  /** @type {string[]} */
  const red = [];
  for (const lock of LOCKS) {
    try {
      const { found, warned } = crates(
        answer(root, "cargo", ["audit", "--json", "--file", lock])
      );
      console.log(`${lock}: ${named([...found]) || "no vulnerability"}`);
      for (const warning of warned) console.log(`  allowed: ${warning}`);
      red.push(...[...found].map(([id, name]) => `${id} (${name})`));
    } catch (error) {
      console.log(`${lock}: no answer: ${why(error)}`);
      red.push(`${lock} no answer`);
    }
  }
  try {
    const known = accepted(readFileSync(`${root}.claude/deps.md`, "utf8"));
    const { fresh, kept, gone } = verdict(
      reported(answer(root, "npm", ["audit", "--json"])),
      known
    );
    console.log(`npm: accepted ${named(kept) || "none"}`);
    if (gone.length > 0) {
      console.log(
        `npm: no longer reported, out of .claude/deps.md: ${gone.join(", ")}`
      );
    }
    red.push(...fresh.map(([id, name]) => `${id} (${name})`));
  } catch (error) {
    console.log(`npm: no answer: ${why(error)}`);
    red.push("npm no answer");
  }
  if (red.length > 0) {
    console.log(`red: ${red.join(", ")}`);
    process.exitCode = 1;
  } else {
    console.log("green: accepted alone");
  }
}
