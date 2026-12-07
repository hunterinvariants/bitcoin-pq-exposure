//! The report (section 12) and the parts it is made of.

use super::request::{Account, Declaration, Target};
use crate::plan::{Action, Feerate, MigrationOption, PlanEntry};
use crate::source::{AsOf, OutputRef, Spend};
use crate::taxonomy::{ExposureClass, Flag, Reason, Scenarios};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

pub const SPEC_VERSION: &str = "0.5.0";
pub const SCENARIO_SET: &str = "2026-12";
/// This crate implements detection level 1 (spec section 7).
pub const DETECTION_LEVEL: u8 = 1;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceKind {
    Input,
    Output,
}

/// Where a key or script was revealed (section 5.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evidence {
    pub reason: Reason,
    pub kind: EvidenceKind,
    pub txid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vin: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vout: Option<u32>,
    pub height: u32,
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Exposure {
    pub class: ExposureClass,
    pub reasons: Vec<Reason>,
    pub evidence: Vec<Evidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exposed_since_height: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Attributes {
    pub keys_required: u8,
    pub keys_total: u8,
}

/// The scripts outside the scan set that a key of a group can lock and that
/// hold unspent outputs (section 7, level 1 duty 3), with what they hold.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutsideScanSet {
    pub scripts: Vec<String>,
    pub utxos: usize,
    pub value_sat: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeyGroup {
    pub id: String,
    pub scripts: Vec<String>,
    /// The accounts its scripts were derived from.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<String>,
    /// The unspent outputs of its scripts in the scan set.
    pub utxos: usize,
    pub value_sat: u64,
    /// Not in `utxos`, `value_sat`, the options or the plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_scan_set: Option<OutsideScanSet>,
    pub exposure: Exposure,
    pub flags: Vec<Flag>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributes: Option<Attributes>,
    pub scenarios: Scenarios,
    /// Registry targets this group can move to, in registry order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<MigrationOption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<PlanEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct OutputEntry {
    pub outpoint: String,
    pub value_sat: u64,
    pub script_pubkey: String,
    pub script_type: &'static str,
    pub key_group: String,
    /// The script is not in the scan set: one of the group's
    /// [`OutsideScanSet`] scripts.
    #[serde(skip_serializing_if = "is_false")]
    pub outside_scan_set: bool,
}

fn is_false(b: &bool) -> bool {
    !b
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Backend {
    pub kind: &'static str,
    pub detection_level: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclarationEcho {
    pub code: Reason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AccountEcho {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gap_limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scripts_checked: Option<usize>,
    /// Scripts of the account that are in the scan set.
    pub scripts: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ClassTotals {
    pub key_groups: usize,
    pub utxos: usize,
    pub value_sat: u64,
}

/// Totals of one plan action. The sizes and fees cover the sweeps whose
/// size is known, at the default target.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ActionTotals {
    pub key_groups: usize,
    pub utxos: usize,
    pub value_sat: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub est_vbytes: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_sat: Option<u64>,
    /// Sweeps whose size the cost model cannot give (`SIZE_UNKNOWN`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_unknown: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub by_class: BTreeMap<ExposureClass, ClassTotals>,
    /// What the groups of each class hold outside the scan set: the groups
    /// that hold something there, and their outputs.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub outside_scan_set: BTreeMap<ExposureClass, ClassTotals>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub by_action: BTreeMap<Action, ActionTotals>,
}

/// What the plan was made with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Parameters {
    pub feerate_sat_vb: Feerate,
}

/// The report (section 12). `registry_version`, `parameters`, the options
/// and the plan are there when the scan was given a
/// [`Planning`](crate::plan::Planning).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub spec_version: &'static str,
    pub scenario_set: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry_version: Option<String>,
    pub as_of: AsOf,
    pub backend: Backend,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Parameters>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub accounts: Vec<AccountEcho>,
    pub declarations: Vec<DeclarationEcho>,
    pub outputs: Vec<OutputEntry>,
    pub key_groups: Vec<KeyGroup>,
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
