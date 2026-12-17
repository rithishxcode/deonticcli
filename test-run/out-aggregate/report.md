# Attestation Report — ✅ MATCHED

Ledger state and on-chain state compared at Base block **22000000** (2025-07-05T07:20:00+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0x8a079c80119c606a60e6a6e2da745dcbe027a16324a10c0d7e8f532edd0804f2` |
| Chain Merkle root | `0x3c7bdeb2c716184f4ae0d641d7ea6754dd79b396cd5291d79d093c500d3ff8c6` |
| Match result root | `0xc0a51e7a77f42a8de2efc6242e163bb71676b264b93e4c81a03134cc350c01a6` |
| Block number | 22000000 |
| Block timestamp | 1751700000 (2025-07-05T07:20:00+00:00) |
| Match mode | Aggregate |
| Chain ID (EIP-712 domain) | 84532 |
| Signer | `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` |
| Signature | `0x07fc7cc4b273a1c107f8b10914d4ba8edacbcc66da40769aaac0b4e4f8d22f6c32634bcad679c6c5f86ddb2989f263bd09c5e8611eb5ff49b8b55d13021cea2e1c` |

## Totals

| | USDC |
|---|---|
| Ledger total | 3575.75 |
| Chain total | 3575.75 |
| Delta (chain − ledger) | 0 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
