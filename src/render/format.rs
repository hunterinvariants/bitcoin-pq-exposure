//! How numbers, scripts and free text are written.

use crate::script::parse_script;
use bitcoin::{Address, Network, Script};

/// An address where the script has one, otherwise the script type and its bytes.
pub(super) fn script_label(script_hex: &str) -> String {
    let Ok(bytes) = hex::decode(script_hex) else {
        return format!("`{script_hex}`");
    };
    if let Ok(address) = Address::from_script(Script::from_bytes(&bytes), Network::Bitcoin) {
        return format!("`{address}`");
    }
    let shown = if script_hex.len() > 48 {
        format!("{}…{}", &script_hex[..32], &script_hex[script_hex.len() - 8..])
    } else {
        script_hex.to_string()
    };
    format!("{} script `{shown}`", parse_script(&bytes).type_name())
}

/// A value in BTC with eight decimals and grouped thousands.
pub fn btc(sat: u64) -> String {
    format!("{}.{:08} BTC", grouped(sat / 100_000_000), sat % 100_000_000)
}

/// A whole number with grouped thousands: `1,234,567`.
pub(super) fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `1 key group`, `2 key groups`.
pub(super) fn count(n: usize, noun: &str) -> String {
    if n == 1 {
        format!("1 {noun}")
    } else {
        format!("{n} {noun}s")
    }
}

pub(super) fn percent(part: u64, whole: u64) -> String {
    let tenths = (u128::from(part) * 1000 + u128::from(whole) / 2) / u128::from(whole);
    format!("{}.{} %", tenths / 10, tenths % 10)
}

pub(super) fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// A declaration's note, quoted.
pub(super) fn note(text: Option<&str>) -> String {
    match text {
        // A note is free text. It stays on one line and cannot open code spans.
        Some(text) => {
            let clean: String = text.chars().map(|c| if c.is_control() || c == '`' { ' ' } else { c }).collect();
            format!(": \"{}\"", clean.trim())
        }
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_written_in_btc() {
        assert_eq!(btc(0), "0.00000000 BTC");
        assert_eq!(btc(560), "0.00000560 BTC");
        assert_eq!(btc(5_000_000_000), "50.00000000 BTC");
        assert_eq!(btc(123_456_789_012_345), "1,234,567.89012345 BTC");
        assert_eq!(btc(2_100_000_000_000_000), "21,000,000.00000000 BTC");
    }

    #[test]
    fn shares_are_rounded_to_tenths() {
        assert_eq!(percent(1, 3), "33.3 %");
        assert_eq!(percent(2, 3), "66.7 %");
        assert_eq!(percent(5, 5), "100.0 %");
        assert_eq!(percent(u64::MAX, u64::MAX), "100.0 %");
    }

    #[test]
    fn scripts_without_an_address_show_their_type() {
        let p2pk = format!("41{}ac", "04".repeat(65));
        let label = script_label(&p2pk);
        assert!(label.starts_with("p2pk script `41040404"), "{label}");
        assert!(label.contains('…'));
        assert_eq!(
            script_label("0014751e76e8199196d454941c45d1b3a323f1433bd6"),
            "`bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4`"
        );
        assert_eq!(script_label("6a"), "op_return script `6a`");
    }

    #[test]
    fn a_note_stays_one_plain_line() {
        assert_eq!(note(Some(" told `bob`\nby mail ")), ": \"told  bob  by mail\"");
        assert_eq!(note(None), "");
    }
}
