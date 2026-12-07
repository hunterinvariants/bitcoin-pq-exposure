//! The report (section 12) and the parts it is made of.

use super::request::{Account, Declaration, Target};
use crate::plan::{Action, Feerate, MigrationOption, PlanEntry};
use crate::source::{AsOf, OutputRef, Spend};
use crate::taxonomy::{ExposureClass, Flag, Reason, Scenarios};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// The version of the spec the report follows.
pub const SPEC_VERSION: &str = "0.5.0";
/// The scenario set whose outcomes the report gives (spec section 8).
pub const SCENARIO_SET: &str = "2026-12";
/// This crate implements detection level 1 (spec section 7).
pub const DETECTION_LEVEL: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
/// What kind of chain data a piece of evidence points to.
pub enum EvidenceKind {
    /// An input of a transaction, by `vin`.
    Input,
    /// An output of a transaction, by `vout`.
    Output,
}

/// Where a key or script was revealed (section 5.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
    /// The reason this evidence is for.
    pub reason: Reason,
    /// An input or an output.
    pub kind: EvidenceKind,
    /// The transaction that shows the key or the script.
    pub txid: String,
    /// The input, for an input.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vin: Option<u32>,
    /// The output, for an output.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vout: Option<u32>,
    /// The height of the block the transaction confirmed in.
    pub height: u32,
    /// For `SPENT_SIBLING_SCRIPT`: the script the input spent, in hex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sibling_script: Option<String>,
}

impl Evidence {
    /// An input that showed the key, or the script behind the hash.
    pub(super) fn input(reason: Reason, spend: &Spend, sibling: Option<&[u8]>) -> Self {
        Self {
            reason,
            kind: EvidenceKind::Input,
            txid: spend.txid.clone(),
            vin: Some(spend.vin),
            vout: None,
            height: spend.height,
            sibling_script: sibling.map(hex::encode),
        }
    }

    /// An output that has the key in the clear.
    pub(super) fn output(reason: Reason, output: &OutputRef) -> Self {
        Self {
            reason,
            kind: EvidenceKind::Output,
            txid: output.txid.clone(),
            vin: None,
            vout: Some(output.vout),
            height: output.height,
            sibling_script: None,
        }
    }

    /// Earliest first.
    pub(super) fn order(&self) -> (u32, &str, Option<u32>, Option<u32>) {
        (self.height, &self.txid, self.vin, self.vout)
    }
}

/// The exposure of a key group (sections 4 and 5).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exposure {
    /// The class, from the reasons by rule C1.
    pub class: ExposureClass,
    /// Every reason that applies, in spec order.
    pub reasons: Vec<Reason>,
    /// The chain data behind the history reasons, earliest first.
    pub evidence: Vec<Evidence>,
    /// The lowest height among the evidence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exposed_since_height: Option<u32>,
}

/// How many keys a spend of a group's script needs, of how many.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Attributes {
    /// The keys a spend needs, and so the keys an attacker must break.
    pub keys_required: u8,
    /// The keys in the script.
    pub keys_total: u8,
}

/// The scripts outside the scan set that a key of a group can lock and that
/// hold unspent outputs (section 7, level 1 duty 3), with what they hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutsideScanSet {
    /// The scripts, in hex.
    pub scripts: Vec<String>,
    /// Their unspent outputs.
    pub utxos: usize,
    /// The value of those outputs, in satoshis.
    pub value_sat: u64,
}

/// Scripts that share a key, classified together (section 3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyGroup {
    /// `kg_` and the first 16 hex characters of the SHA-256 of its first
    /// script.
    pub id: String,
    /// Its scripts in the scan set, in hex.
    pub scripts: Vec<String>,
    /// The accounts its scripts were derived from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<String>,
    /// The unspent outputs of its scripts in the scan set.
    pub utxos: usize,
    /// The value of those outputs, in satoshis.
    pub value_sat: u64,
    /// Not in `utxos`, `value_sat`, the options or the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_scan_set: Option<OutsideScanSet>,
    /// How far its keys are exposed, and why.
    pub exposure: Exposure,
    /// Facts for planning that are not exposure (section 6).
    pub flags: Vec<Flag>,
    /// Keys required and in total, for a script with a known number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Attributes>,
    /// What each scenario of the set means for it.
    pub scenarios: Scenarios,
    /// Registry targets this group can move to, in registry order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<MigrationOption>,
    /// What the plan does with it, when a plan was made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanEntry>,
}

/// One unspent output, pointing to its key group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutputEntry {
    /// `txid:vout`.
    pub outpoint: String,
    /// Its value in satoshis.
    pub value_sat: u64,
    /// Its scriptPubKey, in hex.
    pub script_pubkey: String,
    /// The shape of the scriptPubKey, such as `p2wpkh` (section 12).
    pub script_type: &'static str,
    /// The id of its key group.
    pub key_group: String,
    /// The script is not in the scan set: one of the group's
    /// [`OutsideScanSet`] scripts.
    #[serde(skip_serializing_if = "is_false")]
    pub outside_scan_set: bool,
}

fn is_false(b: &bool) -> bool {
    !b
}

/// Where the chain data came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Backend {
    /// The kind of source, such as `esplora` or `electrum`.
    pub kind: &'static str,
    /// The detection level of the scan (section 7).
    pub detection_level: u8,
}

/// A declaration as the report repeats it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclarationEcho {
    /// The declared code.
    pub code: Reason,
    /// The script it was made for, in hex.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    /// The account it was made for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// The note that came with it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// An account as the report lists it: by its id, never by its key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountEcho {
    /// See [`account_id`](crate::account_id).
    pub id: String,
    /// The gap limit its scripts were found with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap_limit: Option<u32>,
    /// How many derived scripts were looked up.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts_checked: Option<usize>,
    /// Scripts of the account that are in the scan set.
    pub scripts: usize,
}

/// Key groups, unspent outputs and value, summed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ClassTotals {
    /// Key groups.
    pub key_groups: usize,
    /// Their unspent outputs.
    pub utxos: usize,
    /// The value of those outputs, in satoshis.
    pub value_sat: u64,
}

/// Totals of one plan action. The sizes and fees cover the sweeps whose
/// size is known, at the default target.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ActionTotals {
    /// Key groups.
    pub key_groups: usize,
    /// Their unspent outputs.
    pub utxos: usize,
    /// The value of those outputs, in satoshis.
    pub value_sat: u64,
    /// For `sweep`: the transactions of the sweeps.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<usize>,
    /// For `sweep`: their estimated size in vbytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub est_vbytes: Option<u64>,
    /// For `sweep`: their fees in satoshis.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_sat: Option<u64>,
    /// Sweeps whose size the cost model cannot give (`SIZE_UNKNOWN`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_unknown: Option<usize>,
}

/// The totals of the report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    /// Per class, for the scan set.
    pub by_class: BTreeMap<ExposureClass, ClassTotals>,
    /// What the groups of each class hold outside the scan set: the groups
    /// that hold something there, and their outputs.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub outside_scan_set: BTreeMap<ExposureClass, ClassTotals>,
    /// Per plan action, for the scan set, when a plan was made.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub by_action: BTreeMap<Action, ActionTotals>,
}

/// What the plan was made with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parameters {
    /// The feerate of the plan, in sat/vB.
    pub feerate_sat_vb: Feerate,
}

/// The report (section 12). `registry_version`, `parameters`, the options
/// and the plan are there when the scan was given a
/// [`Planning`](crate::plan::Planning).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    /// [`SPEC_VERSION`].
    pub spec_version: &'static str,
    /// [`SCENARIO_SET`].
    pub scenario_set: &'static str,
    /// The version of the registry the plan was made with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry_version: Option<String>,
    /// The block the chain was read at.
    pub as_of: AsOf,
    /// Where the chain data came from.
    pub backend: Backend,
    /// What the plan was made with.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Parameters>,
    /// The accounts the scripts were derived from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<AccountEcho>,
    /// The declarations, sorted, each once.
    pub declarations: Vec<DeclarationEcho>,
    /// Every unspent output of the scan set, and those outside it that the
    /// keys can spend.
    pub outputs: Vec<OutputEntry>,
    /// The key groups.
    pub key_groups: Vec<KeyGroup>,
    /// The totals.
    pub summary: Summary,
}

/// The declarations of the request as the report repeats them: sorted, each
/// once.
pub(super) fn echo_declarations(declarations: &[Declaration]) -> Vec<DeclarationEcho> {
    let mut echoes: Vec<DeclarationEcho> = declarations
        .iter()
        .map(|d| DeclarationEcho {
            code: d.code,
            script: match &d.target {
                Target::Script(script) => Some(hex::encode(script)),
                _ => None,
            },
            account: match &d.target {
                Target::Account(id) => Some(id.clone()),
                _ => None,
            },
            note: d.note.clone(),
        })
        .collect();
    echoes.sort_by(|a, b| (a.code, &a.script, &a.account, &a.note).cmp(&(b.code, &b.script, &b.account, &b.note)));
    echoes.dedup();
    echoes
}

/// The accounts of the request as the report repeats them, by id.
pub(super) fn echo_accounts(accounts: &[Account]) -> Vec<AccountEcho> {
    let mut echoes: Vec<AccountEcho> = accounts
        .iter()
        .map(|a| AccountEcho {
            id: a.id.clone(),
            gap_limit: a.gap_limit,
            scripts_checked: a.scripts_checked,
            scripts: a.scripts.iter().map(|s| &s.script_pubkey).collect::<BTreeSet<_>>().len(),
        })
        .collect();
    echoes.sort_by(|a, b| a.id.cmp(&b.id));
    echoes
}
