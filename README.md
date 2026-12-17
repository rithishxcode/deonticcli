# attestation-cli

Takes two inputs — a wallet set (on-chain state) and a ledger export (internal
state) — and produces a cryptographically signed report proving whether they
agree, at a specific block height, in a way any third party can independently
re-verify without trusting the tool's output or its author.

Incumbent reconciliation tools reconstruct journal entries after the fact.
This generates a **commitment**: Merkle roots over both normalized states,
signed under EIP-712, checkable by a stranger with an archive node.

## Install

```sh
cargo build --release        # single static binary at target/release/attest
```

## Quick start (offline demo)

```sh
export ATTEST_PRIVATE_KEY=0x...   # signing key; never passed on the command line

# Aggregate mode: omnibus custody wallet vs. sum of ledger liabilities
attest attest \
  --ledger examples/sample-ledger.csv \
  --wallets examples/wallets-omnibus.json \
  --mode aggregate \
  --snapshot examples/chain-snapshot.json \
  --chain-id 84532 \
  --out out/

# Anyone can re-verify the published report:
attest verify \
  --report out/report.json \
  --expected-signer 0x... \
  --ledger examples/sample-ledger.csv \
  --wallets examples/wallets-omnibus.json \
  --snapshot examples/chain-snapshot.json
```

Exit codes are CI-friendly. `attest attest`: 0 = matched, 1 = discrepancy or
error. `attest verify`: 0 = report authentic **and** `matched: true`, 1 =
verification failure (invalid signature, root mismatch, or error), 2 = report
authentic but recording a discrepancy (`matched: false`) — so a validly signed
discrepancy report still fails a shell gate. Pass `--allow-discrepancy` to
exit 0 on authenticity alone, ignoring the match outcome.

## Live reads from Base

```sh
attest attest \
  --ledger ledger.csv \
  --wallets wallets.json \
  --mode entity \
  --rpc-url https://mainnet.base.org \
  --block 48180097 \
  --chain-id 8453 \
  --out out/
```

Reads are `balanceOf` calls pinned to the block height — read-only, no gas.
Defaults to USDC on Base mainnet (`--usdc` to override; Base Sepolia address
in `attestation-chain-reader`).

## Matching modes

- **`--mode entity`** — one wallet per customer. The wallet set maps each
  address to an `entity_id`; balances are compared 1:1 and each mismatch is
  reported per entity.
- **`--mode aggregate`** — a single omnibus custody wallet (the realistic
  case for most stablecoin PSPs). The total chain balance is compared against
  the sum of ledger liabilities.

## Ledger format

CSV or JSON with `entity_id, asset, amount, timestamp`. Amounts are decimal
strings and are converted to 6-decimal integer base units; any value that
would lose precision is a **hard error**, never a silent rounding (on-chain
integer USDC vs. ledger floats is a real correctness bug source — guarded by
property tests).

## What gets signed

An EIP-712 `Attestation` struct (domain `AttestationCLI` v1, bound to the
chain id):

| field | meaning |
|---|---|
| `ledgerRoot` | Merkle root over normalized ledger entries |
| `chainRoot` | Merkle root over the normalized on-chain read |
| `blockNumber` / `blockTimestamp` | the block pin |
| `matchResultRoot` | commitment to the full serialized match result |
| `matched` / `discrepancyCount` | the reconciliation outcome |

Leaves are `keccak256(abi.encode(keccak256(entity_id), keccak256(asset),
uint256 amount, uint256 timestamp))`; pairs are hashed sorted
(OpenZeppelin-compatible), odd nodes are promoted. Entries are sorted by
all leaf-defining fields, so the root is independent of export row order even
when duplicate `(entity_id, asset)` rows are present.

Output: `report.json` (machine-readable) and `report.md` (the artifact you
publish). See `examples/sample-report.md`.

## Privacy option: single-entry proofs

```sh
attest proof --ledger ledger.csv --entity cust_002 > proof.json
attest proof --ledger ledger.csv --verify proof.json
```

Proves one entry is included in the committed root without exposing the rest
of the ledger. Proofs also verify on-chain via
`AttestationRegistry.verifyInclusion`.

## Cross-language verification vectors

`vectors/merkle_vectors.json` pins the hashing scheme across three
independent implementations — don't take our word for it:

- **Rust**: `cargo test -p attestation-core --test vectors`
- **TypeScript**: `cd vectors && npm install && npm run verify`
  (re-implements the scheme from scratch on viem primitives)
- **Solidity**: `contracts/AttestationRegistry.sol` — `leafHash` and
  `verifyInclusion` mirror the same scheme

Regenerate after an intentional consensus change:
`REGEN_VECTORS=1 cargo test -p attestation-core --test vectors`.

## Optional on-chain anchor

`contracts/AttestationRegistry.sol` stores `(ledgerRoot, chainRoot,
blockNumber, timestamp, submitter)`. Posting the roots upgrades the claim
from "trust our signature" to "verify the anchor on-chain yourself" — the
anchor's block timestamp is an immutable upper bound on when the commitment
existed. Anchoring is restricted to owner-authorized submitter addresses.

## Workspace layout

```
crates/
├── core/            # normalize, match, Merkle commitment — chain-agnostic
├── chain-reader/    # alloy Base client + offline snapshot reads
├── ledger-adapter/  # CSV/JSON parsing with precision-safe normalization
├── report/          # EIP-712 signing, JSON + Markdown output
└── cli/             # `attest` binary
contracts/           # optional on-chain anchor
vectors/             # cross-language correctness vectors (Rust/TS/Solidity)
examples/            # sample ledger, wallet sets, snapshot, published report
```
