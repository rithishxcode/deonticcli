# Attestation CLI — architecture & tech stack

## What it does

Takes two inputs — a wallet set (on-chain state) and a ledger export (internal state) — and produces a cryptographically signed report proving whether they agree, at a specific block height, in a way any third party can independently re-verify without trusting the tool's output or its author.

This is not a new build. It's Deontic's existing Merkle verifier and EIP-712 signing pattern, repointed from bilateral obligation netting at a reconciliation/attestation use case. Roughly 60% of the components already exist in some form in the Deontic codebase.

---

## Pipeline

**1. On-chain reader** — reads USDC balances (or transfer events) for a wallet set from Base at a specified block height via RPC.

**2. Ledger adapter** — parses the operator's internal ledger export (CSV/JSON: entity_id, asset, amount, timestamp).

**3. Normalize & match** — canonicalizes both sources into a common representation, resolves decimal-precision mismatches (on-chain 6-decimal USDC vs. ledger floats — a real correctness bug source, worth guarding with property tests), and diffs them. Two matching modes:
- **Entity-level**: one wallet per customer, direct 1:1 comparison.
- **Aggregate/pooled**: single omnibus custody wallet vs. sum of ledger liabilities — the more realistic case for most stablecoin PSPs, who don't give each customer a dedicated address.

Output: a discrepancy list plus an aggregate delta.

**4. Merkle commitment** — builds a Merkle tree over the normalized ledger entries (leaf = `hash(entity_id, asset, amount, timestamp)`). The root is a commitment to ledger state at that instant. Same for the on-chain read. This is the layer that converts "we checked and it matched" into "here is a hash anyone can use to independently confirm we checked correctly" — the actual difference between reconciliation and attestation. It also opens a privacy option for later: prove a single entry is included via a Merkle proof without exposing the full ledger.

**5. Signed report** — an EIP-712 signed payload containing both roots, block height, timestamp, match result, and discrepancy count. Two output forms: machine-readable JSON (for future API or agent consumption) and a human-readable Markdown/PDF summary (the artifact you actually publish and send to operators).

**Optional 6th stage**: post the Merkle root in a small transaction on Base as an immutable timestamp anchor from an owner-authorized submitter. Cheap, and it upgrades the credibility claim from "trust our signature" to "verify the anchor on-chain yourself" — reuses the append-only-log/immutability-trigger pattern already in Deontic.

---

## Verification path (why this beats a matching engine)

Anyone — an auditor, a bank, an investor — can take the published report plus the Merkle proofs, independently re-read the chain at the stated block height, re-derive the root, and confirm the attestation without trusting your server or your word. Incumbent tools (Cryptio, Bitwave) reconstruct journal entries after the fact; this generates a commitment that's checkable by a stranger. That's the wedge.

---

## Tech stack

**Core: Rust** — matches the existing Deontic codebase and its cross-language test-vector pattern.

| Concern | Crate |
|---|---|
| CLI parsing | `clap` |
| Chain reads | `alloy-rs` (actively maintained; preferred over `ethers-rs` for new work) |
| Serialization | `serde` / `serde_json` |
| Hashing | `sha3` / `tiny-keccak` (Keccak256, compatible with EIP-712 and Merkle) |
| Merkle tree | reuse existing Deontic implementation, or `rs_merkle` |
| Ledger parsing | `csv` |
| EIP-712 signing | `ethers-signers` or the existing hand-rolled signer from Deontic |

**Chain**: Base Sepolia for the testnet demo, Base mainnet for reading real public wallet balances (read-only calls, no gas required).

**Optional on-chain anchor**: a small `AttestationRegistry.sol` contract storing `(root, timestamp, submitter)` with owner-managed submitter authorization — small surface, cheap to deploy, reuses the existing Hardhat setup and mock-USDC test harness.

**Cross-language verification vectors**: extend the existing Rust/TypeScript/Solidity correctness-vector pattern so the Merkle root can be independently re-derived in three implementations. This becomes a credibility feature in its own right — "don't take our word for it, verify the proof in three independent codebases."

**Distribution**: single static binary via `cargo build --release`, published to GitHub releases (or crates.io) for the open-source positioning that was the whole point of shipping this as a CLI rather than a hosted service.

---

## Suggested repo layout

```
attestation-cli/
├── crates/
│   ├── core/          # normalize, match, Merkle commitment — chain-agnostic
│   ├── chain-reader/   # alloy-rs Base client
│   ├── ledger-adapter/ # CSV/JSON parsing
│   ├── report/         # EIP-712 signing, JSON + Markdown output
│   └── cli/            # clap binary, wires it together
├── contracts/
│   └── AttestationRegistry.sol   # optional on-chain anchor
├── vectors/            # cross-language correctness vectors (Rust/TS/Solidity)
└── examples/
    └── sample-report.md          # the published artifact format
```

---
