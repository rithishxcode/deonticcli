//! Reads on-chain USDC state for a wallet set at a pinned block height.
//!
//! Two sources produce the identical normalized output:
//! - live RPC (`read_live`) — `balanceOf` calls pinned to the block
//! - snapshot file (`read_snapshot`) — a JSON capture, for offline demos,
//!   tests, and third-party re-verification without an archive node
//!
//! Chain entries use the entity_id from the wallet map (entity mode) or the
//! lowercase wallet address (aggregate mode), asset "USDC", and the block's
//! timestamp — so the chain-side Merkle root commits to *when* as well as
//! *what*.

use alloy::providers::{Provider, ProviderBuilder};
use alloy::sol;
use alloy_primitives::Address;
use attestation_core::{canonicalize, parse_to_base_units, Entry, USDC_DECIMALS};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use thiserror::Error;

/// USDC on Base mainnet.
pub const USDC_BASE_MAINNET: &str = "0x833589fCD6eDb6E08f4c7C32D4f71b54bdA02913";
/// USDC on Base Sepolia.
pub const USDC_BASE_SEPOLIA: &str = "0x036CbD53842c5426634e7929541eC2318f3dCF7e";

sol! {
    #[sol(rpc)]
    contract IERC20 {
        function balanceOf(address account) external view returns (uint256);
    }
}

#[derive(Debug, Error)]
pub enum ChainError {
    #[error("rpc error: {0}")]
    Rpc(String),
    #[error("invalid address {0:?}")]
    BadAddress(String),
    #[error("block {0} not found")]
    BlockNotFound(u64),
    #[error("balance for {0} overflows u128")]
    Overflow(Address),
    #[error("io error reading {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("snapshot parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("snapshot amount for {wallet}: {reason}")]
    SnapshotAmount { wallet: String, reason: String },
    #[error("snapshot is missing required wallet {0}")]
    SnapshotMissingWallet(String),
}

/// Wallet set: maps each wallet address to the entity it belongs to.
/// In aggregate mode entities are ignored and addresses stand for themselves.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletSet {
    pub wallets: BTreeMap<String, String>,
}

impl WalletSet {
    pub fn load(path: &Path) -> Result<Self, ChainError> {
        let data = std::fs::read_to_string(path).map_err(|source| ChainError::Io {
            path: path.display().to_string(),
            source,
        })?;
        Ok(serde_json::from_str(&data)?)
    }

    fn parsed(&self) -> Result<Vec<(Address, String)>, ChainError> {
        self.wallets
            .iter()
            .map(|(addr, entity)| {
                addr.parse::<Address>()
                    .map(|a| (a, entity.clone()))
                    .map_err(|_| ChainError::BadAddress(addr.clone()))
            })
            .collect()
    }
}

/// The chain state read: normalized entries plus the block pin they were
/// read at, so the report can commit to (block, timestamp).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainRead {
    pub block_number: u64,
    pub block_timestamp: u64,
    pub entries: Vec<Entry>,
}

/// Offline snapshot format. Amounts are decimal strings (e.g. "1523.407"),
/// same normalization rules as the ledger.
#[derive(Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub block_number: u64,
    pub block_timestamp: u64,
    /// wallet address -> decimal USDC balance
    pub balances: BTreeMap<String, String>,
}

fn entity_for(use_entities: bool, entity: &str, addr: &str) -> String {
    if use_entities {
        entity.to_string()
    } else {
        addr.to_ascii_lowercase()
    }
}

/// Read balances live over RPC, pinned to `block_number`.
/// `use_entities` selects whether entries are keyed by the wallet map's
/// entity ids (entity mode) or by wallet address (aggregate mode).
pub async fn read_live(
    rpc_url: &str,
    usdc: &str,
    wallets: &WalletSet,
    block_number: Option<u64>,
    use_entities: bool,
) -> Result<ChainRead, ChainError> {
    let url = rpc_url
        .parse()
        .map_err(|e| ChainError::Rpc(format!("bad rpc url: {e}")))?;
    let provider = ProviderBuilder::new().connect_http(url);

    let block_number = match block_number {
        Some(n) => n,
        None => provider
            .get_block_number()
            .await
            .map_err(|e| ChainError::Rpc(e.to_string()))?,
    };
    let block = provider
        .get_block_by_number(block_number.into())
        .await
        .map_err(|e| ChainError::Rpc(e.to_string()))?
        .ok_or(ChainError::BlockNotFound(block_number))?;
    let block_timestamp = block.header.timestamp;

    let usdc_addr: Address = usdc
        .parse()
        .map_err(|_| ChainError::BadAddress(usdc.to_string()))?;
    let token = IERC20::new(usdc_addr, &provider);

    let mut entries = Vec::new();
    for (addr, entity) in wallets.parsed()? {
        let balance = token
            .balanceOf(addr)
            .block(block_number.into())
            .call()
            .await
            .map_err(|e| ChainError::Rpc(e.to_string()))?;
        let amount: u128 = balance.try_into().map_err(|_| ChainError::Overflow(addr))?;
        entries.push(Entry {
            entity_id: entity_for(use_entities, &entity, &addr.to_string()),
            asset: "USDC".into(),
            amount,
            timestamp: block_timestamp,
        });
    }
    Ok(ChainRead {
        block_number,
        block_timestamp,
        entries: canonicalize(entries),
    })
}

/// Read balances from an offline snapshot file, restricted to the wallet set.
pub fn read_snapshot(
    path: &Path,
    wallets: &WalletSet,
    use_entities: bool,
) -> Result<ChainRead, ChainError> {
    let data = std::fs::read_to_string(path).map_err(|source| ChainError::Io {
        path: path.display().to_string(),
        source,
    })?;
    let snapshot: Snapshot = serde_json::from_str(&data)?;

    // Case-insensitive lookup: snapshots and wallet maps may disagree on
    // address checksumming.
    let lower: BTreeMap<String, &String> = snapshot
        .balances
        .iter()
        .map(|(k, v)| (k.to_ascii_lowercase(), v))
        .collect();

    let mut entries = Vec::new();
    for (wallet, entity) in &wallets.wallets {
        let raw = lower
            .get(&wallet.to_ascii_lowercase())
            .map(|s| s.as_str())
            .ok_or_else(|| ChainError::SnapshotMissingWallet(wallet.clone()))?;
        let amount = parse_to_base_units(raw, USDC_DECIMALS).map_err(|e| {
            ChainError::SnapshotAmount {
                wallet: wallet.clone(),
                reason: e.to_string(),
            }
        })?;
        entries.push(Entry {
            entity_id: entity_for(use_entities, entity, wallet),
            asset: "USDC".into(),
            amount,
            timestamp: snapshot.block_timestamp,
        });
    }
    Ok(ChainRead {
        block_number: snapshot.block_number,
        block_timestamp: snapshot.block_timestamp,
        entries: canonicalize(entries),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn snapshot_read_normalizes_and_keys_by_mode() {
        let dir = std::env::temp_dir();
        let snap_path = dir.join("attest-chain-test-snap.json");
        let mut f = std::fs::File::create(&snap_path).unwrap();
        f.write_all(
            br#"{
                "block_number": 1000,
                "block_timestamp": 1751600000,
                "balances": {
                    "0xAb5801a7D398351b8bE11C439e05C5B3259aeC9B": "300.5"
                }
            }"#,
        )
        .unwrap();

        let wallets = WalletSet {
            wallets: [(
                "0xab5801a7d398351b8be11c439e05c5b3259aec9b".to_string(),
                "cust_a".to_string(),
            )]
            .into(),
        };

        let entity_read = read_snapshot(&snap_path, &wallets, true).unwrap();
        assert_eq!(entity_read.entries[0].entity_id, "cust_a");
        assert_eq!(entity_read.entries[0].amount, 300_500_000);
        assert_eq!(entity_read.entries[0].timestamp, 1_751_600_000);

        let agg_read = read_snapshot(&snap_path, &wallets, false).unwrap();
        assert!(agg_read.entries[0].entity_id.starts_with("0xab5801"));
    }

    #[test]
    fn wallet_missing_from_snapshot_is_an_error() {
        let dir = std::env::temp_dir();
        let snap_path = dir.join("attest-chain-test-empty.json");
        std::fs::write(
            &snap_path,
            r#"{"block_number":1,"block_timestamp":2,"balances":{}}"#,
        )
        .unwrap();
        let wallets = WalletSet {
            wallets: [("0xab5801a7d398351b8be11c439e05c5b3259aec9b".into(), "c".into())].into(),
        };
        assert!(matches!(
            read_snapshot(&snap_path, &wallets, true),
            Err(ChainError::SnapshotMissingWallet(_))
        ));
    }
}
