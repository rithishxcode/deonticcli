//! Parses operator ledger exports (CSV or JSON) into normalized entries.
//!
//! Expected columns/fields: `entity_id`, `asset`, `amount`, `timestamp`.
//! Amounts are decimal strings (or JSON numbers rendered as strings) and are
//! converted to integer base units; any value that would lose precision at
//! the asset's scale is a hard error, not a rounding.

use attestation_core::{canonicalize, parse_to_base_units, AmountError, Entry, USDC_DECIMALS};
use serde::Deserialize;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LedgerError {
    #[error("io error reading {path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
    #[error("unsupported ledger format {0:?} (expected .csv or .json)")]
    UnsupportedFormat(String),
    #[error("row {row}: {source}")]
    BadAmount { row: usize, source: AmountError },
    #[error("csv parse error: {0}")]
    Csv(#[from] csv::Error),
    #[error("json parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("ledger is empty")]
    Empty,
}

#[derive(Debug, Deserialize)]
struct RawRow {
    entity_id: String,
    asset: String,
    // serde_json numbers and csv fields both arrive as strings via this shim;
    // parsing floats here would reintroduce the precision bug.
    #[serde(deserialize_with = "string_or_number")]
    amount: String,
    timestamp: u64,
}

fn string_or_number<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum V {
        S(String),
        N(serde_json::Number),
    }
    Ok(match V::deserialize(d)? {
        V::S(s) => s,
        V::N(n) => n.to_string(),
    })
}

/// Load and normalize a ledger export. Returns canonically ordered entries.
pub fn load_ledger(path: &Path) -> Result<Vec<Entry>, LedgerError> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let rows = match ext.as_str() {
        "csv" => read_csv(path)?,
        "json" => read_json(path)?,
        other => return Err(LedgerError::UnsupportedFormat(other.to_string())),
    };
    if rows.is_empty() {
        return Err(LedgerError::Empty);
    }
    let mut entries = Vec::with_capacity(rows.len());
    for (i, row) in rows.into_iter().enumerate() {
        let amount = parse_to_base_units(&row.amount, USDC_DECIMALS)
            .map_err(|source| LedgerError::BadAmount { row: i + 1, source })?;
        entries.push(Entry {
            entity_id: row.entity_id,
            asset: row.asset,
            amount,
            timestamp: row.timestamp,
        });
    }
    Ok(canonicalize(entries))
}

fn read_csv(path: &Path) -> Result<Vec<RawRow>, LedgerError> {
    let mut reader = csv::Reader::from_path(path).map_err(|e| match e.kind() {
        csv::ErrorKind::Io(_) => LedgerError::Io {
            path: path.display().to_string(),
            source: std::io::Error::other(e.to_string()),
        },
        _ => LedgerError::Csv(e),
    })?;
    reader
        .deserialize()
        .collect::<Result<Vec<RawRow>, _>>()
        .map_err(LedgerError::Csv)
}

fn read_json(path: &Path) -> Result<Vec<RawRow>, LedgerError> {
    let data = std::fs::read_to_string(path).map_err(|source| LedgerError::Io {
        path: path.display().to_string(),
        source,
    })?;
    Ok(serde_json::from_str(&data)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn tmp(name: &str, contents: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("attest-ledger-test-{name}"));
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(contents.as_bytes()).unwrap();
        path
    }

    #[test]
    fn parses_csv_and_canonicalizes() {
        let path = tmp(
            "a.csv",
            "entity_id,asset,amount,timestamp\n\
             cust_b,USDC,200.5,1751600000\n\
             cust_a,USDC,100,1751600000\n",
        );
        let entries = load_ledger(&path).unwrap();
        assert_eq!(entries[0].entity_id, "cust_a");
        assert_eq!(entries[1].amount, 200_500_000);
    }

    #[test]
    fn parses_json_with_numeric_amounts() {
        let path = tmp(
            "b.json",
            r#"[{"entity_id":"c1","asset":"USDC","amount":12.25,"timestamp":1751600000}]"#,
        );
        let entries = load_ledger(&path).unwrap();
        assert_eq!(entries[0].amount, 12_250_000);
    }

    #[test]
    fn precision_loss_is_fatal() {
        let path = tmp(
            "c.csv",
            "entity_id,asset,amount,timestamp\ncust_a,USDC,0.1234567,1751600000\n",
        );
        assert!(matches!(
            load_ledger(&path),
            Err(LedgerError::BadAmount { row: 1, .. })
        ));
    }
}
