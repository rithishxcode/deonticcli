# Attestation Report — ✅ MATCHED

Ledger state and on-chain state compared at Base block **21500000** (2025-07-04T03:33:20+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0xadbd27eec04142915cd7951c0aa63dc260c0d6a6414dd42bbb0ec967232752a6` |
| Chain Merkle root | `0x657015d34d59b846223b3c50e643b9a3a3cd12294445d2a67d421fc855f04fdb` |
| Match result root | `0x0b5d5c86fde5bb972ea826a70699f2fee011a550a82cf0b0f852b3b578f29846` |
| Block number | 21500000 |
| Block timestamp | 1751600000 (2025-07-04T03:33:20+00:00) |
| Match mode | Aggregate |
| Chain ID (EIP-712 domain) | 84532 |
| Signer | `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` |
| Signature | `0xfd29a8eeaa05704a3cdf6892eca76a062902cbece36e89cb7e746d1d7d13e9db440252eb6afc498e4ca8a425952337e2216e6f25d087e888dfd1db392af010551b` |

## Totals

| | USDC |
|---|---|
| Ledger total | 251523.407001 |
| Chain total | 251523.407001 |
| Delta (chain − ledger) | 0 |

## How to verify

1. Re-read the wallet set's USDC balances at the stated block height from any Base archive node.
2. Normalize both sources (6-decimal base units, entries sorted by all leaf fields) and re-derive both Merkle roots (keccak256 leaves, sorted-pair hashing).
3. Recompute the match result root, then the EIP-712 hash of the attestation fields, and recover the signer from the signature above.

Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`
