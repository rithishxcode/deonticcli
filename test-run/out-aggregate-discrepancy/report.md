# Attestation Report — ❌ DISCREPANCY

Ledger state and on-chain state compared at Base block **22000000** (2025-07-05T07:20:00+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0x09ba0b4b74d81720b85e62c5cd707cb40bc3e8941c1a1fab913f5a739a04f827` |
| Chain Merkle root | `0x3c7bdeb2c716184f4ae0d641d7ea6754dd79b396cd5291d79d093c500d3ff8c6` |
| Match result root | `0x61aa01d231d322eb6bf4296fc0a0f8fa210cc7f07269a3bf51b50f70eaa4594d` |
| Block number | 22000000 |
| Block timestamp | 1751700000 (2025-07-05T07:20:00+00:00) |
| Match mode | Aggregate |
| Chain ID (EIP-712 domain) | 84532 |
| Signer | `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` |
| Signature | `0x572b743949e86c342e639fd592064947ac0471ecc99e06e2cfa8ceb540b9e0656ad9bb7c64a8df82a11eae999d6e3549bbfd37aa9d4821aff7c1549736bcd4d41c` |

## Totals

| | USDC |
|---|---|
| Ledger total | 3625.75 |
| Chain total | 3575.75 |
| Delta (chain − ledger) | -50 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
