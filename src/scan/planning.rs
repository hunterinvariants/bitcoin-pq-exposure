//! From the scan to the planner and to a build (sections 10, 11 and 13):
//! what spending each unspent output takes, and the plan written back into
//! the key groups.

use super::entry::Entry;
use super::report::KeyGroup;
use super::sightings::KeyLengths;
use crate::plan::{self, InputKind, PlanGroup, PlanUtxo, Planning, COMPRESSED_KEY_BYTES};
use crate::script::{parse_script, ParsedScript};
use crate::taxonomy::{Flag, PlanCode};
use std::collections::{BTreeMap, BTreeSet};

/// One unspent output of a key group, with what spending it takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coin {
    /// The transaction that created it.
    pub txid: String,
    /// Its index in that transaction.
    pub vout: u32,
    /// Its value in satoshis.
    pub value_sat: u64,
    /// Its script.
    pub script_pubkey: Vec<u8>,
    /// `None` where the scan does not know what spending it takes.
    pub kind: Option<InputKind>,
    /// The redeem script of a P2SH output, where the scan knows it.
    pub redeem_script: Option<Vec<u8>>,
    /// The descriptor of the account the script comes from, at its index,
    /// where it comes from one: what a signer needs to find its keys
    /// (section 13, rule T6).
    pub descriptor: Option<String>,
}

/// What the scan knows beyond its report. A build of unsigned transactions
/// (section 13) starts from this and the report.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanData {
    /// The unspent outputs of each key group, by key group id, in outpoint
    /// order.
    pub coins: BTreeMap<String, Vec<Coin>>,
    /// The scan set.
    pub scripts: BTreeSet<Vec<u8>>,
    /// Every key the scan saw, compressed: in the inputs that spent a script
    /// of the scan set, in the clear in a script, or behind the script of an
    /// account.
    pub keys: BTreeSet<[u8; 33]>,
}

/// The unspent outputs of a key group, in outpoint order. `key_bytes` maps a
/// key hash to the length of the key behind it, for every key the scan has
/// seen.
pub(super) fn coins(members: &[&Entry], key_bytes: &KeyLengths) -> Vec<Coin> {
    let mut coins = Vec::new();
    for entry in members {
        let kind = input_kind(entry, key_bytes);
        let redeem_script = matches!(entry.parsed, ParsedScript::P2sh { .. }).then(|| entry.redeem_script.clone());
        for u in &entry.history.utxos {
            coins.push(Coin {
                txid: u.txid.clone(),
                vout: u.vout,
                value_sat: u.value_sat,
                script_pubkey: entry.spk.clone(),
                kind: kind.clone(),
                redeem_script: redeem_script.clone().flatten(),
                descriptor: entry.descriptor.clone(),
            });
        }
    }
    coins.sort_by(|a, b| (&a.txid, a.vout).cmp(&(&b.txid, b.vout)));
    coins
}

/// The key group as the planner sees it.
pub(super) fn plan_group(group: &KeyGroup, coins: &[Coin]) -> PlanGroup {
    let utxos = coins
        .iter()
        .map(|c| PlanUtxo { txid: c.txid.clone(), vout: c.vout, value_sat: c.value_sat, kind: c.kind.clone() })
        .collect();
    PlanGroup {
        id: group.id.clone(),
        class: group.exposure.class,
        keys_total: group.attributes.map(|a| a.keys_total),
        utxos,
    }
}

/// Plans the groups and writes options, plan and `UNECONOMIC` into them.
/// `plan_groups` are in the order of `key_groups`. A group that holds
/// coins outside the scan set gets `OUTSIDE_SCAN_SET`: the plan is made for
/// the scan set and leaves them out.
pub(super) fn apply(key_groups: &mut [KeyGroup], plan_groups: &[PlanGroup], planning: &Planning) {
    for (group, mut answer) in key_groups.iter_mut().zip(plan::plan(plan_groups, planning)) {
        debug_assert_eq!(group.id, answer.id);
        if answer.uneconomic {
            group.flags.push(Flag::Uneconomic);
        }
        if group.outside_scan_set.is_some() {
            answer.plan.codes.push(PlanCode::OutsideScanSet);
        }
        group.options = answer.options;
        group.plan = Some(answer.plan);
    }
}

/// What spending an output of this script takes, as far as the scan knows
/// (section 10).
fn input_kind(entry: &Entry, key_bytes: &KeyLengths) -> Option<InputKind> {
    let key_or_compressed = |h: &[u8; 20]| key_bytes.get(h).copied().unwrap_or(COMPRESSED_KEY_BYTES);
    let kind = match &entry.parsed {
        ParsedScript::P2pk { .. } => InputKind::P2pk,
        ParsedScript::P2pkh { key_hash } => InputKind::P2pkh { key_bytes: *key_bytes.get(key_hash)? },
        ParsedScript::P2wpkh { key_hash } => InputKind::P2wpkh { key_bytes: key_or_compressed(key_hash) },
        ParsedScript::P2sh { .. } => {
            let redeem_script = entry.redeem_script.clone()?;
            match parse_script(&redeem_script) {
                ParsedScript::P2wpkh { key_hash } => InputKind::P2shP2wpkh { key_bytes: key_or_compressed(&key_hash) },
                ParsedScript::P2wsh { .. } => InputKind::P2shP2wsh { witness_script: entry.witness_script.clone()? },
                _ => InputKind::P2sh { redeem_script },
            }
        }
        ParsedScript::P2wsh { .. } => InputKind::P2wsh { witness_script: entry.witness_script.clone()? },
        ParsedScript::P2tr { .. } => InputKind::P2trKeyPath,
        ParsedScript::BareMultisig { m, .. } => InputKind::BareMultisig { required: *m },
        _ => return None,
    };
    Some(kind)
}
