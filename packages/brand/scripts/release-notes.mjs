// What a release publishes, read from the files that already say it.
//
//   node release-notes.mjs            prints the notes of the version in Cargo.toml
//   node release-notes.mjs v1.2.3     ...and fails unless that tag is this version
//
// It fails (and so does the release) when the changelog has no section for
// the version, or when a version written by hand has drifted: a release is
// never cut from files that disagree.

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "../../..");
const read = (p) => readFileSync(join(root, p), "utf8");

const version = read("apps/desktop/Cargo.toml").match(
  /^version\s*=\s*"([^"]+)"/m,
)?.[1];
if (!version) throw new Error("no version in apps/desktop/Cargo.toml");

const tag = process.argv[2];
if (tag && tag !== `v${version}`) {
  console.error(`the tag is ${tag}, but Cargo.toml says ${version}`);
  process.exit(1);
}

execFileSync("node", [join(here, "sync.mjs"), "--check"], {
  stdio: ["ignore", 2, 2],
});

const changelog = read("CHANGELOG.md");
const start = changelog.indexOf(`## [${version}]`);
if (start < 0) {
  console.error(`CHANGELOG.md has no section for ${version}`);
  process.exit(1);
}
const rest = changelog.slice(start);
const end = rest.indexOf("\n## [", 1);
const body = rest
  .slice(rest.indexOf("\n") + 1, end < 0 ? undefined : end)
  .replace(/\n\[[^\]]+\]: .*$/gms, "")
  .trim();
if (!body) {
  console.error(`the ${version} section of CHANGELOG.md is empty`);
  process.exit(1);
}
console.log(body);
