# Attestation Report — ✅ MATCHED

Ledger state and on-chain state compared at Base block **22000000** (2025-07-05T07:20:00+00:00), committed to Merkle roots and signed under EIP-712.

## Commitment

| Field | Value |
|---|---|
| Ledger Merkle root | `0x8a079c80119c606a60e6a6e2da745dcbe027a16324a10c0d7e8f532edd0804f2` |
| Chain Merkle root | `0x8a079c80119c606a60e6a6e2da745dcbe027a16324a10c0d7e8f532edd0804f2` |
| Match result root | `0x244befa87c3f611066c8374439316ed4f8cbf566cbedfb8de815a100dd823ca9` |
| Block number | 22000000 |
| Block timestamp | 1751700000 (2025-07-05T07:20:00+00:00) |
| Match mode | Entity |
| Chain ID (EIP-712 domain) | 84532 |
| Signer | `0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266` |
| Signature | `0x209da9f73df041464382cfd57ba1aacd13b018cdee155fc061a191b9defb932e4e59dd8967d7137e315cc50ec78a504e095dc6a4681f9671753f188855c9997b1b` |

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
