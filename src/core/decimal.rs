//! Fixed-point decimals: `12.5`, `-0.25`. A [`Decimal`] counts millionths
//! in an `i64`, so `12.5` is `12_500_000`, with one scale for every field
//! ([`SCALE`] places). That covers about ±9.2 × 10¹², enough for money,
//! percentages, and latitude and longitude to about 0.1 m.
//!
//! The index never sees one: binding a term or a `MATCH` value to a decimal
//! field turns it into the integer count of millionths, so a decimal range
//! is a range of integers and the index's hot path is unchanged. A field
//! has one type, so its millionths never meet another field's integers.

use std::fmt;

/// Places after the point.
pub const SCALE: u32 = 6;

/// Millionths in one.
pub const UNIT: i64 = 10_i64.pow(SCALE);

/// A decimal, as millionths: `Decimal::from_micros(12_500_000)` is `12.5`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decimal(i64);

impl Decimal {
    pub const fn from_micros(micros: i64) -> Self {
        Self(micros)
    }

    /// Its millionths: what the index stores it as.
    pub const fn micros(self) -> i64 {
        self.0
    }

    /// `n` as a decimal, or `None` if `n · 10⁶` doesn't fit.
    pub fn from_integer(n: i64) -> Option<Self> {
        n.checked_mul(UNIT).map(Self)
    }

    /// The decimal `literal` writes exactly: `-?[0-9]+\.[0-9]+`, as the
    /// lexer reads it. Fails if it has more than [`SCALE`] places, which no
    /// stored value can equal, or doesn't fit.
    pub fn parse(literal: &str) -> Result<Self, DecimalError> {
        let (negative, digits) = split_sign(literal);
        Self::parse_signed(negative, digits)
    }

    /// Like [`parse`](Self::parse), with the sign apart, as the grammar
    /// reads it: `-` is its own token.
    pub fn parse_signed(
        negative: bool,
        digits: &str,
    ) -> Result<Self, DecimalError> {
        let rounded = Rounded::parse_signed(negative, digits)?;
        if rounded.floor != rounded.ceil {
            return Err(DecimalError::TooPrecise(written(negative, digits)));
        }
        Ok(Self(rounded.floor))
    }
}

/// Canonical, not as written: trailing zeros trimmed down to one place,
/// `12.5`, `10.0`, `-0.25`.
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        let unit = UNIT as u64;
        let fraction =
            format!("{:0width$}", abs % unit, width = SCALE as usize);
        let fraction = fraction.trim_end_matches('0');
        let fraction = if fraction.is_empty() { "0" } else { fraction };
        write!(f, "{sign}{}.{fraction}", abs / unit)
    }
}

/// A decimal literal in millionths, rounded down and up: equal when it has
/// at most [`SCALE`] places. An ordering comparison rounds its bound the
/// way that keeps its meaning: `x < 1.0000005` is `x <= 1.0`, and
/// `x >= 1.0000005` is `x >= 1.000001`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounded {
    pub floor: i64,
    pub ceil: i64,
}

impl Rounded {
    /// `literal`, `-?[0-9]+\.[0-9]+`, in millionths. Fails if either
    /// rounding doesn't fit in an `i64`.
    pub fn parse(literal: &str) -> Result<Self, DecimalError> {
        let (negative, digits) = split_sign(literal);
        Self::parse_signed(negative, digits)
    }

    /// Like [`parse`](Self::parse), with the sign apart.
    pub fn parse_signed(
        negative: bool,
        digits: &str,
    ) -> Result<Self, DecimalError> {
        let out_of_range =
            || DecimalError::OutOfRange(written(negative, digits));
        let (whole, fraction) = digits
            .split_once('.')
            .expect("the lexer only makes decimals with a point");
        // Toward zero, as an i128 so a whole part that only just overflows
        // still parses, and whether anything past the sixth place was cut.
        let kept = &fraction[..fraction.len().min(SCALE as usize)];
        let cut = fraction[kept.len()..].bytes().any(|b| b != b'0');
        let whole: i128 = whole.parse().map_err(|_| out_of_range())?;
        let kept_value: i128 = if kept.is_empty() {
            0
        } else {
            kept.parse().expect("digits")
        };
        let pad = 10_i128.pow(SCALE - kept.len() as u32);
        let magnitude = whole
            .checked_mul(UNIT as i128)
            .and_then(|w| w.checked_add(kept_value * pad))
            .ok_or_else(out_of_range)?;
        let toward_zero = if negative { -magnitude } else { magnitude };
        let (floor, ceil) = match (cut, negative) {
            (false, _) => (toward_zero, toward_zero),
            (true, false) => (toward_zero, toward_zero + 1),
            (true, true) => (toward_zero - 1, toward_zero),
        };
        let fit = |v: i128| i64::try_from(v).map_err(|_| out_of_range());
        Ok(Self {
            floor: fit(floor)?,
            ceil: fit(ceil)?,
        })
    }
}

fn split_sign(literal: &str) -> (bool, &str) {
    match literal.strip_prefix('-') {
        Some(digits) => (true, digits),
        None => (false, literal),
    }
}

/// The literal as written, for an error.
fn written(negative: bool, digits: &str) -> String {
    if negative {
        format!("-{digits}")
    } else {
        digits.to_string()
    }
}

/// A decimal literal that can't be a [`Decimal`]. Each holds the literal
/// as written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecimalError {
    /// e.g. `price = 1.0000001`: no stored decimal can equal it.
    #[error("decimal {0} has more than 6 places")]
    TooPrecise(String),
    /// Outside about ±9.2 × 10¹², what millionths in an `i64` can hold.
    #[error("decimal {0} is out of range")]
    OutOfRange(String),
}

#[cfg(test)]
mod tests {
    use test_case::test_case;

    use super::*;

    #[test_case("12.5", 12_500_000)]
    #[test_case("-0.25", -250_000)]
    #[test_case("0.000001", 1)]
    #[test_case("10.000000", 10_000_000)]
    #[test_case("-9223372.036854", -9_223_372_036_854)]
    fn parses_exactly(literal: &str, micros: i64) {
        assert_eq!(Decimal::parse(literal), Ok(Decimal::from_micros(micros)));
    }

    #[test]
    fn more_places_than_the_scale_are_an_error_unless_zeros() {
        assert_eq!(
            Decimal::parse("1.0000001"),
            Err(DecimalError::TooPrecise("1.0000001".into()))
        );
        assert_eq!(
            Decimal::parse("1.50000000"),
            Ok(Decimal::from_micros(1_500_000))
        );
    }

    #[test]
    fn too_large_is_out_of_range() {
        let huge = "9223372036854.775808";
        assert_eq!(
            Decimal::parse(huge),
            Err(DecimalError::OutOfRange(huge.into()))
        );
        assert!(Decimal::parse("9223372036854.775807").is_ok());
        assert!(Decimal::parse("-9223372036854.775808").is_ok());
    }

    /// Down and up, toward minus and plus infinity, on both sides of zero.
    #[test_case("1.0000005", 1_000_000, 1_000_001)]
    #[test_case("-1.0000005", -1_000_001, -1_000_000)]
    #[test_case("0.0000001", 0, 1)]
    #[test_case("2.5", 2_500_000, 2_500_000)]
    fn rounds_both_ways(literal: &str, floor: i64, ceil: i64) {
        assert_eq!(Rounded::parse(literal), Ok(Rounded { floor, ceil }));
    }

    #[test_case(12_500_000, "12.5")]
    #[test_case(10_000_000, "10.0")]
    #[test_case(-250_000, "-0.25")]
    #[test_case(1, "0.000001")]
    #[test_case(0, "0.0")]
    #[test_case(i64::MIN, "-9223372036854.775808")]
    fn displays_canonically(micros: i64, shown: &str) {
        assert_eq!(Decimal::from_micros(micros).to_string(), shown);
    }

    #[test]
    fn an_integer_scales_unless_too_large() {
        assert_eq!(
            Decimal::from_integer(10),
            Some(Decimal::from_micros(10_000_000))
        );
        assert_eq!(Decimal::from_integer(i64::MAX / 1_000), None);
    }
}
