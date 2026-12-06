//! The batch: the transactions of a build and what they were built from
//! (section 13). It is kept apart from the report, which is made to be
//! passed on: a batch names the holder's new scripts.

use crate::plan::{Feerate, InputKind};
use crate::scan::Coin;
use crate::source::AsOf;
use base64::Engine;
use serde::{Serialize, Serializer};

/// Why a sweep group is not built. A group gets the first that applies, in
/// this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum BuildCode {
    /// The cost model cannot size the sweep, so its fee cannot be set.
    NoSize,
    /// No destination was given for a target that takes the group.
    NoDestination,
    /// A transaction of the group would pay more than the cap.
    AboveFeeCap,
    /// A transaction of the group would leave less than the dust threshold.
    BelowDust,
}

impl BuildCode {
    /// Every code, in the order of section 13.
    pub const ALL: [BuildCode; 4] = [Self::NoSize, Self::NoDestination, Self::AboveFeeCap, Self::BelowDust];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoSize => "NO_SIZE",
            Self::NoDestination => "NO_DESTINATION",
            Self::AboveFeeCap => "ABOVE_FEE_CAP",
            Self::BelowDust => "BELOW_DUST",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Batch {
    pub spec_version: &'static str,
    pub registry_version: String,
    pub as_of: AsOf,
    pub parameters: BatchParameters,
    /// One for each destination given, in that order.
    pub destinations: Vec<DestinationUse>,
    /// In rank order, then by number.
    pub transactions: Vec<BuiltTransaction>,
    pub not_built: Vec<NotBuilt>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BatchParameters {
    pub feerate_sat_vb: Feerate,
    pub max_fee_sat: u64,
}

/// The indexes a batch took from one destination, and those it skipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DestinationUse {
    pub account: String,
    pub target: String,
    pub first_index: u32,
    pub used: Vec<u32>,
    pub skipped: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuiltTransaction {
    pub key_group: String,
    pub rank: usize,
    /// 1 to `of`, in batch order.
    pub number: usize,
    pub of: usize,
    pub target: String,
    pub inputs: Vec<BuiltInput>,
    pub destination: Paid,
    pub est_vbytes: u64,
    pub fee_sat: u64,
    /// The value of the output.
    pub value_sat: u64,
    /// The id of the transaction as built. It stays the same after signing
    /// only if every input is a segwit input.
    pub unsigned_txid: String,
    /// The PSBT, serialized as BIP-174 says. Base64 in JSON.
    #[serde(serialize_with = "base64_string")]
    pub psbt: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuiltInput {
    pub outpoint: String,
    pub value_sat: u64,
    pub input: InputKind,
}

impl BuiltInput {
    pub(super) fn from_coin(coin: &Coin) -> Self {
        Self {
            outpoint: format!("{}:{}", coin.txid, coin.vout),
            value_sat: coin.value_sat,
            input: coin.kind.clone().expect("a built input has a known kind"),
        }
    }
}

/// Where a transaction pays to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Paid {
    pub account: String,
    pub index: u32,
    pub script_pubkey: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotBuilt {
    pub key_group: String,
    pub rank: usize,
    pub code: BuildCode,
}

fn base64_string<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&base64::engine::general_purpose::STANDARD.encode(bytes))
}
