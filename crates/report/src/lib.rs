//! Signed attestation reports: EIP-712 payload, JSON artifact, Markdown
//! artifact, and independent verification of a published report.

use alloy::signers::local::PrivateKeySigner;
use alloy::signers::SignerSync;
use alloy_primitives::{Address, Signature, B256, U256};
use alloy_sol_types::{eip712_domain, sol, Eip712Domain, SolStruct};
use attestation_core::{format_base_units, MatchResult, USDC_DECIMALS};
use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

sol! {
    /// The signed commitment. Mirrored by AttestationRegistry.sol and the
    /// TypeScript verifier — changing a field type is a consensus break.
    struct Attestation {
        bytes32 ledgerRoot;
        bytes32 chainRoot;
        bytes32 matchResultRoot;
        uint256 blockNumber;
        uint256 blockTimestamp;
        bool matched;
        uint256 discrepancyCount;
    }
}

pub fn domain(chain_id: u64) -> Eip712Domain {
    eip712_domain! {
        name: "AttestationCLI",
        version: "1",
        chain_id: chain_id,
    }
}

#[derive(Debug, Error)]
pub enum ReportError {
    #[error("invalid private key: {0}")]
    BadKey(String),
    #[error("signing failed: {0}")]
    Signing(String),
    #[error("attestation summary does not match the report match result")]
    MatchResultMismatch,
    #[error("invalid signature encoding: {0}")]
    BadSignature(String),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
}

/// The core signed fields, serde-friendly mirror of the sol struct.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttestationBody {
    pub ledger_root: B256,
    pub chain_root: B256,
    pub match_result_root: B256,
    pub block_number: u64,
    pub block_timestamp: u64,
    pub matched: bool,
    pub discrepancy_count: u64,
}

impl AttestationBody {
    fn to_sol(&self) -> Attestation {
        Attestation {
            ledgerRoot: self.ledger_root,
            chainRoot: self.chain_root,
            matchResultRoot: self.match_result_root,
            blockNumber: U256::from(self.block_number),
            blockTimestamp: U256::from(self.block_timestamp),
            matched: self.matched,
            discrepancyCount: U256::from(self.discrepancy_count),
        }
    }

    pub fn signing_hash(&self, chain_id: u64) -> B256 {
        self.to_sol().eip712_signing_hash(&domain(chain_id))
    }
}

pub fn match_result_root(match_result: &MatchResult) -> Result<B256, ReportError> {
    Ok(alloy_primitives::keccak256(serde_json::to_vec(match_result)?))
}

fn attestation_matches_result(
    body: &AttestationBody,
    match_result: &MatchResult,
) -> Result<bool, ReportError> {
    Ok(body.match_result_root == match_result_root(match_result)?
        && body.matched == match_result.matched
        && body.discrepancy_count == match_result.discrepancies.len() as u64)
}

/// The full machine-readable report artifact (`report.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub version: String,
    pub chain_id: u64,
    pub attestation: AttestationBody,
    #[serde(rename = "match")]
    pub match_result: MatchResult,
    pub signer: Address,
    /// 65-byte ECDSA signature over the EIP-712 hash, 0x-prefixed.
    pub signature: String,
    pub generated_at: DateTime<Utc>,
}

/// Sign an attestation and assemble the report.
pub fn sign_report(
    body: AttestationBody,
    match_result: MatchResult,
    chain_id: u64,
    private_key: &str,
) -> Result<Report, ReportError> {
    let signer: PrivateKeySigner = private_key
        .trim()
        .parse()
        .map_err(|e| ReportError::BadKey(format!("{e}")))?;
    if !attestation_matches_result(&body, &match_result)? {
        return Err(ReportError::MatchResultMismatch);
    }
    let hash = body.signing_hash(chain_id);
    let signature = signer
        .sign_hash_sync(&hash)
        .map_err(|e| ReportError::Signing(e.to_string()))?;
    Ok(Report {
        version: "1".into(),
        chain_id,
        attestation: body,
        match_result,
        signer: signer.address(),
        signature: format!("0x{}", hex::encode(signature.as_bytes())),
        generated_at: Utc::now(),
    })
}

/// Outcome of re-checking a published report. Each field is independently
/// meaningful; `signature_valid` alone only proves who signed, not that the
/// roots are honest — callers re-derive roots and compare via `roots_match`.
#[derive(Debug, Serialize)]
pub struct Verification {
    pub signature_valid: bool,
    pub signer_matches_expected: bool,
    pub match_result_matches: bool,
    pub recovered_signer: Option<Address>,
    pub ledger_root_matches: Option<bool>,
    pub chain_root_matches: Option<bool>,
}

/// Verify the report's signature: recover the signer from the EIP-712 hash
/// and compare with the trusted expected signer.
pub fn verify_signature(
    report: &Report,
    expected_signer: Address,
) -> Result<Verification, ReportError> {
    let sig_hex = report
        .signature
        .strip_prefix("0x")
        .unwrap_or(&report.signature);
    let sig_bytes = hex::decode(sig_hex).map_err(|e| ReportError::BadSignature(e.to_string()))?;
    let signature = Signature::try_from(sig_bytes.as_slice())
        .map_err(|e| ReportError::BadSignature(e.to_string()))?;
    let hash = report.attestation.signing_hash(report.chain_id);
    let recovered = signature.recover_address_from_prehash(&hash).ok();
    let signer_matches_expected =
        recovered == Some(expected_signer) && report.signer == expected_signer;
    let match_result_matches =
        attestation_matches_result(&report.attestation, &report.match_result)?;
    Ok(Verification {
        signature_valid: signer_matches_expected && match_result_matches,
        signer_matches_expected,
        match_result_matches,
        recovered_signer: recovered,
        ledger_root_matches: None,
        chain_root_matches: None,
    })
}

/// Render the human-readable artifact (`report.md`).
pub fn render_markdown(report: &Report) -> String {
    let a = &report.attestation;
    let m = &report.match_result;
    let status = if a.matched {
        "✅ MATCHED"
    } else {
        "❌ DISCREPANCY"
    };
    let block_time = Utc
        .timestamp_opt(a.block_timestamp as i64, 0)
        .single()
        .map(|t| t.to_rfc3339())
        .unwrap_or_else(|| a.block_timestamp.to_string());

    let mut md = String::new();
    md.push_str(&format!("# Attestation Report — {status}\n\n"));
    md.push_str(&format!(
        "Ledger state and on-chain state compared at Base block **{}** \
         ({block_time}), committed to Merkle roots and signed under EIP-712.\n\n",
        a.block_number
    ));

    md.push_str("## Commitment\n\n");
    md.push_str("| Field | Value |\n|---|---|\n");
    md.push_str(&format!("| Ledger Merkle root | `{}` |\n", a.ledger_root));
    md.push_str(&format!("| Chain Merkle root | `{}` |\n", a.chain_root));
    md.push_str(&format!("| Match result root | `{}` |\n", a.match_result_root));
    md.push_str(&format!("| Block number | {} |\n", a.block_number));
    md.push_str(&format!("| Block timestamp | {} ({block_time}) |\n", a.block_timestamp));
    md.push_str(&format!("| Match mode | {:?} |\n", m.mode));
    md.push_str(&format!("| Chain ID (EIP-712 domain) | {} |\n", report.chain_id));
    md.push_str(&format!("| Signer | `{}` |\n", report.signer));
    md.push_str(&format!("| Signature | `{}` |\n\n", report.signature));

    md.push_str("## Totals\n\n");
    md.push_str("| | USDC |\n|---|---|\n");
    md.push_str(&format!(
        "| Ledger total | {} |\n",
        format_base_units(m.ledger_total, USDC_DECIMALS)
    ));
    md.push_str(&format!(
        "| Chain total | {} |\n",
        format_base_units(m.chain_total, USDC_DECIMALS)
    ));
    let delta_str = if m.aggregate_delta < 0 {
        format!("-{}", format_base_units(m.aggregate_delta.unsigned_abs(), USDC_DECIMALS))
    } else {
        format_base_units(m.aggregate_delta as u128, USDC_DECIMALS)
    };
    md.push_str(&format!("| Delta (chain − ledger) | {delta_str} |\n\n"));

    if !m.discrepancies.is_empty() {
        md.push_str(&format!("## Discrepancies ({})\n\n", m.discrepancies.len()));
        md.push_str("| Entity | Asset | Ledger | Chain | Delta |\n|---|---|---|---|---|\n");
        for d in &m.discrepancies {
            let delta = if d.delta < 0 {
                format!("-{}", format_base_units(d.delta.unsigned_abs(), USDC_DECIMALS))
            } else {
                format_base_units(d.delta as u128, USDC_DECIMALS)
            };
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                d.entity_id,
                d.asset,
                format_base_units(d.ledger_amount, USDC_DECIMALS),
                format_base_units(d.chain_amount, USDC_DECIMALS),
                delta,
            ));
        }
        md.push('\n');
    }

    md.push_str("## How to verify\n\n");
    md.push_str(
        "1. Re-read the wallet set's USDC balances at the stated block height \
         from any Base archive node.\n\
         2. Normalize both sources (6-decimal base units, entries sorted by \
         all leaf fields) and re-derive both Merkle roots \
         (keccak256 leaves, sorted-pair hashing).\n\
         3. Recompute the match result root, then the EIP-712 hash of the \
         attestation fields, and recover the signer from the signature above.\n\n\
         Or run: `attest verify --report report.json --expected-signer <0x...> --ledger <ledger file>`\n",
    );
    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use attestation_core::{MatchMode, MatchResult};

    // anvil's well-known dev key #0 — test-only.
    const TEST_KEY: &str = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
    const TEST_ADDR: &str = "0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266";

    fn body_for(match_result: &MatchResult) -> AttestationBody {
        AttestationBody {
            ledger_root: B256::repeat_byte(0x11),
            chain_root: B256::repeat_byte(0x22),
            match_result_root: match_result_root(match_result).unwrap(),
            block_number: 1_000_000,
            block_timestamp: 1_751_600_000,
            matched: match_result.matched,
            discrepancy_count: match_result.discrepancies.len() as u64,
        }
    }

    fn match_result() -> MatchResult {
        MatchResult {
            mode: MatchMode::Aggregate,
            matched: true,
            ledger_total: 300_000_000,
            chain_total: 300_000_000,
            aggregate_delta: 0,
            discrepancies: vec![],
        }
    }

    #[test]
    fn sign_then_verify_roundtrip() {
        let mr = match_result();
        let expected = TEST_ADDR.parse::<Address>().unwrap();
        let report = sign_report(body_for(&mr), mr, 8453, TEST_KEY).unwrap();
        assert_eq!(report.signer, expected);
        let v = verify_signature(&report, expected).unwrap();
        assert!(v.signature_valid);
        assert_eq!(v.recovered_signer, Some(report.signer));
    }

    #[test]
    fn tampered_field_breaks_signature() {
        let mr = match_result();
        let mut report = sign_report(body_for(&mr), mr, 8453, TEST_KEY).unwrap();
        report.attestation.matched = false;
        let v = verify_signature(&report, TEST_ADDR.parse::<Address>().unwrap()).unwrap();
        assert!(!v.signature_valid);
    }

    #[test]
    fn signing_hash_binds_chain_id() {
        let mr = match_result();
        assert_ne!(
            body_for(&mr).signing_hash(8453),
            body_for(&mr).signing_hash(84532)
        );
    }

    #[test]
    fn report_json_roundtrip() {
        let mr = match_result();
        let report = sign_report(body_for(&mr), mr, 8453, TEST_KEY).unwrap();
        let json = serde_json::to_string_pretty(&report).unwrap();
        let back: Report = serde_json::from_str(&json).unwrap();
        assert!(verify_signature(&back, TEST_ADDR.parse::<Address>().unwrap())
            .unwrap()
            .signature_valid);
    }

    #[test]
    fn wrong_expected_signer_fails_verification() {
        let mr = match_result();
        let report = sign_report(body_for(&mr), mr, 8453, TEST_KEY).unwrap();
        let wrong: Address = "0x0000000000000000000000000000000000000012"
            .parse()
            .unwrap();
        let v = verify_signature(&report, wrong).unwrap();
        assert!(!v.signature_valid);
        assert!(!v.signer_matches_expected);
    }

    #[test]
    fn tampered_match_result_breaks_verification() {
        let mr = match_result();
        let mut report = sign_report(body_for(&mr), mr, 8453, TEST_KEY).unwrap();
        report.match_result.ledger_total += 1;
        let v = verify_signature(&report, TEST_ADDR.parse::<Address>().unwrap()).unwrap();
        assert!(!v.signature_valid);
        assert!(!v.match_result_matches);
    }

    #[test]
    fn markdown_renders_discrepancies() {
        let mut mr = match_result();
        mr.matched = false;
        mr.discrepancies.push(attestation_core::Discrepancy {
            entity_id: "cust_b".into(),
            asset: "USDC".into(),
            ledger_amount: 200_000_000,
            chain_amount: 150_000_000,
            delta: -50_000_000,
        });
        let mut b = body_for(&mr);
        b.matched = false;
        b.discrepancy_count = 1;
        b.match_result_root = match_result_root(&mr).unwrap();
        let report = sign_report(b, mr, 8453, TEST_KEY).unwrap();
        let md = render_markdown(&report);
        assert!(md.contains("DISCREPANCY"));
        assert!(md.contains("cust_b"));
        assert!(md.contains("-50"));
    }
}
