# Attestation Report — ✅ MATCHED

Ledger state and on-chain state compared at Base block **48397078** (2026-07-09T07:51:43+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0x7a666bb7bae1dfb4920586bd1298b739f28006358e99cfc3d336d2056d20efb7` |
| Chain Merkle root | `0xbc5603e3044ac59d1810d375d886da8c6328b3bbce0d75fa5a17eb1f52d4eef4` |
| Match result root | `0x620eb0d488740e2f60e10553c2b4410779e82550bb4e37e6a381fff61758c2a2` |
| Block number | 48397078 |
| Block timestamp | 1783583503 (2026-07-09T07:51:43+00:00) |
| Match mode | Aggregate |
| Chain ID (EIP-712 domain) | 8453 |
| Signer | `0x4E902Cc413AB0Ed8B9852eFFbf4E5132edF7C0Ad` |
| Signature | `0x04f3425f3815ba45cfd9e6e3148f4816bbc3125fb387436ad8baf059feec4c4659db454ab3657f31961d5d15b662a048c53d1d24b9f1a86d42d3a652df05013f1b` |

## Totals

| | USDC |
|---|---|
| Ledger total | 807378.483673 |
| Chain total | 807378.483673 |
| Delta (chain − ledger) | 0 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
