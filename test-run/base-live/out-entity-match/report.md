# Attestation Report — ✅ MATCHED

Ledger state and on-chain state compared at Base block **48399100** (2026-07-09T08:59:07+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0xbf7d4e18e6531482ca81917344162d2df54266b5a9925642fec8e176d86d825c` |
| Chain Merkle root | `0xbf7d4e18e6531482ca81917344162d2df54266b5a9925642fec8e176d86d825c` |
| Match result root | `0x47d52754f3684d50bd42f940f3a3afdf8fb92d003840bd907be4e73cd57d9ca2` |
| Block number | 48399100 |
| Block timestamp | 1783587547 (2026-07-09T08:59:07+00:00) |
| Match mode | Entity |
| Chain ID (EIP-712 domain) | 8453 |
| Signer | `0x4E902Cc413AB0Ed8B9852eFFbf4E5132edF7C0Ad` |
| Signature | `0x8b13ddeff9b954334fac9d2d7032e74ff0be68ca440d8f4494ae8270f5aa0d33647e3030ff982b9a203ba08acd077859bc95aa2a0efde3896ccc36b9758728511c` |

## Totals

| | USDC |
|---|---|
| Ledger total | 1225689.653882 |
| Chain total | 1225689.653882 |
| Delta (chain − ledger) | 0 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
