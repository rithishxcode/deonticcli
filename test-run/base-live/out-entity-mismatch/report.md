# Attestation Report — ❌ DISCREPANCY

Ledger state and on-chain state compared at Base block **48399100** (2026-07-09T08:59:07+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0x9c77ca66d2858dd077837408495b334d4e580c905707a9f3129496dfd0dcf7f6` |
| Chain Merkle root | `0xbf7d4e18e6531482ca81917344162d2df54266b5a9925642fec8e176d86d825c` |
| Match result root | `0x50f29ee3141cde094aa30ab363588b7806bd0b65020970acf2ba950ae651ab66` |
| Block number | 48399100 |
| Block timestamp | 1783587547 (2026-07-09T08:59:07+00:00) |
| Match mode | Entity |
| Chain ID (EIP-712 domain) | 8453 |
| Signer | `0x4E902Cc413AB0Ed8B9852eFFbf4E5132edF7C0Ad` |
| Signature | `0x1c4e9b9e2eb2203d7a81df27039594be198c8f27f229ccebcd96814446872a525a9bffefc3adb82c2058dfcb2defa7cbdd917757150694d4654dd011cca7b9d51c` |

## Totals

| | USDC |
|---|---|
| Ledger total | 1211787.193828 |
| Chain total | 1225689.653882 |
| Delta (chain − ledger) | 13902.460054 |

## Discrepancies (1)

| Entity | Asset | Ledger | Chain | Delta |
|---|---|---|---|---|
| cust_002 | USDC | 350000 | 363902.460054 | 13902.460054 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
