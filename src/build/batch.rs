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

    /// The code as the spec and the batch write it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoSize => "NO_SIZE",
            Self::NoDestination => "NO_DESTINATION",
            Self::AboveFeeCap => "ABOVE_FEE_CAP",
            Self::BelowDust => "BELOW_DUST",
        }
    }
}

/// The unsigned transactions of a plan (section 13), as `batch.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Batch {
    /// The version of the spec the batch follows.
    pub spec_version: &'static str,
    /// The version of the registry the plan was made with.
    pub registry_version: String,
    /// The block the chain was read at.
    pub as_of: AsOf,
    /// The feerate and the fee cap.
    pub parameters: BatchParameters,
    /// One for each destination given, in that order.
    pub destinations: Vec<DestinationUse>,
    /// In rank order, then by number.
    pub transactions: Vec<BuiltTransaction>,
    /// The sweeps that were not built, and why.
    pub not_built: Vec<NotBuilt>,
}

/// What a batch was built with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BatchParameters {
    /// The feerate of the plan, in sat/vB.
    pub feerate_sat_vb: Feerate,
    /// The most one transaction may pay in fees, in satoshis (rule T5).
    pub max_fee_sat: u64,
}

/// The indexes a batch took from one destination, and those it skipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DestinationUse {
    /// The account id of the destination descriptor.
    pub account: String,
    /// The registry target it pays to.
    pub target: String,
    /// The first index tried.
    pub first_index: u32,
    /// The indexes paid to, in order.
    pub used: Vec<u32>,
    /// The indexes passed over because a script or key of theirs was seen
    /// (rule T3).
    pub skipped: Vec<u32>,
}

/// One unsigned transaction of the batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuiltTransaction {
    /// The key group it sweeps.
    pub key_group: String,
    /// The group's rank in the plan.
    pub rank: usize,
    /// 1 to `of`, in batch order.
    pub number: usize,
    /// The transactions of the group.
    pub of: usize,
    /// The registry target it pays to.
    pub target: String,
    /// The outputs it spends.
    pub inputs: Vec<BuiltInput>,
    /// Where it pays to.
    pub destination: Paid,
    /// Its estimated size in vbytes.
    pub est_vbytes: u64,
    /// Its fee in satoshis.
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

/// One input of a built transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BuiltInput {
    /// `txid:vout` of the output it spends.
    pub outpoint: String,
    /// The value of that output, in satoshis.
    pub value_sat: u64,
    /// What spending it takes.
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
    /// The account id of the destination descriptor.
    pub account: String,
    /// The derivation index.
    pub index: u32,
    /// The script paid to, in hex.
    pub script_pubkey: String,
}

/// A sweep of the plan that the batch does not hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NotBuilt {
    /// The key group.
    pub key_group: String,
    /// Its rank in the plan.
    pub rank: usize,
    /// Why it was not built.
    pub code: BuildCode,
}

fn base64_string<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&base64::engine::general_purpose::STANDARD.encode(bytes))
}
