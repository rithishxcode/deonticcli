# Security Fixes

This file summarizes the vulnerabilities found in the source review and the
changes made to address them.

## Issues Fixed

| Issue | Risk | Fix |
|---|---|---|
| `verify` accepted any self-signed report | A malicious report signed by an arbitrary key could be reported as verified | `attest verify` now requires `--expected-signer`, and signature verification succeeds only when the recovered signer and report signer match that trusted address |
| Match result fields were not signed | Totals, discrepancy details, and mode could be modified without breaking the signature | Added `match_result_root` to the signed EIP-712 `Attestation` payload and verify it against the serialized report match result |
| Match summary could diverge from detailed match result | `matched` or `discrepancy_count` could disagree with the signed match details | Signing and verification now ensure the attestation summary matches the full match result |
| Amount totals and deltas used unchecked arithmetic | Extreme or malicious inputs could panic in debug builds or wrap in release builds | Replaced unchecked sums, per-entity additions, and `u128 as i128` delta casts with checked arithmetic and explicit `MatchError` failures |
| Canonical ordering ignored duplicate leaf fields | Duplicate `(entity_id, asset)` rows could produce order-dependent Merkle roots | Canonicalization now sorts by all leaf-defining fields: `entity_id`, `asset`, `amount`, and `timestamp` |
| Offline snapshots treated missing wallets as zero | Truncated snapshots could omit wallets and still verify as if those wallets had zero balance | Snapshot reads now fail with `SnapshotMissingWallet` when a wallet from the wallet set is absent |
| On-chain anchors were open to anyone | Registry presence alone could be mistaken for an authorized attestation | `AttestationRegistry` now has an owner-managed authorized submitter allowlist, and `anchor` requires an authorized submitter |

## Files Changed

- `crates/report/src/lib.rs`: added signed `match_result_root`, expected-signer verification, match-result consistency checks, and tests for tampering and wrong signer rejection.
- `crates/cli/src/main.rs`: requires `--expected-signer` for `attest verify`, includes `match_result_root` when signing, and propagates checked matching errors.
- `crates/core/src/matching.rs`: changed matching to return `Result<MatchResult, MatchError>` and added checked arithmetic.
- `crates/core/src/entry.rs`: made canonical ordering deterministic for duplicate keys by including all leaf fields.
- `crates/chain-reader/src/lib.rs`: made missing snapshot wallets an explicit error.
- `contracts/AttestationRegistry.sol`: added owner, authorized submitter management, and authorization enforcement on `anchor`.
- `README.md`: updated verification examples, signed-field documentation, canonicalization language, and registry authorization notes.
- `examples/sample-report.json` and `examples/sample-report.md`: updated the sample artifact shape, match result root, signature, and verification instructions.

## Verification Notes

- `cargo fmt` could not run because `rustfmt` is not installed for the active toolchain.
- Full Cargo tests were attempted, but local Cargo test/check commands did not complete in this environment after several minutes. `cargo metadata --no-deps --format-version 1` completed successfully.
- The sample report's new EIP-712 signature was regenerated with local `ox`/`@noble` crypto packages using the existing sample report values and the repository's test private key.
