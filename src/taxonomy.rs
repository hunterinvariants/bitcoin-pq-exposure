//! Exposure classes, reason codes, flags and scenario outcomes
//! (sections 4 to 8 of `spec/exposure-taxonomy.md`).

use serde::{Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt;
use std::str::FromStr;

/// Exposure class. The declaration order is the precedence order of rule C1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExposureClass {
    /// The key is in the scriptPubKey itself.
    AtRestByType,
    /// The key, or the script containing it, has appeared on chain.
    AtRestByHistory,
    /// The key is known off chain, according to the user.
    AtRestDeclared,
    /// A hash hides the key. No reveal was found and none was declared.
    SpendOnly,
    /// No elliptic-curve key controls the output.
    NotApplicable,
    /// The scanner cannot analyse the script. Never to be read as safe.
    Unknown,
}

impl ExposureClass {
    /// The class as the report writes it, such as `at_rest_by_type`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AtRestByType => "at_rest_by_type",
            Self::AtRestByHistory => "at_rest_by_history",
            Self::AtRestDeclared => "at_rest_declared",
            Self::SpendOnly => "spend_only",
            Self::NotApplicable => "not_applicable",
            Self::Unknown => "unknown",
        }
    }

    /// Whether the key is exposed while the coins sit: one of the three
    /// `at_rest_*` classes.
    pub fn is_at_rest(self) -> bool {
        matches!(self, Self::AtRestByType | Self::AtRestByHistory | Self::AtRestDeclared)
    }
}

/// Defines a code enum whose variants are listed in spec order, with their
/// wire names. The derived `Ord` is therefore the canonical output order.
macro_rules! code_enum {
    ($(#[$meta:meta])* $name:ident { $( $variant:ident => $wire:literal $(, $class:ident)? ; )* }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name { $( #[doc = concat!("`", $wire, "`")] $variant, )* }

        impl $name {
            /// Every code, in spec order.
            pub const ALL: &'static [$name] = &[ $( $name::$variant, )* ];

            /// The code as the spec and the report write it.
            pub fn as_str(self) -> &'static str {
                match self { $( $name::$variant => $wire, )* }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = String;
            fn from_str(s: &str) -> Result<Self, String> {
                Self::ALL.iter().copied().find(|c| c.as_str() == s)
                    .ok_or_else(|| format!("unknown {}: {s}", stringify!($name)))
            }
        }

        impl Serialize for $name {
            fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                s.serialize_str(self.as_str())
            }
        }
    };
}

code_enum! {
    /// Reason code (section 5). Each code belongs to exactly one class.
    Reason {
        P2pk => "P2PK";
        BareMultisig => "BARE_MULTISIG";
        P2trOutputKey => "P2TR_OUTPUT_KEY";
        BareOtherKey => "BARE_OTHER_KEY";
        SpentSameScript => "SPENT_SAME_SCRIPT";
        SpentSiblingScript => "SPENT_SIBLING_SCRIPT";
        KeySeenElsewhere => "KEY_SEEN_ELSEWHERE";
        MempoolReveal => "MEMPOOL_REVEAL";
        XpubShared => "XPUB_SHARED";
        SignedMessage => "SIGNED_MESSAGE";
        LnChannelAnnounced => "LN_CHANNEL_ANNOUNCED";
        ForkChainSpend => "FORK_CHAIN_SPEND";
        BroadcastUnconfirmed => "BROADCAST_UNCONFIRMED";
        DeclaredOther => "DECLARED_OTHER";
        HashedNeverShown => "HASHED_NEVER_SHOWN";
        Unspendable => "UNSPENDABLE";
        NoEcKey => "NO_EC_KEY";
        UnknownWitnessVersion => "UNKNOWN_WITNESS_VERSION";
        UnparsedScript => "UNPARSED_SCRIPT";
    }
}

impl Reason {
    /// The class this reason belongs to (section 5).
    pub fn class(self) -> ExposureClass {
        use Reason::*;
        match self {
            P2pk | BareMultisig | P2trOutputKey | BareOtherKey => ExposureClass::AtRestByType,
            SpentSameScript | SpentSiblingScript | KeySeenElsewhere | MempoolReveal => ExposureClass::AtRestByHistory,
            XpubShared | SignedMessage | LnChannelAnnounced | ForkChainSpend | BroadcastUnconfirmed | DeclaredOther => {
                ExposureClass::AtRestDeclared
            }
            HashedNeverShown => ExposureClass::SpendOnly,
            Unspendable | NoEcKey => ExposureClass::NotApplicable,
            UnknownWitnessVersion | UnparsedScript => ExposureClass::Unknown,
        }
    }
}

code_enum! {
    /// Planning-relevant fact that is not exposure (section 6).
    /// `UNECONOMIC` is set only when a plan is made (section 11, rule P4).
    Flag {
        MultiUtxo => "MULTI_UTXO";
        ScriptUnknown => "SCRIPT_UNKNOWN";
        Uneconomic => "UNECONOMIC";
    }
}

code_enum! {
    /// Plan code (section 11). The first six name the action and why, the
    /// next two qualify a sweep, and the last one says that the group's
    /// keys hold coins the plan leaves out.
    PlanCode {
        ExposedAtRest => "EXPOSED_AT_REST";
        HoldNotExposed => "HOLD_NOT_EXPOSED";
        HoldUneconomic => "HOLD_UNECONOMIC";
        HoldNoKey => "HOLD_NO_KEY";
        ReviewUnknown => "REVIEW_UNKNOWN";
        NoUtxo => "NO_UTXO";
        Split => "SPLIT";
        SizeUnknown => "SIZE_UNKNOWN";
        OutsideScanSet => "OUTSIDE_SCAN_SET";
    }
}

/// Rule C1: the class is the highest-precedence class among the reasons.
pub fn class_of(reasons: &BTreeSet<Reason>) -> Option<ExposureClass> {
    reasons.iter().map(|r| r.class()).min()
}

/// What a scenario means for a key group (section 8).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The attacker of the scenario can take the coins while they sit.
    Affected,
    /// Safe while the coins sit; every spend that needs an elliptic-curve
    /// signature can be raced.
    AffectedOnSpend,
    /// The attacker of the scenario cannot take the coins.
    NotAffected,
    /// The class is `unknown`, and so is the outcome.
    Unknown,
}

/// Scenario set `2026-12` (section 8). Outcomes follow from the class alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Scenarios {
    /// An attacker who needs longer than a transaction takes to confirm.
    pub long_exposure: Outcome,
    /// An attacker who is done before a transaction confirms.
    pub short_exposure: Outcome,
}

/// The outcomes of scenario set `2026-12` for a class.
pub fn scenarios(class: ExposureClass) -> Scenarios {
    use Outcome::*;
    let (long_exposure, short_exposure) = match class {
        ExposureClass::AtRestByType | ExposureClass::AtRestByHistory | ExposureClass::AtRestDeclared => {
            (Affected, Affected)
        }
        ExposureClass::SpendOnly => (NotAffected, AffectedOnSpend),
        ExposureClass::NotApplicable => (NotAffected, NotAffected),
        ExposureClass::Unknown => (Unknown, Unknown),
    };
    Scenarios { long_exposure, short_exposure }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_sort_in_spec_order() {
        for r in Reason::ALL {
            assert_eq!(r.as_str().parse::<Reason>().unwrap(), *r);
        }
        assert_eq!(Reason::ALL.len(), 19);
        let mut sorted = Reason::ALL.to_vec();
        sorted.sort();
        assert_eq!(sorted, Reason::ALL);
        assert!("ADDRESS_REUSED".parse::<Reason>().is_err());
    }

    #[test]
    fn class_is_highest_precedence() {
        let set: BTreeSet<Reason> = [Reason::XpubShared, Reason::SpentSameScript].into();
        assert_eq!(class_of(&set), Some(ExposureClass::AtRestByHistory));
        assert_eq!(class_of(&BTreeSet::new()), None);
    }
}
