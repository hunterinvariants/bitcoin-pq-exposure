//! The totals of the report: per class, in the scan set and outside it, and
//! per action where there is a plan.

use super::report::{ActionTotals, ClassTotals, KeyGroup, Summary};
use crate::plan::{Action, PlanEntry};
use std::collections::BTreeMap;

pub(super) fn summarize(key_groups: &[KeyGroup]) -> Summary {
    let mut by_class: BTreeMap<_, ClassTotals> = BTreeMap::new();
    let mut outside_scan_set: BTreeMap<_, ClassTotals> = BTreeMap::new();
    let mut by_action: BTreeMap<Action, ActionTotals> = BTreeMap::new();
    for g in key_groups {
        let totals = by_class.entry(g.exposure.class).or_default();
        totals.key_groups += 1;
        totals.utxos += g.utxos;
        totals.value_sat += g.value_sat;
        if let Some(outside) = &g.outside_scan_set {
            let totals = outside_scan_set.entry(g.exposure.class).or_default();
            totals.key_groups += 1;
            totals.utxos += outside.utxos;
            totals.value_sat += outside.value_sat;
        }
        if let Some(entry) = &g.plan {
            add_to_action(by_action.entry(entry.action).or_default(), g, entry);
        }
    }
    Summary { by_class, outside_scan_set, by_action }
}

/// Counts the group under its action. A sweep adds its size and fee at its
/// target, or counts as `size_unknown`.
fn add_to_action(totals: &mut ActionTotals, g: &KeyGroup, entry: &PlanEntry) {
    totals.key_groups += 1;
    totals.utxos += g.utxos;
    totals.value_sat += g.value_sat;
    if entry.action != Action::Sweep {
        return;
    }
    let chosen = g.options.iter().find(|o| Some(&o.target) == entry.target.as_ref());
    match chosen.and_then(|o| Some((o.transactions?, o.est_vbytes?, o.fee_sat?))) {
        Some((transactions, vbytes, fee)) => {
            *totals.transactions.get_or_insert(0) += transactions;
            *totals.est_vbytes.get_or_insert(0) += vbytes;
            *totals.fee_sat.get_or_insert(0) += fee;
        }
        None => *totals.size_unknown.get_or_insert(0) += 1,
    }
}
