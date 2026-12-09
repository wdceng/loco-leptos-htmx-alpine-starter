// The advisories at a hash (docs/testing.md, Advisories): cargo audit over
// each of the locks, the accepted ones left out by .cargo/audit.toml,
// then npm's held against the accepted list, since npm has no ignore
// file. Each runs whatever the one before found. Its last line is the
// results log's: "green: accepted alone", or "red:" and the ids no one
// accepted, each cargo id with its crate and lock; an accepted id npm no
// longer reports is named in it too.
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

// This project's own values, the one block another project changes: its
// Cargo.lock files, and the list whose "Accepted advisories" section holds
// the npm ids it accepts under `### npm`, each from the project's root.
export const LOCKS = ["Cargo.lock", "src-tauri/Cargo.lock", "e2e/Cargo.lock"];
export const DEPS = ".claude/deps.md";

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
 * The GHSA ids under the list's "Accepted advisories", in its `### npm`
 * part alone: another kind's (Cargo, Gradle) are never npm's to report.
 * @param {string} markdown
 * @returns {Set<string>}
 */
export const accepted = (markdown) => {
  const section = markdown
    .split(/^## /m)
    .find((part) => part.startsWith("Accepted advisories"));
  if (section === undefined) {
    throw new Error(`no Accepted advisories section in ${DEPS}`);
  }
  const npm = section.split(/^### /m).find((part) => /^npm\b/.test(part));
  if (npm === undefined) {
    throw new Error(`no ### npm under Accepted advisories in ${DEPS}`);
  }
  return new Set(npm.match(GHSA) ?? []);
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

/**
 * Each id with its crate or package, and the lock it was found in.
 * @param {[string, string][]} pairs
 * @param {string} [lock]
 */
export const named = (pairs, lock) =>
  pairs.map(([id, name]) => `${id} (${name})${lock ? ` in ${lock}` : ""}`);

/**
 * What a command that gave no report said: why, the first 300 bytes of its
 * answer and its errors, each line kept in the output.
 * @param {string} what
 * @param {unknown} error
 * @param {{ stdout: string, stderr: string }} said
 */
export const unanswered = (what, error, said) => {
  const lines = [
    `${what}: no answer: ${error instanceof Error ? error.message : String(error)}`,
  ];
  const began = Buffer.from(said.stdout).subarray(0, 300).toString();
  if (began.trim()) lines.push(`  its answer began: ${JSON.stringify(began)}`);
  for (const line of said.stderr.split("\n").filter((text) => text.trim())) {
    lines.push(`  ${line}`);
  }
  return lines;
};

/**
 * A command's answer in this folder, its output and its errors.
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
  return { stdout: ran.stdout, stderr: ran.stderr };
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("..", import.meta.url));
  /** @type {string[]} */
  const red = [];
  /** @type {string[]} */
  let gone = [];
  for (const lock of LOCKS) {
    let said = { stdout: "", stderr: "" };
    try {
      said = answer(root, "cargo", ["audit", "--json", "--file", lock]);
      const { found, warned } = crates(said.stdout);
      const ids = named([...found], lock);
      console.log(`${lock}: ${ids.join(", ") || "no vulnerability"}`);
      for (const warning of warned) console.log(`  allowed: ${warning}`);
      red.push(...ids);
    } catch (error) {
      for (const line of unanswered(lock, error, said)) console.log(line);
      red.push(`${lock} no answer`);
    }
  }
  let said = { stdout: "", stderr: "" };
  try {
    const known = accepted(readFileSync(`${root}${DEPS}`, "utf8"));
    said = answer(root, "npm", ["audit", "--json"]);
    const found = verdict(reported(said.stdout), known);
    console.log(`npm: accepted ${named(found.kept).join(", ") || "none"}`);
    gone = found.gone;
    red.push(...named(found.fresh));
  } catch (error) {
    for (const line of unanswered("npm", error, said)) console.log(line);
    red.push("npm no answer");
  }
  const ended =
    gone.length > 0
      ? `; no longer reported, out of ${DEPS}: ${gone.join(", ")}`
      : "";
  if (red.length > 0) {
    console.log(`red: ${red.join(", ")}${ended}`);
    process.exitCode = 1;
  } else {
    console.log(`green: accepted alone${ended}`);
  }
}
