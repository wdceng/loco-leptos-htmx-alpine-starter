// security/advisories.mjs's reading of cargo audit's and npm's answers and of
// .claude/deps.md's accepted list, and its verdict. `npm test` runs it;
// the whole script at a hash is tests/scripts.rs's.
import assert from "node:assert/strict";
import { test } from "node:test";
import {
  accepted,
  crates,
  named,
  reported,
  unanswered,
  verdict,
} from "../../security/advisories.mjs";

test("cargo audit's vulnerabilities are read by id, its warnings as words", () => {
  const { found, warned } = crates(
    JSON.stringify({
      vulnerabilities: {
        found: true,
        count: 1,
        list: [
          {
            advisory: { id: "RUSTSEC-2026-0001" },
            package: { name: "a-crate", version: "1.0.0" },
          },
        ],
      },
      warnings: {
        unmaintained: [
          {
            advisory: { id: "RUSTSEC-2026-0002" },
            package: { name: "old", version: "0.4.0" },
          },
        ],
        yanked: [
          { advisory: null, package: { name: "gone", version: "0.2.17" } },
        ],
      },
    })
  );
  assert.deepEqual([...found], [["RUSTSEC-2026-0001", "a-crate"]]);
  assert.deepEqual(warned, [
    "unmaintained old 0.4.0 (RUSTSEC-2026-0002)",
    "yanked gone 0.2.17",
  ]);
  assert.throws(() => crates("{}"), /no vulnerabilities/);
});

/** @param {Record<string, unknown>} vulnerabilities */
const answer = (vulnerabilities) =>
  JSON.stringify({ auditReportVersion: 2, vulnerabilities, metadata: {} });

const crossSpawn = {
  name: "cross-spawn",
  via: [
    {
      source: 1,
      name: "cross-spawn",
      url: "https://github.com/advisories/GHSA-ghv9-86vm-4v8m",
    },
    {
      source: 2,
      name: "cross-spawn",
      url: "https://github.com/advisories/GHSA-w3gc-668g-rf8f",
    },
  ],
};

const deps = `# Dependency check

## Accepted advisories

### Cargo

- RUSTSEC-2024-0436, \`paste\`.

### npm

- GHSA-ghv9-86vm-4v8m and GHSA-w3gc-668g-rf8f, \`cross-spawn\`.

### Gradle

- GHSA-r937-wjx7-w2jp, a Gradle library's, not npm's.

## Workarounds

- GHSA-aaaa-bbbb-cccc, named here, not accepted.
`;

test("every advisory npm reports is read with its package", () => {
  const found = reported(
    answer({
      "cross-spawn": crossSpawn,
      eslint: { name: "eslint", via: ["cross-spawn"] },
    })
  );
  assert.deepEqual(
    [...found],
    [
      ["GHSA-ghv9-86vm-4v8m", "cross-spawn"],
      ["GHSA-w3gc-668g-rf8f", "cross-spawn"],
    ]
  );
});

test("an advisory without a GHSA id is still read, by its address or number", () => {
  const found = reported(
    answer({
      a: {
        name: "a",
        via: [{ source: 7, name: "a", url: "https://npmjs.com/advisories/7" }],
      },
      b: { name: "b", via: [{ source: 8, name: "b" }] },
    })
  );
  assert.deepEqual(
    [...found.keys()],
    ["https://npmjs.com/advisories/7", "npm 8"]
  );
});

test("a clean answer reads none, a failed one throws", () => {
  assert.equal(reported(answer({})).size, 0);
  assert.throws(
    () =>
      reported(JSON.stringify({ error: { summary: "getaddrinfo ENOTFOUND" } })),
    /ENOTFOUND/
  );
});

test("the accepted ids are the Accepted advisories' npm ones alone", () => {
  assert.deepEqual(
    [...accepted(deps)],
    ["GHSA-ghv9-86vm-4v8m", "GHSA-w3gc-668g-rf8f"]
  );
  assert.throws(() => accepted("# Dependency check\n"), /Accepted advisories/);
  assert.throws(
    () =>
      accepted(
        "# Dependency check\n\n## Accepted advisories\n\n- GHSA-ghv9-86vm-4v8m\n"
      ),
    /### npm/
  );
});

test("green while only accepted ones remain, red on a new one, an ended one named", () => {
  const known = accepted(deps);
  const only = verdict(reported(answer({ "cross-spawn": crossSpawn })), known);
  assert.equal(only.fresh.length, 0);
  assert.equal(only.kept.length, 2);
  assert.deepEqual(only.gone, []);

  const fresh = verdict(
    reported(
      answer({
        minimatch: {
          name: "minimatch",
          via: [
            {
              source: 3,
              name: "minimatch",
              url: "https://github.com/advisories/GHSA-3924-r96c-gp9w",
            },
          ],
        },
      })
    ),
    known
  );
  assert.deepEqual(fresh.fresh, [["GHSA-3924-r96c-gp9w", "minimatch"]]);
  assert.deepEqual(fresh.gone, ["GHSA-ghv9-86vm-4v8m", "GHSA-w3gc-668g-rf8f"]);
});

test("a cargo id is named with its crate and lock, an npm id with its package", () => {
  assert.deepEqual(
    named([["RUSTSEC-2026-0001", "a-crate"]], "e2e/Cargo.lock"),
    ["RUSTSEC-2026-0001 (a-crate) in e2e/Cargo.lock"]
  );
  assert.deepEqual(named([["GHSA-3924-r96c-gp9w", "minimatch"]]), [
    "GHSA-3924-r96c-gp9w (minimatch)",
  ]);
});

test("an answer with no report keeps why, its first 300 bytes and its errors", () => {
  const lines = unanswered("Cargo.lock", new SyntaxError("Unexpected token"), {
    stdout: `<html>${"x".repeat(400)}`,
    stderr: "    Fetching advisory database\nerror: couldn't fetch\n",
  });
  assert.equal(lines[0], "Cargo.lock: no answer: Unexpected token");
  assert.equal(
    lines[1],
    `  its answer began: ${JSON.stringify(`<html>${"x".repeat(294)}`)}`
  );
  assert.deepEqual(lines.slice(2), [
    "      Fetching advisory database",
    "  error: couldn't fetch",
  ]);
  assert.deepEqual(
    unanswered("npm", "spawn npm ENOENT", { stdout: "", stderr: "" }),
    ["npm: no answer: spawn npm ENOENT"]
  );
});
