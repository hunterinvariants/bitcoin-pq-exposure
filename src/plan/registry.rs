//! The migration-target registry (section 9): what a key group can be moved
//! to, and the rules a registry must meet.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// How far a target is from use today (section 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetStatus {
    /// Valid and relayed today.
    Standard,
    /// Valid under current consensus, not relayed by default.
    Nonstandard,
    /// Needs a consensus change, has a numbered BIP draft.
    Draft,
    /// Needs a consensus change, no complete numbered proposal.
    Research,
}

/// Where a target's size comes from (section 9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CostBasis {
    /// Computed from serialized sizes.
    Exact,
    /// Derived from a draft that may change.
    Estimate,
    /// Taken from the publisher, not reproduced.
    Vendor,
}

impl TargetStatus {
    /// The status as the registry and the report write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Nonstandard => "nonstandard",
            Self::Draft => "draft",
            Self::Research => "research",
        }
    }
}

impl CostBasis {
    /// The basis as the registry and the report write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Exact => "exact",
            Self::Estimate => "estimate",
            Self::Vendor => "vendor",
        }
    }
}

/// Which key groups a target can take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keys {
    /// One key: only groups known to need one key.
    One,
    /// Any script: every group.
    Any,
}

/// A scenario a target protects against (section 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scenario {
    /// An attacker who needs longer than a transaction takes to confirm.
    LongExposure,
    /// An attacker who is done before a transaction confirms.
    ShortExposure,
}

/// One output construction a group can be moved to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryEntry {
    /// Lower case letters, digits and `_`, unique in the registry.
    pub id: String,
    /// What the output is.
    pub construction: String,
    /// How far it is from use today.
    pub status: TargetStatus,
    /// Reference and version, for example `bip360@0.12.1`.
    pub spec: String,
    /// Where its size comes from.
    pub cost_basis: CostBasis,
    /// The scenarios it protects against once funds are there.
    pub protects: Vec<Scenario>,
    /// Which key groups it can take.
    pub keys: Keys,
    /// Length of the scriptPubKey a sweep pays to. `None` where the registry
    /// gives no size.
    pub output_script_bytes: Option<usize>,
    /// Remarks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl RegistryEntry {
    /// The output size a plan may use. A `vendor` entry shows no number
    /// (open question 6).
    pub(super) fn sized_output(&self) -> Option<usize> {
        self.output_script_bytes.filter(|_| self.cost_basis != CostBasis::Vendor)
    }
}

/// The migration-target registry. It is versioned on its own: a new
/// version is new data, read with [`Registry::from_entries`] or, in the
/// command-line tool, from a file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Registry {
    /// The version, such as `2026-12`.
    pub registry_version: String,
    /// The targets, in registry order.
    pub entries: Vec<RegistryEntry>,
}

impl Registry {
    /// Checks the rules of section 9 and returns the registry.
    pub fn from_entries(registry_version: &str, entries: Vec<RegistryEntry>) -> Result<Self, String> {
        let registry = Self { registry_version: registry_version.to_string(), entries };
        registry.check()?;
        Ok(registry)
    }

    /// Checks a registry read in place of `current`, such as the built-in
    /// one: it meets the rules of section 9 and is not older. A registry
    /// version starts with its year and month, such as `2026-12`, and a
    /// registry of an earlier month is older.
    pub fn check_replaces(&self, current: &Registry) -> Result<(), String> {
        self.check()?;
        let month = |r: &Registry| {
            version_month(&r.registry_version).ok_or_else(|| {
                format!(
                    "registry version {:?} does not start with a year and month, such as 2026-12",
                    r.registry_version
                )
            })
        };
        if month(self)? < month(current)? {
            return Err(format!(
                "registry {} is older than registry {}",
                self.registry_version, current.registry_version
            ));
        }
        Ok(())
    }

    /// The rules a registry must meet before a plan uses it.
    pub fn check(&self) -> Result<(), String> {
        if self.registry_version.trim().is_empty() {
            return Err("the registry has no version".into());
        }
        let mut ids = BTreeSet::new();
        for e in &self.entries {
            let id_ok =
                !e.id.is_empty() && e.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
            if !id_ok {
                return Err(format!("registry id {:?} is not lower case letters, digits and _", e.id));
            }
            if !ids.insert(e.id.as_str()) {
                return Err(format!("registry id {} is given twice", e.id));
            }
            if e.protects.is_empty() {
                return Err(format!("{} protects against no scenario", e.id));
            }
            if e.output_script_bytes.is_some_and(|n| n == 0 || n > 10_000) {
                return Err(format!("{}: an output script is 1 to 10000 bytes long", e.id));
            }
            if e.cost_basis == CostBasis::Exact && e.output_script_bytes.is_none() {
                return Err(format!("{}: an exact entry needs output_script_bytes", e.id));
            }
            if e.cost_basis == CostBasis::Vendor && e.output_script_bytes.is_some() {
                return Err(format!("{}: a vendor entry gives no size", e.id));
            }
            if e.status == TargetStatus::Standard && e.cost_basis != CostBasis::Exact {
                return Err(format!("{}: a standard target is sized exactly", e.id));
            }
        }
        let fallback = self.entries.iter().any(|e| e.status == TargetStatus::Standard && e.keys == Keys::Any);
        if !fallback {
            return Err("the registry needs a standard target that takes any script".into());
        }
        Ok(())
    }

    /// Registry `2026-12`, as in `spec/registry/2026-12.json`.
    pub fn builtin() -> Self {
        let entry = |id: &str,
                     construction: &str,
                     status,
                     spec: &str,
                     cost_basis,
                     protects: &[Scenario],
                     keys,
                     output_script_bytes,
                     notes: &[&str]| RegistryEntry {
            id: id.into(),
            construction: construction.into(),
            status,
            spec: spec.into(),
            cost_basis,
            protects: protects.to_vec(),
            keys,
            output_script_bytes,
            notes: notes.iter().map(|n| n.to_string()).collect(),
        };
        use CostBasis::*;
        use Scenario::*;
        use TargetStatus::*;
        let entries = vec![
            entry(
                "p2wpkh_fresh",
                "P2WPKH on a key that was never used or shared",
                Standard,
                "BIP-141",
                Exact,
                &[LongExposure],
                Keys::One,
                Some(22),
                &[],
            ),
            entry(
                "p2wsh_fresh",
                "P2WSH on a script whose keys were never used or shared",
                Standard,
                "BIP-141",
                Exact,
                &[LongExposure],
                Keys::Any,
                Some(34),
                &[],
            ),
            entry(
                "pqb",
                "Fireblocks \"Post-Quantum Bitcoin\" output",
                Nonstandard,
                "vendor publication of 2026-12-01",
                Vendor,
                &[LongExposure, ShortExposure],
                Keys::Any,
                None,
                &[
                    "Protection against short_exposure is the vendor's claim.",
                    "No size is shown until the entry is pinned to a revision and reviewed.",
                ],
            ),
            entry(
                "p2mr",
                "BIP-360 pay-to-Merkle-root with Schnorr leaves",
                Draft,
                "bip360@0.12.1",
                Estimate,
                &[LongExposure],
                Keys::Any,
                Some(34),
                &["A script tree of depth zero can be spent by anyone. A target needs at least two leaves."],
            ),
            entry(
                "p2mr_shrincs",
                "P2MR leaf checked with a SHRINCS hash-based signature",
                Research,
                "SHRINCS draft",
                Estimate,
                &[LongExposure, ShortExposure],
                Keys::Any,
                Some(34),
                &["SHRINCS is a signature scheme, not an output type. \
                     Spending from the target later is not part of the sweep."],
            ),
        ];
        Self::from_entries("2026-12", entries).expect("the built-in registry follows the rules")
    }
}

/// The year and month a registry version starts with: `(2026, 12)` for
/// `2026-12` and for `2026-12-test`. `None` unless it starts with `YYYY-MM`
/// and the next character, if any, is not a digit.
fn version_month(version: &str) -> Option<(u16, u8)> {
    let b = version.as_bytes();
    let number = |from: usize, to: usize| {
        b.get(from..to)?.iter().try_fold(0u16, |n, &c| c.is_ascii_digit().then(|| n * 10 + u16::from(c - b'0')))
    };
    let year = number(0, 4)?;
    let month = u8::try_from(number(5, 7)?).ok()?;
    let shape = b[4] == b'-' && !b.get(7).is_some_and(u8::is_ascii_digit) && (1..=12).contains(&month);
    shape.then_some((year, month))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_version_starts_with_its_year_and_month() {
        assert_eq!(version_month("2026-12"), Some((2026, 12)));
        assert_eq!(version_month("2027-01-test"), Some((2027, 1)));
        for bad in
            ["", "2026", "2026-1", "2026-13", "2026-00", "2026_12", "2026-123", "+026-12", "next", "2026-1\u{e9}"]
        {
            assert_eq!(version_month(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_registry_may_replace_one_of_the_same_month_or_an_earlier_one() {
        let builtin = Registry::builtin();
        let with_version = |v: &str| Registry { registry_version: v.into(), ..builtin.clone() };
        for newer in ["2026-12", "2026-12-fix", "2027-01-test", "2030-06"] {
            assert_eq!(with_version(newer).check_replaces(&builtin), Ok(()), "{newer}");
        }
        let older = with_version("2026-06").check_replaces(&builtin).unwrap_err();
        assert_eq!(older, "registry 2026-06 is older than registry 2026-12");
        let unknown = with_version("next").check_replaces(&builtin).unwrap_err();
        assert!(unknown.contains("\"next\" does not start with a year and month"), "{unknown}");
        let mut broken = with_version("2027-01");
        broken.entries.clear();
        assert!(broken.check_replaces(&builtin).is_err());
    }

    #[test]
    fn the_builtin_registry_follows_its_rules() {
        let registry = Registry::builtin();
        assert_eq!(registry.registry_version, "2026-12");
        let mut broken = registry.clone();
        broken.entries.retain(|e| e.id != "p2wsh_fresh");
        assert!(broken.check().unwrap_err().contains("any script"));
        let mut twice = registry.clone();
        twice.entries.push(registry.entries[0].clone());
        assert!(twice.check().unwrap_err().contains("twice"));
        let mut vendor = registry.clone();
        vendor.entries[2].output_script_bytes = Some(34);
        assert!(vendor.check().unwrap_err().contains("vendor"));
    }
}
