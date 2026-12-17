//! Diffing the two normalized sources.

use crate::entry::Entry;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchMode {
    /// One wallet per customer; compare per entity_id.
    Entity,
    /// Omnibus custody wallet(s); compare total chain balance against the
    /// sum of ledger liabilities.
    Aggregate,
}

/// Signed delta is chain − ledger: positive means the chain holds more than
/// the ledger claims (surplus), negative means a shortfall.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Discrepancy {
    pub entity_id: String,
    pub asset: String,
    pub ledger_amount: u128,
    pub chain_amount: u128,
    pub delta: i128,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub mode: MatchMode,
    pub matched: bool,
    pub ledger_total: u128,
    pub chain_total: u128,
    /// chain_total − ledger_total
    pub aggregate_delta: i128,
    pub discrepancies: Vec<Discrepancy>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum MatchError {
    #[error("{side} total overflows u128 base units")]
    TotalOverflow { side: &'static str },
    #[error("{side} amount for {entity_id}/{asset} overflows u128 base units")]
    EntryOverflow {
        side: &'static str,
        entity_id: String,
        asset: String,
    },
    #[error("{field} does not fit in signed delta range")]
    DeltaOverflow { field: &'static str },
}

fn checked_total(entries: &[Entry], side: &'static str) -> Result<u128, MatchError> {
    entries.iter().try_fold(0u128, |acc, e| {
        acc.checked_add(e.amount)
            .ok_or(MatchError::TotalOverflow { side })
    })
}

fn checked_entry_add(
    slot: &mut u128,
    amount: u128,
    side: &'static str,
    entity_id: &str,
    asset: &str,
) -> Result<(), MatchError> {
    *slot = slot.checked_add(amount).ok_or_else(|| MatchError::EntryOverflow {
        side,
        entity_id: entity_id.to_string(),
        asset: asset.to_string(),
    })?;
    Ok(())
}

fn signed_delta(chain: u128, ledger: u128, field: &'static str) -> Result<i128, MatchError> {
    let chain = i128::try_from(chain).map_err(|_| MatchError::DeltaOverflow { field })?;
    let ledger = i128::try_from(ledger).map_err(|_| MatchError::DeltaOverflow { field })?;
    chain
        .checked_sub(ledger)
        .ok_or(MatchError::DeltaOverflow { field })
}

/// Diff normalized ledger entries against normalized chain entries.
///
/// In `Entity` mode both sides must use the same `entity_id` keys (the wallet
/// map applied upstream takes care of that); an entity present on only one
/// side is a discrepancy against zero. In `Aggregate` mode only the totals
/// are compared and per-entity discrepancies are not produced.
pub fn match_entries(
    ledger: &[Entry],
    chain: &[Entry],
    mode: MatchMode,
) -> Result<MatchResult, MatchError> {
    let ledger_total = checked_total(ledger, "ledger")?;
    let chain_total = checked_total(chain, "chain")?;
    let aggregate_delta = signed_delta(chain_total, ledger_total, "aggregate_delta")?;

    let discrepancies = match mode {
        MatchMode::Aggregate => Vec::new(),
        MatchMode::Entity => {
            let mut keys: BTreeMap<(String, String), (u128, u128)> = BTreeMap::new();
            for e in ledger {
                let key = (e.entity_id.clone(), e.asset.clone());
                let entry = keys.entry(key).or_default();
                checked_entry_add(&mut entry.0, e.amount, "ledger", &e.entity_id, &e.asset)?;
            }
            for e in chain {
                let key = (e.entity_id.clone(), e.asset.clone());
                let entry = keys.entry(key).or_default();
                checked_entry_add(&mut entry.1, e.amount, "chain", &e.entity_id, &e.asset)?;
            }
            keys.into_iter()
                .filter(|(_, (l, c))| l != c)
                .map(|((entity_id, asset), (l, c))| {
                    let delta = signed_delta(c, l, "discrepancy_delta")?;
                    Ok(Discrepancy {
                        entity_id,
                        asset,
                        ledger_amount: l,
                        chain_amount: c,
                        delta,
                    })
                })
                .collect::<Result<Vec<_>, MatchError>>()?
        }
    };

    let matched = match mode {
        MatchMode::Aggregate => aggregate_delta == 0,
        MatchMode::Entity => discrepancies.is_empty(),
    };

    Ok(MatchResult {
        mode,
        matched,
        ledger_total,
        chain_total,
        aggregate_delta,
        discrepancies,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(id: &str, amount: u128) -> Entry {
        Entry {
            entity_id: id.into(),
            asset: "USDC".into(),
            amount,
            timestamp: 0,
        }
    }

    #[test]
    fn entity_mode_flags_per_entity_deltas() {
        let ledger = vec![e("a", 100), e("b", 200)];
        let chain = vec![e("a", 100), e("b", 150)];
        let r = match_entries(&ledger, &chain, MatchMode::Entity).unwrap();
        assert!(!r.matched);
        assert_eq!(r.discrepancies.len(), 1);
        assert_eq!(r.discrepancies[0].entity_id, "b");
        assert_eq!(r.discrepancies[0].delta, -50);
    }

    #[test]
    fn entity_missing_on_one_side_is_a_discrepancy() {
        let r = match_entries(&[e("a", 100)], &[], MatchMode::Entity).unwrap();
        assert_eq!(r.discrepancies.len(), 1);
        assert_eq!(r.discrepancies[0].chain_amount, 0);
    }

    #[test]
    fn aggregate_mode_matches_pooled_wallet() {
        // Omnibus wallet holds the sum of two customers' liabilities.
        let ledger = vec![e("cust_a", 100), e("cust_b", 200)];
        let chain = vec![e("0xomnibus", 300)];
        let r = match_entries(&ledger, &chain, MatchMode::Aggregate).unwrap();
        assert!(r.matched);
        assert_eq!(r.aggregate_delta, 0);
        assert!(r.discrepancies.is_empty());
    }

    #[test]
    fn aggregate_shortfall_is_negative() {
        let r = match_entries(&[e("a", 500)], &[e("w", 499)], MatchMode::Aggregate).unwrap();
        assert!(!r.matched);
        assert_eq!(r.aggregate_delta, -1);
    }

    #[test]
    fn rejects_total_overflow() {
        let err = match_entries(
            &[e("a", u128::MAX), e("b", 1)],
            &[],
            MatchMode::Aggregate,
        )
        .unwrap_err();
        assert_eq!(err, MatchError::TotalOverflow { side: "ledger" });
    }

    #[test]
    fn rejects_delta_overflow() {
        let err = match_entries(&[e("a", u128::MAX)], &[], MatchMode::Aggregate).unwrap_err();
        assert_eq!(
            err,
            MatchError::DeltaOverflow {
                field: "aggregate_delta"
            }
        );
    }
}
