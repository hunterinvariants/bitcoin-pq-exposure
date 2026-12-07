//! One key group: its class, reasons, evidence, flags and attributes
//! (sections 4 to 6), and its unspent outputs.

use super::chain::on_chain;
use super::entry::Entry;
use super::report::{Attributes, Evidence, Exposure, KeyGroup, OutputEntry, OutsideScanSet};
use super::set::Members;
use crate::script::{parse_script, sha256};
use crate::taxonomy::{class_of, scenarios, ExposureClass, Flag, Reason};
use std::collections::BTreeSet;

/// The key group of these scripts, without options or a plan. The first
/// entry names the group.
pub(super) fn key_group(group: &Members) -> KeyGroup {
    let members = group.entries.as_slice();
    let (class, reasons) = class_and_reasons(members);
    let evidence = evidence(members);
    let utxos = members.iter().map(|e| e.history.utxos.len()).sum();
    KeyGroup {
        id: group_id(members),
        scripts: members.iter().map(|e| hex::encode(&e.spk)).collect(),
        accounts: members.iter().flat_map(|e| &e.accounts).cloned().collect::<BTreeSet<_>>().into_iter().collect(),
        utxos,
        value_sat: members.iter().flat_map(|e| &e.history.utxos).map(|u| u.value_sat).sum(),
        outside_scan_set: outside_scan_set(group),
        exposure: Exposure {
            class,
            reasons: reasons.into_iter().collect(),
            exposed_since_height: evidence.iter().map(|e| e.height).min(),
            evidence,
        },
        flags: flags(members, utxos),
        attributes: attributes(members),
        scenarios: scenarios(class),
        options: Vec::new(),
        plan: None,
    }
}

/// What the group holds outside the scan set, if anything.
fn outside_scan_set(group: &Members) -> Option<OutsideScanSet> {
    if group.outside.is_empty() {
        return None;
    }
    let utxos = || group.outside.iter().flat_map(|(_, history)| &history.utxos);
    Some(OutsideScanSet {
        scripts: group.outside.iter().map(|(spk, _)| hex::encode(spk)).collect(),
        utxos: utxos().count(),
        value_sat: utxos().map(|u| u.value_sat).sum(),
    })
}

/// The unspent outputs of the group, in the scan set and outside it, as the
/// report lists them.
pub(super) fn outputs(group: &Members, group_id: &str) -> Vec<OutputEntry> {
    let inside = group.entries.iter().map(|e| (e.spk.as_slice(), &e.history, false));
    let outside = group.outside.iter().map(|(spk, history)| (*spk, *history, true));
    let mut outputs = Vec::new();
    for (spk, history, outside_scan_set) in inside.chain(outside) {
        let script_type = parse_script(spk).type_name();
        for u in &history.utxos {
            outputs.push(OutputEntry {
                outpoint: format!("{}:{}", u.txid, u.vout),
                value_sat: u.value_sat,
                script_pubkey: hex::encode(spk),
                script_type,
                key_group: group_id.to_string(),
                outside_scan_set,
            });
        }
    }
    outputs
}

/// `kg_` and the first 16 hex characters of the SHA-256 of the first script.
fn group_id(members: &[&Entry]) -> String {
    format!("kg_{}", &hex::encode(sha256(&members[0].spk))[..16])
}

/// The reasons of the group and the class they give (section 4).
fn class_and_reasons(members: &[&Entry]) -> (ExposureClass, BTreeSet<Reason>) {
    // Rule C6: a key in the clear in a script is public only once that
    // script has appeared on chain. If nothing of the group ever has, the
    // scripts are classified as they stand.
    let funded: Vec<&Entry> = members.iter().copied().filter(|e| on_chain(&e.history)).collect();
    let typed: &[&Entry] = if funded.is_empty() { members } else { &funded };

    let mut reasons: BTreeSet<Reason> = typed.iter().filter_map(|e| e.parsed.type_reason()).collect();
    for e in members {
        reasons.extend(e.evidence.keys().copied());
        reasons.extend(e.declared.iter().copied());
    }
    let at_rest = reasons.iter().any(|r| r.class().is_at_rest());
    if !at_rest && members.iter().any(|e| e.parsed.is_hashed()) {
        reasons.insert(Reason::HashedNeverShown); // rule C2
    }
    let class = class_of(&reasons).expect("a script has a type reason or is hashed");
    (class, reasons)
}

/// The evidence of every member, by reason and then earliest first, each
/// once.
fn evidence(members: &[&Entry]) -> Vec<Evidence> {
    let mut evidence: Vec<Evidence> = members.iter().flat_map(|e| e.evidence.values().cloned()).collect();
    evidence.sort_by(|a, b| (a.reason, a.order()).cmp(&(b.reason, b.order())));
    evidence.dedup();
    evidence
}

/// The flags of section 6. `UNECONOMIC` comes with the plan.
fn flags(members: &[&Entry], utxos: usize) -> Vec<Flag> {
    let mut flags = Vec::new();
    if utxos >= 2 {
        flags.push(Flag::MultiUtxo);
    }
    if members.iter().any(|e| e.is_unopened()) {
        flags.push(Flag::ScriptUnknown);
    }
    flags
}

/// The keys needed and the keys in total, stated only when every script of
/// the group agrees.
fn attributes(members: &[&Entry]) -> Option<Attributes> {
    let counts: BTreeSet<Option<(u8, u8)>> = members.iter().map(|e| e.key_counts).collect();
    match (counts.len(), counts.into_iter().next().flatten()) {
        (1, Some((keys_required, keys_total))) => Some(Attributes { keys_required, keys_total }),
        _ => None,
    }
}
