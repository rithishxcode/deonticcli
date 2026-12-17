//! Decimal-string → integer base-unit conversion.
//!
//! On-chain USDC is a 6-decimal integer; ledger exports routinely carry
//! amounts as floats or free-form decimal strings. Converting through `f64`
//! silently corrupts amounts, so parsing goes through `rust_decimal` and
//! rejects any value that cannot be represented exactly in base units.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use thiserror::Error;

/// USDC token decimals on Base (and every other chain).
pub const USDC_DECIMALS: u32 = 6;

#[derive(Debug, Error, PartialEq)]
pub enum AmountError {
    #[error("unparseable amount {0:?}")]
    Unparseable(String),
    #[error("amount {0:?} has more than {1} decimal places; refusing to round")]
    PrecisionLoss(String, u32),
    #[error("amount {0:?} is negative")]
    Negative(String),
    #[error("amount {0:?} overflows u128 base units")]
    Overflow(String),
}

/// Parse a decimal string (e.g. `"1523.407"`) into integer base units at the
/// given scale (`1_523_407_000` at scale 6). Errors instead of rounding.
///
/// Values are bounded by `rust_decimal`'s 96-bit mantissa: anything above
/// ~7.9e28 base units (~7.9e22 USDC at scale 6, orders of magnitude past
/// total supply) returns `Overflow` rather than a wrong number.
pub fn parse_to_base_units(s: &str, decimals: u32) -> Result<u128, AmountError> {
    let raw = s.trim();
    let d: Decimal = raw
        .parse()
        .map_err(|_| AmountError::Unparseable(raw.to_string()))?;
    if d.is_sign_negative() && !d.is_zero() {
        return Err(AmountError::Negative(raw.to_string()));
    }
    let d = d.normalize();
    if d.scale() > decimals {
        return Err(AmountError::PrecisionLoss(raw.to_string(), decimals));
    }
    let scaled = d
        .checked_mul(Decimal::from(10u64.pow(decimals)))
        .ok_or_else(|| AmountError::Overflow(raw.to_string()))?;
    scaled
        .to_u128()
        .ok_or_else(|| AmountError::Overflow(raw.to_string()))
}

/// Render base units back to a canonical decimal string (no trailing zeros
/// beyond what the value needs, always at least one integer digit).
pub fn format_base_units(units: u128, decimals: u32) -> String {
    let divisor = 10u128.pow(decimals);
    let whole = units / divisor;
    let frac = units % divisor;
    if frac == 0 {
        whole.to_string()
    } else {
        let frac_str = format!("{frac:0width$}", width = decimals as usize);
        format!("{whole}.{}", frac_str.trim_end_matches('0'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn parses_exact_amounts() {
        assert_eq!(parse_to_base_units("1523.407", 6).unwrap(), 1_523_407_000);
        assert_eq!(parse_to_base_units("0.000001", 6).unwrap(), 1);
        assert_eq!(parse_to_base_units("0", 6).unwrap(), 0);
        assert_eq!(parse_to_base_units("1000000", 6).unwrap(), 1_000_000_000_000);
    }

    #[test]
    fn rejects_precision_loss() {
        assert_eq!(
            parse_to_base_units("0.0000001", 6),
            Err(AmountError::PrecisionLoss("0.0000001".into(), 6))
        );
    }

    #[test]
    fn rejects_negative_and_garbage() {
        assert!(matches!(
            parse_to_base_units("-1", 6),
            Err(AmountError::Negative(_))
        ));
        assert!(matches!(
            parse_to_base_units("12,5", 6),
            Err(AmountError::Unparseable(_))
        ));
    }

    #[test]
    fn trailing_zeros_are_not_precision_loss() {
        assert_eq!(parse_to_base_units("1.0000000000", 6).unwrap(), 1_000_000);
    }

    proptest! {
        /// Round-trip: any base-unit amount in the supported domain
        /// (bounded by Decimal's 96-bit mantissa) survives format → parse
        /// exactly.
        #[test]
        fn roundtrip_base_units(units in 0u128..=10u128.pow(28)) {
            let s = format_base_units(units, USDC_DECIMALS);
            prop_assert_eq!(parse_to_base_units(&s, USDC_DECIMALS).unwrap(), units);
        }

        /// Parsing a two-part decimal string never goes through floats:
        /// the result must equal whole*10^6 + frac exactly.
        #[test]
        fn no_float_corruption(whole in 0u64..=u64::MAX / 2, frac in 0u32..1_000_000u32) {
            let s = format!("{whole}.{frac:06}");
            let parsed = parse_to_base_units(&s, USDC_DECIMALS).unwrap();
            prop_assert_eq!(parsed, whole as u128 * 1_000_000 + frac as u128);
        }
    }
}
