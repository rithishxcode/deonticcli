//! Chain-agnostic core: canonical entries, decimal normalization, matching,
//! and the Merkle commitment layer.
//!
//! Everything here is deterministic and reproducible from the inputs alone,
//! so a third party can re-derive every hash in this crate from the published
//! report and the underlying data.

pub mod amount;
pub mod entry;
pub mod matching;
pub mod merkle;

pub use amount::{format_base_units, parse_to_base_units, AmountError, USDC_DECIMALS};
pub use entry::{canonicalize, Entry};
pub use matching::{match_entries, Discrepancy, MatchError, MatchMode, MatchResult};
pub use merkle::{merkle_proof, merkle_root, verify_proof, MerkleProof};
