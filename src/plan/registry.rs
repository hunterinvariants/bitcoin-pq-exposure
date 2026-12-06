//! The migration-target registry (section 9): what a key group can be moved
//! to, and the rules a registry must meet.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Section 9.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetStatus {
    Standard,
    Nonstandard,
    Draft,
    Research,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CostBasis {
    Exact,
    Estimate,
    Vendor,
}

impl TargetStatus {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scenario {
    LongExposure,
    ShortExposure,
}

/// One output construction a group can be moved to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryEntry {
    pub id: String,
    pub construction: String,
    pub status: TargetStatus,
    pub spec: String,
    pub cost_basis: CostBasis,
    pub protects: Vec<Scenario>,
    pub keys: Keys,
    /// Length of the scriptPubKey a sweep pays to. `None` where the registry
    /// gives no size.
    pub output_script_bytes: Option<usize>,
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
    pub registry_version: String,
    pub entries: Vec<RegistryEntry>,
}

impl Registry {
    /// Checks the rules of section 9 and returns the registry.
    pub fn from_entries(registry_version: &str, entries: Vec<RegistryEntry>) -> Result<Self, String> {
        let registry = Self { registry_version: registry_version.to_string(), entries };
        registry.check()?;
        Ok(registry)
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

#[cfg(test)]
mod tests {
    use super::*;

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
