//! The target of a sweep group and the transactions it is split into, with
//! their fees (rules T1, T2 and T5).

use super::batch::BuildCode;
use super::{BuildRequest, SweepGroup};
use crate::plan::{
    batch_sizes, dust_threshold, transaction_weight, vbytes, InputWeight, Keys, RegistryEntry, TargetStatus,
};
use crate::scan::Coin;

/// A group that can be built.
pub(super) struct Planned {
    /// Index of the destination, in the request and in its targets.
    pub destination: usize,
    /// In batch order.
    pub transactions: Vec<PlannedTransaction>,
}

pub(super) struct PlannedTransaction {
    pub coins: Vec<Coin>,
    pub vbytes: u64,
    pub fee_sat: u64,
    /// What the output carries: the inputs minus the fee.
    pub value_sat: u64,
}

/// The transactions of one group, or the code that says why it is not
/// built. Codes are checked in the order of the table of section 13.
pub(super) fn plan(
    group: &SweepGroup,
    request: &BuildRequest,
    targets: &[&RegistryEntry],
) -> Result<Planned, BuildCode> {
    // the order of rule P1, as the plan priced it
    let mut coins = group.coins.clone();
    coins.sort_by(|a, b| (&a.txid, a.vout).cmp(&(&b.txid, b.vout)));
    let weights: Vec<InputWeight> = coins
        .iter()
        .map(|c| Some(c.kind.as_ref()?.template()?.weight()))
        .collect::<Option<_>>()
        .ok_or(BuildCode::NoSize)?;
    let destination = choose(group, request, targets).ok_or(BuildCode::NoDestination)?;
    let bytes = targets[destination].output_script_bytes.expect("a standard target has a size");

    let mut transactions = Vec::new();
    let mut start = 0;
    let mut below_dust = false;
    for n in batch_sizes(&weights, bytes) {
        let range = start..start + n;
        start += n;
        let size = vbytes(transaction_weight(&weights[range.clone()], bytes));
        let fee_sat = request.planning.feerate.fee(size);
        let value_in: u64 = coins[range.clone()].iter().map(|c| c.value_sat).sum();
        below_dust |= value_in < fee_sat.saturating_add(dust_threshold(bytes));
        transactions.push(PlannedTransaction {
            coins: coins[range].to_vec(),
            vbytes: size,
            fee_sat,
            value_sat: value_in.saturating_sub(fee_sat),
        });
    }
    if transactions.iter().any(|t| t.fee_sat > request.max_fee_sat) {
        return Err(BuildCode::AboveFeeCap);
    }
    if below_dust {
        return Err(BuildCode::BelowDust);
    }
    Ok(Planned { destination, transactions })
}

/// Rule T2: the default target if it has a destination, else the first other
/// standard target, in registry order, that takes the group and has one.
fn choose(group: &SweepGroup, request: &BuildRequest, targets: &[&RegistryEntry]) -> Option<usize> {
    if let Some(i) = targets.iter().position(|t| t.id == group.target) {
        return Some(i);
    }
    let takes = |e: &RegistryEntry| e.keys == Keys::Any || group.keys_total == Some(1);
    request
        .planning
        .registry
        .entries
        .iter()
        .filter(|e| e.status == TargetStatus::Standard && takes(e))
        .find_map(|e| targets.iter().position(|t| t.id == e.id))
}
