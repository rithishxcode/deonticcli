//! Cross-language correctness vectors.
//!
//! `validate_vectors` pins the Rust implementation to the published file in
//! `vectors/merkle_vectors.json`; the same file is checked by
//! `vectors/verify.ts` (TypeScript) and `AttestationRegistry.leafHash` /
//! `verifyInclusion` (Solidity). Regenerate after an intentional consensus
//! change with:
//!
//! ```sh
//! REGEN_VECTORS=1 cargo test -p attestation-core --test vectors
//! ```

use attestation_core::{canonicalize, merkle_proof, merkle_root, verify_proof, Entry};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize)]
struct ProofVector {
    entity_id: String,
    leaf: String,
    siblings: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct Vector {
    description: String,
    entries: Vec<Entry>,
    leaf_hashes: Vec<String>,
    root: String,
    proofs: Vec<ProofVector>,
}

fn vectors_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../vectors/merkle_vectors.json")
}

fn fixture_entries() -> Vec<Entry> {
    canonicalize(vec![
        Entry {
            entity_id: "cust_001".into(),
            asset: "USDC".into(),
            amount: 1_523_407_000,
            timestamp: 1_751_600_000,
        },
        Entry {
            entity_id: "cust_002".into(),
            asset: "USDC".into(),
            amount: 250_000_000_000,
            timestamp: 1_751_600_000,
        },
        Entry {
            entity_id: "cust_003".into(),
            asset: "USDC".into(),
            amount: 1,
            timestamp: 1_751_600_000,
        },
        Entry {
            entity_id: "cust_004".into(),
            asset: "USDC".into(),
            amount: 0,
            timestamp: 1_751_600_000,
        },
        // odd fifth entry exercises the promotion path
        Entry {
            entity_id: "cust_005".into(),
            asset: "USDC".into(),
            amount: 42_000_000,
            timestamp: 1_751_600_000,
        },
    ])
}

fn build_vector() -> Vector {
    let entries = fixture_entries();
    let root = merkle_root(&entries);
    Vector {
        description: "5 canonical entries (odd count exercises node promotion). \
                      leaf = keccak256(abi.encode(keccak256(entity_id), keccak256(asset), \
                      uint256 amount, uint256 timestamp)); pairs are sorted before hashing."
            .into(),
        leaf_hashes: entries.iter().map(|e| e.leaf_hash().to_string()).collect(),
        proofs: (0..entries.len())
            .map(|i| {
                let p = merkle_proof(&entries, i).unwrap();
                ProofVector {
                    entity_id: entries[i].entity_id.clone(),
                    leaf: p.leaf.to_string(),
                    siblings: p.siblings.iter().map(|s| s.to_string()).collect(),
                }
            })
            .collect(),
        root: root.to_string(),
        entries,
    }
}

#[test]
fn validate_vectors() {
    let path = vectors_path();
    let expected = build_vector();

    if std::env::var("REGEN_VECTORS").is_ok() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, serde_json::to_string_pretty(&expected).unwrap()).unwrap();
        return;
    }

    let published: Vector =
        serde_json::from_str(&std::fs::read_to_string(&path).expect(
            "vectors/merkle_vectors.json missing — run with REGEN_VECTORS=1 to generate",
        ))
        .unwrap();

    assert_eq!(published.entries, expected.entries, "fixture drift");
    assert_eq!(published.leaf_hashes, expected.leaf_hashes, "leaf hashing changed");
    assert_eq!(published.root, expected.root, "root derivation changed");

    // Every published proof must verify against the published root.
    for p in &published.proofs {
        let proof = attestation_core::MerkleProof {
            leaf: p.leaf.parse().unwrap(),
            siblings: p.siblings.iter().map(|s| s.parse().unwrap()).collect(),
            root: published.root.parse().unwrap(),
        };
        assert!(verify_proof(&proof), "proof for {} failed", p.entity_id);
    }
}
