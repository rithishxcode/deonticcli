# Attestation Report — ❌ DISCREPANCY

Ledger state and on-chain state compared at Base block **48397078** (2026-07-09T07:51:43+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0xdd9b362f2cc8c3753a915b870fe7d1d6e904b69db865137ee0270dcbb1cd5be9` |
| Chain Merkle root | `0xbc5603e3044ac59d1810d375d886da8c6328b3bbce0d75fa5a17eb1f52d4eef4` |
| Match result root | `0x6bad2ca16599332d45c971d209afcf45cb6981a687675c23b0441b36f6338382` |
| Block number | 48397078 |
| Block timestamp | 1783583503 (2026-07-09T07:51:43+00:00) |
| Match mode | Aggregate |
| Chain ID (EIP-712 domain) | 8453 |
| Signer | `0x4E902Cc413AB0Ed8B9852eFFbf4E5132edF7C0Ad` |
| Signature | `0x858e3196a961911696ea82efb01907abf422f61800bd25a82491cdcb752b9dc035e9c0f8739f72b256d97f8611f9eadf6328f282d69f53a4f74695c9f2ca36101c` |

## Totals

| | USDC |
|---|---|
| Ledger total | 783092.653673 |
| Chain total | 807378.483673 |
| Delta (chain − ledger) | 24285.83 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
