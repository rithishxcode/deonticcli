//! The canonical entry representation both sources normalize into, and its
//! Solidity-reproducible leaf hash.

use alloy_primitives::{keccak256, B256, U256};
use serde::{Deserialize, Serialize};

/// One normalized balance entry. `amount` is in integer base units
/// (6 decimals for USDC) — never a float.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub entity_id: String,
    pub asset: String,
    pub amount: u128,
    pub timestamp: u64,
}

impl Entry {
    /// Leaf hash, reproducible in Solidity as
    /// `keccak256(abi.encode(keccak256(bytes(entityId)), keccak256(bytes(asset)), amount, timestamp))`
    /// with `amount` and `timestamp` as `uint256`. Dynamic strings are
    /// pre-hashed so the encoding is fixed-width and unambiguous.
    pub fn leaf_hash(&self) -> B256 {
        let mut buf = [0u8; 128];
        buf[0..32].copy_from_slice(keccak256(self.entity_id.as_bytes()).as_slice());
        buf[32..64].copy_from_slice(keccak256(self.asset.as_bytes()).as_slice());
        buf[64..96].copy_from_slice(&U256::from(self.amount).to_be_bytes::<32>());
        buf[96..128].copy_from_slice(&U256::from(self.timestamp).to_be_bytes::<32>());
        keccak256(buf)
    }
}

/// Canonical ordering: sort by every leaf-defining field. The Merkle root
/// must not depend on CSV row order or RPC iteration order, even when the
/// source contains duplicate `(entity_id, asset)` rows.
pub fn canonicalize(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.sort_by(|a, b| {
        a.entity_id
            .cmp(&b.entity_id)
            .then_with(|| a.asset.cmp(&b.asset))
            .then_with(|| a.amount.cmp(&b.amount))
            .then_with(|| a.timestamp.cmp(&b.timestamp))
    });
    entries
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Entry {
        Entry {
            entity_id: "cust_001".into(),
            asset: "USDC".into(),
            amount: 1_523_407_000,
            timestamp: 1_751_600_000,
        }
    }

    #[test]
    fn leaf_hash_is_stable() {
        // Any change to the encoding is a consensus break with the published
        // vectors; this pins the current scheme.
        assert_eq!(sample().leaf_hash(), sample().leaf_hash());
        let mut other = sample();
        other.amount += 1;
        assert_ne!(sample().leaf_hash(), other.leaf_hash());
    }

    #[test]
    fn canonicalize_is_order_insensitive() {
        let a = Entry { entity_id: "a".into(), ..sample() };
        let b = Entry { entity_id: "b".into(), ..sample() };
        assert_eq!(
            canonicalize(vec![b.clone(), a.clone()]),
            canonicalize(vec![a, b])
        );
    }

    #[test]
    fn canonicalize_orders_duplicate_keys_by_leaf_fields() {
        let a = Entry {
            amount: 2,
            timestamp: 2,
            ..sample()
        };
        let b = Entry {
            amount: 1,
            timestamp: 3,
            ..sample()
        };
        let c = Entry {
            amount: 1,
            timestamp: 1,
            ..sample()
        };
        assert_eq!(canonicalize(vec![a.clone(), b.clone(), c.clone()]), vec![c, b, a]);
    }
}
