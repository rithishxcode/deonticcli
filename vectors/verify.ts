/**
 * Independent TypeScript re-derivation of the Merkle vectors.
 *
 * Re-implements the full scheme from scratch (leaf encoding, sorted-pair
 * hashing, odd-node promotion) against vectors/merkle_vectors.json, so
 * agreement with the Rust implementation is meaningful rather than shared
 * code agreeing with itself.
 *
 * Run:  npx tsx vectors/verify.ts        (or: npm i viem && npx tsx ...)
 */

import { keccak256, encodeAbiParameters, concat, toHex, type Hex } from "viem";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

interface Entry {
  entity_id: string;
  asset: string;
  amount: number | string;
  timestamp: number;
}

interface Vector {
  description: string;
  entries: Entry[];
  leaf_hashes: Hex[];
  root: Hex;
  proofs: { entity_id: string; leaf: Hex; siblings: Hex[] }[];
}

function leafHash(e: Entry): Hex {
  return keccak256(
    encodeAbiParameters(
      [{ type: "bytes32" }, { type: "bytes32" }, { type: "uint256" }, { type: "uint256" }],
      [
        keccak256(toHex(e.entity_id)),
        keccak256(toHex(e.asset)),
        BigInt(e.amount),
        BigInt(e.timestamp),
      ],
    ),
  );
}

function hashPair(a: Hex, b: Hex): Hex {
  const [lo, hi] = a.toLowerCase() <= b.toLowerCase() ? [a, b] : [b, a];
  return keccak256(concat([lo, hi]));
}

function rootFromLeaves(leaves: Hex[]): Hex {
  if (leaves.length === 0) return keccak256("0x");
  let level = leaves;
  while (level.length > 1) {
    const next: Hex[] = [];
    for (let i = 0; i < level.length; i += 2) {
      next.push(i + 1 < level.length ? hashPair(level[i], level[i + 1]) : level[i]);
    }
    level = next;
  }
  return level[0];
}

function verifyProof(leaf: Hex, siblings: Hex[], root: Hex): boolean {
  let acc = leaf;
  for (const s of siblings) acc = hashPair(acc, s);
  return acc.toLowerCase() === root.toLowerCase();
}

const vectorsPath = join(dirname(fileURLToPath(import.meta.url)), "merkle_vectors.json");
const vector: Vector = JSON.parse(readFileSync(vectorsPath, "utf8"));

let failures = 0;
const check = (name: string, ok: boolean) => {
  console.log(`${ok ? "PASS" : "FAIL"}  ${name}`);
  if (!ok) failures++;
};

vector.entries.forEach((entry, i) => {
  check(
    `leaf hash ${entry.entity_id}`,
    leafHash(entry).toLowerCase() === vector.leaf_hashes[i].toLowerCase(),
  );
});

check(
  "merkle root",
  rootFromLeaves(vector.entries.map(leafHash)).toLowerCase() === vector.root.toLowerCase(),
);

for (const p of vector.proofs) {
  check(`inclusion proof ${p.entity_id}`, verifyProof(p.leaf, p.siblings, vector.root));
}

if (failures > 0) {
  console.error(`\n${failures} vector(s) failed`);
  process.exit(1);
}
console.log("\nAll vectors verified independently in TypeScript.");
