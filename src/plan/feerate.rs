//! The feerate a plan is priced at.

use serde::{Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// A feerate in sat/vB with at most three decimals, held in sat per 1000
/// vbytes so that every fee is computed exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Feerate {
    sat_per_kvb: u64,
}

impl Feerate {
    /// One million sat/vB, far above any feerate ever paid.
    pub const MAX_SAT_PER_KVB: u64 = 1_000_000_000;

    /// A feerate in sat per 1000 vbytes, above 0 and at most
    /// [`Self::MAX_SAT_PER_KVB`].
    pub fn from_sat_per_kvb(sat_per_kvb: u64) -> Result<Self, String> {
        if sat_per_kvb == 0 || sat_per_kvb > Self::MAX_SAT_PER_KVB {
            return Err("a feerate is above 0 and at most 1000000 sat/vB".into());
        }
        Ok(Self { sat_per_kvb })
    }

    /// The feerate in sat per 1000 vbytes.
    pub fn sat_per_kvb(self) -> u64 {
        self.sat_per_kvb
    }

    /// The fee for a transaction of this virtual size, rounded up to a whole sat.
    pub fn fee(self, vbytes: u64) -> u64 {
        let fee = (u128::from(vbytes) * u128::from(self.sat_per_kvb)).div_ceil(1000);
        u64::try_from(fee).unwrap_or(u64::MAX)
    }
}

impl FromStr for Feerate {
    type Err = String;

    /// `6`, `0.5` or `12.345`, in sat/vB.
    fn from_str(text: &str) -> Result<Self, String> {
        let bad = || format!("{text:?} is not a feerate in sat/vB, such as 6 or 0.5");
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty() || whole.len() > 7 || !digits(whole) || !digits(fraction) || fraction.len() > 3 {
            return Err(bad());
        }
        if text.contains('.') && fraction.is_empty() {
            return Err(bad());
        }
        let whole: u64 = whole.parse().map_err(|_| bad())?;
        let fraction: u64 = format!("{fraction:0<3}").parse().map_err(|_| bad())?;
        Self::from_sat_per_kvb(whole * 1000 + fraction)
    }
}

impl fmt::Display for Feerate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (whole, fraction) = (self.sat_per_kvb / 1000, self.sat_per_kvb % 1000);
        if fraction == 0 {
            write!(f, "{whole}")
        } else {
            write!(f, "{whole}.{}", format!("{fraction:03}").trim_end_matches('0'))
        }
    }
}

/// A JSON number in sat/vB: `6`, or `0.5` where there are decimals.
impl Serialize for Feerate {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        if self.sat_per_kvb % 1000 == 0 {
            s.serialize_u64(self.sat_per_kvb / 1000)
        } else {
            s.serialize_f64(self.sat_per_kvb as f64 / 1000.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feerates_are_read_and_written_exactly() {
        let cases = [("6", 6000, "6"), ("0.5", 500, "0.5"), ("12.345", 12_345, "12.345"), ("1.10", 1100, "1.1")];
        for (text, kvb, shown) in cases {
            let rate: Feerate = text.parse().unwrap();
            assert_eq!(rate.sat_per_kvb(), kvb, "{text}");
            assert_eq!(rate.to_string(), shown);
        }
        for bad in ["", "0", "0.000", "-1", "1.2345", ".5", "5.", "1e3", "1,5", " 5", "1000001", "99999999"] {
            assert!(bad.parse::<Feerate>().is_err(), "{bad:?}");
        }
        assert_eq!("1000000".parse::<Feerate>().unwrap().sat_per_kvb(), Feerate::MAX_SAT_PER_KVB);
    }

    #[test]
    fn fees_round_up_to_a_whole_sat() {
        let rate: Feerate = "0.1".parse().unwrap();
        assert_eq!(rate.fee(110), 11);
        assert_eq!(rate.fee(111), 12);
        assert_eq!("6".parse::<Feerate>().unwrap().fee(110), 660);
    }
}
