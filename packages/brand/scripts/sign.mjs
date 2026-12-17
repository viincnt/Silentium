// Signs a file with the key of the releases, and checks the signature against
// the public key the app carries, so a wrong or missing key stops the release
// instead of publishing files no app would accept.
//
//   UPDATER_SIGNING_KEY="$(cat private.pem)" node sign.mjs dist/SHA256SUMS.txt
//
// Writes dist/SHA256SUMS.txt.sig: the Ed25519 signature, in hex.

import { createPublicKey, sign, verify } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createPrivateKey } from "node:crypto";

const file = process.argv[2];
if (!file) {
  console.error("usage: sign.mjs <file>");
  process.exit(2);
}
const pem = process.env.UPDATER_SIGNING_KEY;
if (!pem?.includes("PRIVATE KEY")) {
  console.error("UPDATER_SIGNING_KEY is not set (or is not a private key).");
  process.exit(1);
}

const source = new URL(
  "../../../apps/desktop/crates/updater/src/signature.rs",
  import.meta.url,
);
const published = /PUBLIC_KEY: &str = "([0-9a-f]{64})"/.exec(
  readFileSync(source, "utf8"),
)?.[1];
if (!published) {
  console.error("could not find PUBLIC_KEY in signature.rs");
  process.exit(1);
}

const data = readFileSync(file);
const key = createPrivateKey(pem);
const signature = sign(null, data, key);

// 302a300506032b6570032100 is the fixed prefix of an Ed25519 public key.
const spki = Buffer.concat([
  Buffer.from("302a300506032b6570032100", "hex"),
  Buffer.from(published, "hex"),
]);
const ok = verify(
  null,
  data,
  createPublicKey({ key: spki, format: "der", type: "spki" }),
  signature,
);
if (!ok) {
  console.error("The signature does not match the public key in the app.");
  process.exit(1);
}
writeFileSync(`${file}.sig`, `${signature.toString("hex")}\n`);
console.log(`signed ${file}`);
