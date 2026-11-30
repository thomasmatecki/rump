//! Decimals: `12.5`, `-0.25`, `12.50`. A [`Decimal`] is exactly what was
//! written, its digits and how many of them come after the point, so
//! `12.50` is `1250` at 2 places and stays distinct from `12.5` in print,
//! though the two are equal.
//!
//! Each decimal field has a scale, the places its values are stored at,
//! which the schema takes from the first `INSERT` that names the field:
//! the most places written for it there. The index never sees a decimal:
//! binding a term or a `MATCH` value to a field turns it into an integer
//! count of the field's units, `12.5` on a field of scale 2 being `1250`
//! (see [`Decimal::at_scale`]), so a decimal range is a range of integers
//! and the index's hot path is unchanged. A field has one type and one
//! scale, so its units never meet another field's integers.

use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};

/// The most places a decimal, or a field's scale, may have. Below 10¹⁸ a
/// decimal's digits always fit an `i64`.
pub const MAX_PLACES: u8 = 18;

/// The limit on a decimal's digits: at most 18 of them.
const MAX_DIGITS: i64 = 10_i64.pow(MAX_PLACES as u32);

/// `10^places`, for `places` up to 2 · [`MAX_PLACES`].
fn pow10(places: u8) -> i128 {
    10_i128.pow(u32::from(places))
}

/// A decimal as written: `digits / 10^places`, so `12.50` is `1250` at 2
/// places. Equality, order and hashing are by value, so `12.5 == 12.50`;
/// [`Display`](fmt::Display) shows it as written.
#[derive(Debug, Clone, Copy)]
pub struct Decimal {
    digits: i64,
    places: u8,
}

impl Decimal {
    /// `digits / 10^places`, or `None` if `places` is more than
    /// [`MAX_PLACES`] or `digits` has more than 18 digits.
    pub fn new(digits: i64, places: u8) -> Option<Self> {
        (places <= MAX_PLACES && digits.unsigned_abs() < MAX_DIGITS as u64)
            .then_some(Self { digits, places })
    }

    /// The integer `n` as a decimal of no places: a set's integer among
    /// decimals, `{12.5, 10}`. Any `i64` has at most 19 digits, so this
    /// skips [`new`](Self::new)'s limit, which only parsing needs.
    pub const fn from_integer(n: i64) -> Self {
        Self {
            digits: n,
            places: 0,
        }
    }

    /// Its digits: `1250` for `12.50`.
    pub const fn digits(self) -> i64 {
        self.digits
    }

    /// How many of its digits come after the point: 2 for `12.50`.
    pub const fn places(self) -> u8 {
        self.places
    }

    /// The decimal `literal` writes: `-?[0-9]+\.[0-9]+`, as the lexer reads
    /// it. Fails if it has more than 18 digits, ignoring leading zeros, or
    /// more than [`MAX_PLACES`] places.
    pub fn parse(literal: &str) -> Result<Self, DecimalError> {
        let (negative, digits) = match literal.strip_prefix('-') {
            Some(digits) => (true, digits),
            None => (false, literal),
        };
        Self::parse_signed(negative, digits)
    }

    /// Like [`parse`](Self::parse), with the sign apart, as the grammar
    /// reads it: `-` is its own token.
    pub fn parse_signed(
        negative: bool,
        digits: &str,
    ) -> Result<Self, DecimalError> {
        let out_of_range =
            || DecimalError::OutOfRange(written(negative, digits));
        let (whole, fraction) = digits
            .split_once('.')
            .expect("the lexer only makes decimals with a point");
        let places = u8::try_from(fraction.len())
            .ok()
            .filter(|&p| p <= MAX_PLACES)
            .ok_or_else(out_of_range)?;
        // Checked against 10¹⁸ after each digit, so in an `i128` that
        // can't overflow first.
        let mut n: i128 = 0;
        for b in whole.bytes().chain(fraction.bytes()) {
            n = n * 10 + i128::from(b - b'0');
            if n >= i128::from(MAX_DIGITS) {
                return Err(out_of_range());
            }
        }
        let n = n as i64;
        Ok(Self {
            digits: if negative { -n } else { n },
            places,
        })
    }

    /// Its value in units of `10^-scale`, a field of that scale's integer
    /// for it: `12.5` at scale 2 is `1250`. Fails if it has a nonzero digit
    /// past `scale`, which no value of the field can equal, or if the units
    /// don't fit an `i64`.
    pub fn at_scale(self, scale: u8) -> Result<i64, ScaleError> {
        let (num, den) = self.ratio(scale);
        if num % den != 0 {
            return Err(ScaleError::TooPrecise);
        }
        i64::try_from(num / den).map_err(|_| ScaleError::TooLarge)
    }

    /// The units of `10^-scale` it lies between: the most it's at least
    /// and the least it's at most, equal if it's [exact](Self::at_scale)
    /// at that scale. As `i128`s, which may be past an `i64`'s range.
    pub fn rounded(self, scale: u8) -> (i128, i128) {
        let (num, den) = self.ratio(scale);
        let floor = num.div_euclid(den);
        let ceil = if num.rem_euclid(den) == 0 {
            floor
        } else {
            floor + 1
        };
        (floor, ceil)
    }

    /// Itself in units of `10^-scale`, as `num / den`.
    fn ratio(self, scale: u8) -> (i128, i128) {
        let digits = i128::from(self.digits);
        if scale >= self.places {
            (digits * pow10(scale - self.places), 1)
        } else {
            (digits, pow10(self.places - scale))
        }
    }

    /// The same value at `places` places, which must be at least its own:
    /// `1.5` at 2 places is `1.50`. `None` if its digits then don't fit.
    pub fn with_places(self, places: u8) -> Option<Self> {
        debug_assert!(places >= self.places);
        let digits = i64::try_from(
            i128::from(self.digits) * pow10(places - self.places),
        )
        .ok()?;
        Some(Self { digits, places })
    }

    /// The same value with trailing zeros dropped: what equality and
    /// hashing compare.
    fn normalized(self) -> Self {
        let (mut digits, mut places) = (self.digits, self.places);
        while places > 0 && digits % 10 == 0 {
            digits /= 10;
            places -= 1;
        }
        Self { digits, places }
    }

    /// The normalized digits and places, for hashing a decimal as a value.
    pub fn key(self) -> (i64, u8) {
        let n = self.normalized();
        (n.digits, n.places)
    }
}

/// By value: `12.5 == 12.50`.
impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for Decimal {}

/// By value, like equality.
impl Hash for Decimal {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

/// By value: both at the larger of their places, where their digits
/// compare as numbers, in an `i128` so neither overflows.
impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let places = self.places.max(other.places);
        let (a, _) = self.ratio(places);
        let (b, _) = other.ratio(places);
        a.cmp(&b)
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// As written, with its places: `12.50`, `-0.25`. An integer among
/// decimals, of no places, shows one: `10.0`.
impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.digits < 0 { "-" } else { "" };
        let abs = self.digits.unsigned_abs();
        if self.places == 0 {
            return write!(f, "{sign}{abs}.0");
        }
        let unit = 10_u64.pow(u32::from(self.places));
        write!(
            f,
            "{sign}{}.{:0width$}",
            abs / unit,
            abs % unit,
            width = usize::from(self.places)
        )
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

/// A decimal literal that can't be a [`Decimal`], holding it as written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DecimalError {
    /// More than 18 digits, or than 18 places.
    #[error("decimal {0} has more than 18 digits or places")]
    OutOfRange(String),
}

/// Why a value can't be a decimal field's: see [`Decimal::at_scale`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleError {
    /// A nonzero digit past the field's scale: `12.345` on a field of 2.
    TooPrecise,
    /// More units of the field's scale than an `i64` holds.
    TooLarge,
}

/// `n` in units of `10^-scale`, or `None` if they don't fit: an integer's
/// value on a decimal field.
pub fn integer_at_scale(n: i64, scale: u8) -> Option<i64> {
    i64::try_from(i128::from(n) * pow10(scale)).ok()
}

#[cfg(test)]
mod tests {
    use test_case::test_case;

    use super::*;

    fn d(literal: &str) -> Decimal {
        Decimal::parse(literal).unwrap()
    }

    #[test_case("12.5", 125, 1)]
    #[test_case("12.50", 1250, 2)]
    #[test_case("-0.25", -25, 2)]
    #[test_case("0.000000000000000001", 1, 18)]
    #[test_case("10.000000", 10_000_000, 6)]
    #[test_case("00012.5", 125, 1)]
    fn parses_as_written(literal: &str, digits: i64, places: u8) {
        let parsed = d(literal);
        assert_eq!((parsed.digits(), parsed.places()), (digits, places));
    }

    /// 18 digits, ignoring leading zeros, and 18 places at most.
    #[test_case("999999999999999999.0")]
    #[test_case("0.0000000000000000001")]
    #[test_case("123456789.0123456789")]
    fn too_many_digits_or_places_is_out_of_range(literal: &str) {
        assert_eq!(
            Decimal::parse(literal),
            Err(DecimalError::OutOfRange(literal.into()))
        );
    }

    #[test]
    fn eighteen_digits_fit() {
        assert!(Decimal::parse("99999999999999999.9").is_ok());
        assert!(Decimal::parse("-0.999999999999999999").is_ok());
    }

    #[test_case("12.5", "12.50")]
    #[test_case("10.0", "10.000")]
    #[test_case("-0.0", "0.00")]
    fn equal_by_value(a: &str, b: &str) {
        assert_eq!(d(a), d(b));
        let hash = |x: Decimal| {
            use std::hash::BuildHasher;
            foldhash::fast::FixedState::default().hash_one(x)
        };
        assert_eq!(hash(d(a)), hash(d(b)));
    }

    #[test]
    fn orders_by_value() {
        let mut v = [d("1.25"), d("-3.5"), d("1.2"), d("10.0"), d("1.250")];
        v.sort();
        let shown: Vec<_> = v.iter().map(ToString::to_string).collect();
        assert_eq!(shown, ["-3.5", "1.2", "1.25", "1.250", "10.0"]);
    }

    #[test_case("12.50", "12.50")]
    #[test_case("-0.25", "-0.25")]
    #[test_case("0.000001", "0.000001")]
    #[test_case("7.0", "7.0")]
    fn displays_as_written(literal: &str, shown: &str) {
        assert_eq!(d(literal).to_string(), shown);
    }

    #[test]
    fn an_integer_among_decimals_shows_a_place() {
        assert_eq!(Decimal::from_integer(10).to_string(), "10.0");
        assert_eq!(Decimal::from_integer(-3).to_string(), "-3.0");
    }

    #[test_case("12.5", 2, Ok(1250))]
    #[test_case("12.50", 1, Ok(125))]
    #[test_case("12.345", 2, Err(ScaleError::TooPrecise))]
    #[test_case("12.340", 2, Ok(1234))]
    #[test_case("-0.25", 3, Ok(-250))]
    #[test_case("99999999999999999.9", 3, Err(ScaleError::TooLarge))]
    fn scales_exactly(
        literal: &str,
        scale: u8,
        units: Result<i64, ScaleError>,
    ) {
        assert_eq!(d(literal).at_scale(scale), units);
    }

    /// Down and up, toward minus and plus infinity, on both sides of zero.
    #[test_case("1.005", 2, 100, 101)]
    #[test_case("-1.005", 2, -101, -100)]
    #[test_case("0.001", 2, 0, 1)]
    #[test_case("2.5", 3, 2500, 2500)]
    fn rounds_both_ways(literal: &str, scale: u8, floor: i128, ceil: i128) {
        assert_eq!(d(literal).rounded(scale), (floor, ceil));
    }

    #[test]
    fn an_integer_scales_unless_too_large() {
        assert_eq!(integer_at_scale(10, 2), Some(1000));
        assert_eq!(integer_at_scale(i64::MAX / 10, 2), None);
    }

    #[test]
    fn with_places_pads_with_zeros() {
        let padded = d("1.5").with_places(3).unwrap();
        assert_eq!((padded.digits(), padded.places()), (1500, 3));
        assert_eq!(padded.to_string(), "1.500");
        assert_eq!(Decimal::from_integer(i64::MAX).with_places(1), None);
    }
}
