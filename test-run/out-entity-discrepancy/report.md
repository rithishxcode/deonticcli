# Attestation Report — ❌ DISCREPANCY

Ledger state and on-chain state compared at Base block **22000000** (2025-07-05T07:20:00+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0x09ba0b4b74d81720b85e62c5cd707cb40bc3e8941c1a1fab913f5a739a04f827` |
| Chain Merkle root | `0x8a079c80119c606a60e6a6e2da745dcbe027a16324a10c0d7e8f532edd0804f2` |
| Match result root | `0x5c6bccfe9a58e6c83b4ab5cfa0fdaa65b1605154aa7be328c10dc754bf4e655d` |
| Block number | 22000000 |
| Block timestamp | 1751700000 (2025-07-05T07:20:00+00:00) |
| Match mode | Entity |
| Chain ID (EIP-712 domain) | 84532 |
| Signer | `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` |
| Signature | `0x243994949d535fef06e1174dca631917cf109047a1abc031d06fe857ae525c7e36e7cb6f58ec74348ee9f3bf60c292aebf5b16ac59efddbd1746586e8aaad81b1b` |

## Totals

| | USDC |
|---|---|
| Ledger total | 3625.75 |
| Chain total | 3575.75 |
| Delta (chain − ledger) | -50 |

## Discrepancies (1)

| Entity | Asset | Ledger | Chain | Delta |
|---|---|---|---|---|
| cust_003 | USDC | 125.25 | 75.25 | -50 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
