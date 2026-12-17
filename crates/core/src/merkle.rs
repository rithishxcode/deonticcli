//! Keccak256 Merkle tree with OpenZeppelin-compatible sorted-pair hashing.
//!
//! Pairs are hashed as `keccak256(min(a,b) || max(a,b))`, so proofs verify
//! with OpenZeppelin's `MerkleProof.verify` on-chain. An odd node at any
//! level is promoted unchanged to the next level (no duplication — duplicating
//! the last leaf lets an attacker forge a second preimage for the root).
//! The empty tree commits to `keccak256("")`.

use crate::entry::Entry;
use alloy_primitives::{keccak256, B256};
use serde::{Deserialize, Serialize};

/// Inclusion proof for a single leaf, verifiable without the full tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleProof {
    pub leaf: B256,
    pub siblings: Vec<B256>,
    pub root: B256,
}

fn hash_pair(a: B256, b: B256) -> B256 {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let mut buf = [0u8; 64];
    buf[..32].copy_from_slice(lo.as_slice());
    buf[32..].copy_from_slice(hi.as_slice());
    keccak256(buf)
}

fn empty_root() -> B256 {
    keccak256([])
}

/// Root over already-canonicalized entries. Callers must sort with
/// [`crate::entry::canonicalize`] first if the input order is not meaningful.
pub fn merkle_root(entries: &[Entry]) -> B256 {
    let leaves: Vec<B256> = entries.iter().map(Entry::leaf_hash).collect();
    root_from_leaves(&leaves)
}

pub fn root_from_leaves(leaves: &[B256]) -> B256 {
    if leaves.is_empty() {
        return empty_root();
    }
    let mut level = leaves.to_vec();
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| {
                if pair.len() == 2 {
                    hash_pair(pair[0], pair[1])
                } else {
                    pair[0]
                }
            })
            .collect();
    }
    level[0]
}

/// Inclusion proof for `entries[index]`.
pub fn merkle_proof(entries: &[Entry], index: usize) -> Option<MerkleProof> {
    if index >= entries.len() {
        return None;
    }
    let leaves: Vec<B256> = entries.iter().map(Entry::leaf_hash).collect();
    let leaf = leaves[index];
    let mut siblings = Vec::new();
    let mut level = leaves;
    let mut pos = index;
    while level.len() > 1 {
        let sibling = if pos % 2 == 0 { pos + 1 } else { pos - 1 };
        if sibling < level.len() {
            siblings.push(level[sibling]);
        }
        level = level
            .chunks(2)
            .map(|pair| {
                if pair.len() == 2 {
                    hash_pair(pair[0], pair[1])
                } else {
                    pair[0]
                }
            })
            .collect();
        pos /= 2;
    }
    Some(MerkleProof {
        leaf,
        siblings,
        root: level[0],
    })
}

/// Verify an inclusion proof. Sorted-pair hashing means no position bits are
/// needed — identical to OpenZeppelin `MerkleProof.processProof`.
pub fn verify_proof(proof: &MerkleProof) -> bool {
    let mut acc = proof.leaf;
    for sibling in &proof.siblings {
        acc = hash_pair(acc, *sibling);
    }
    acc == proof.root
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(n: usize) -> Vec<Entry> {
        (0..n)
            .map(|i| Entry {
                entity_id: format!("cust_{i:03}"),
                asset: "USDC".into(),
                amount: 1_000_000 * (i as u128 + 1),
                timestamp: 1_751_600_000,
            })
            .collect()
    }

    #[test]
    fn single_leaf_root_is_the_leaf() {
        let e = entries(1);
        assert_eq!(merkle_root(&e), e[0].leaf_hash());
    }

    #[test]
    fn every_leaf_proves_inclusion() {
        // Odd counts exercise the promotion path.
        for n in [1usize, 2, 3, 5, 8, 13] {
            let e = entries(n);
            let root = merkle_root(&e);
            for i in 0..n {
                let proof = merkle_proof(&e, i).unwrap();
                assert_eq!(proof.root, root, "n={n} i={i}");
                assert!(verify_proof(&proof), "n={n} i={i}");
            }
        }
    }

    #[test]
    fn tampered_proof_fails() {
        let e = entries(5);
        let mut proof = merkle_proof(&e, 2).unwrap();
        proof.leaf = entries(6)[5].leaf_hash();
        assert!(!verify_proof(&proof));
    }

    #[test]
    fn root_changes_with_any_amount() {
        let a = entries(4);
        let mut b = a.clone();
        b[3].amount += 1;
        assert_ne!(merkle_root(&a), merkle_root(&b));
    }
}
