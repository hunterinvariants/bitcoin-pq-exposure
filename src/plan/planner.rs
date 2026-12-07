//! Rules P1 to P4 and P6 (section 11): what to do with each key group, to
//! which target, and in which order.

use super::feerate::Feerate;
use super::registry::{CostBasis, Keys, Registry, RegistryEntry, TargetStatus};
use super::sweep::{dust_threshold, sweep_cost, SweepCost};
use super::template::{InputKind, InputWeight};
use crate::taxonomy::{ExposureClass, PlanCode};
use serde::Serialize;

/// Everything a plan needs besides the key groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planning {
    /// The migration targets.
    pub registry: Registry,
    /// The feerate the sweeps are priced at.
    pub feerate: Feerate,
}

/// One unspent output of a key group, as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanUtxo {
    /// The transaction that created it.
    pub txid: String,
    /// Its index in that transaction.
    pub vout: u32,
    /// Its value in satoshis.
    pub value_sat: u64,
    /// `None` where the scanner does not know what spending it takes.
    pub kind: Option<InputKind>,
}

/// One key group, as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanGroup {
    /// The key group's id.
    pub id: String,
    /// Its exposure class.
    pub class: ExposureClass,
    /// From the group's attributes. `Some(1)` lets single-key targets in.
    pub keys_total: Option<u8>,
    /// Its unspent outputs in the scan set.
    pub utxos: Vec<PlanUtxo>,
}

/// What the plan does with a key group (rule P2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Move every output of the group to a target in one go.
    Sweep,
    /// Leave it: a hash hides the key, no key controls the outputs, or a
    /// sweep would leave less than dust.
    Hold,
    /// The scanner cannot analyse the script: a person looks at it.
    Review,
    /// The group holds nothing.
    None,
}

impl Action {
    /// The action as the report writes it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sweep => "sweep",
            Self::Hold => "hold",
            Self::Review => "review",
            Self::None => "none",
        }
    }
}

/// One target for one key group, with its cost where the cost can be given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MigrationOption {
    /// The registry id of the target.
    pub target: String,
    /// The target's status in the registry.
    pub status: TargetStatus,
    /// How far its size can be trusted.
    pub cost_basis: CostBasis,
    /// The transactions a sweep of the whole group to it takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactions: Option<usize>,
    /// Their estimated size in vbytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub est_vbytes: Option<u64>,
    /// Their fees in satoshis, at the plan's feerate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_sat: Option<u64>,
}

/// The plan for one key group (section 11).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlanEntry {
    /// What to do with it.
    pub action: Action,
    /// Why, and what qualifies it, in spec order.
    pub codes: Vec<PlanCode>,
    /// Rule P3, for `sweep` only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<usize>,
    /// The target a sweep goes to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

/// The planner's answer for one key group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupPlan {
    /// The key group's id.
    pub id: String,
    /// Every target that takes it, in registry order.
    pub options: Vec<MigrationOption>,
    /// Its plan entry.
    pub plan: PlanEntry,
    /// Rule P4: a sweep to its default target would leave less than dust.
    pub uneconomic: bool,
}

impl PlanEntry {
    fn unranked(action: Action, codes: Vec<PlanCode>, target: Option<String>) -> Self {
        Self { action, codes, rank: None, target }
    }
}

impl PlanGroup {
    fn value_sat(&self) -> u64 {
        self.utxos.iter().map(|u| u.value_sat).sum()
    }

    /// The inputs in outpoint order, or `None` if one of them cannot be sized.
    fn sized_inputs(&self) -> Option<Vec<(InputWeight, u64)>> {
        let mut utxos: Vec<&PlanUtxo> = self.utxos.iter().collect();
        utxos.sort_by(|a, b| (&a.txid, a.vout).cmp(&(&b.txid, b.vout)));
        utxos.iter().map(|u| Some((u.kind.as_ref()?.template()?.weight(), u.value_sat))).collect()
    }
}

/// Applies rules P1 to P4 and P6 to every group. The answer is in the order
/// of `groups`.
pub fn plan(groups: &[PlanGroup], planning: &Planning) -> Vec<GroupPlan> {
    let mut plans: Vec<GroupPlan> = groups.iter().map(|g| plan_group(g, planning)).collect();
    rank_sweeps(groups, &mut plans);
    plans
}

/// Rule P3: keys exposed on chain before declared ones, then by value, then
/// by id.
fn rank_sweeps(groups: &[PlanGroup], plans: &mut [GroupPlan]) {
    let mut sweeps: Vec<usize> = (0..groups.len()).filter(|&i| plans[i].plan.action == Action::Sweep).collect();
    sweeps.sort_by(|&a, &b| {
        let key = |i: usize| {
            let declared = groups[i].class == ExposureClass::AtRestDeclared;
            (declared, std::cmp::Reverse(groups[i].value_sat()))
        };
        key(a).cmp(&key(b)).then_with(|| groups[a].id.cmp(&groups[b].id))
    });
    for (rank, i) in sweeps.into_iter().enumerate() {
        plans[i].plan.rank = Some(rank + 1);
    }
}

fn plan_group(group: &PlanGroup, planning: &Planning) -> GroupPlan {
    let answer = |options, plan, uneconomic| GroupPlan { id: group.id.clone(), options, plan, uneconomic };
    if let Some((action, code)) = without_target(group) {
        return answer(Vec::new(), PlanEntry::unranked(action, vec![code], None), false);
    }
    let priced = price_targets(group, &planning.registry, planning.feerate);
    let target = default_target(&priced);
    let uneconomic = is_uneconomic(group.value_sat(), target);
    let plan = decide(group.class, target, uneconomic);
    answer(priced.iter().map(Priced::option).collect(), plan, uneconomic)
}

/// Groups whose action needs no target: no coins, no key, or a script the
/// scanner cannot analyse.
fn without_target(group: &PlanGroup) -> Option<(Action, PlanCode)> {
    if group.utxos.is_empty() {
        return Some((Action::None, PlanCode::NoUtxo));
    }
    match group.class {
        ExposureClass::NotApplicable => Some((Action::Hold, PlanCode::HoldNoKey)),
        ExposureClass::Unknown => Some((Action::Review, PlanCode::ReviewUnknown)),
        _ => None,
    }
}

/// A registry target with what a sweep of one group to it costs, where both
/// the inputs and the output have a size.
struct Priced<'a> {
    entry: &'a RegistryEntry,
    cost: Option<SweepCost>,
}

impl Priced<'_> {
    fn option(&self) -> MigrationOption {
        MigrationOption {
            target: self.entry.id.clone(),
            status: self.entry.status,
            cost_basis: self.entry.cost_basis,
            transactions: self.cost.map(|c| c.transactions),
            est_vbytes: self.cost.map(|c| c.vbytes),
            fee_sat: self.cost.map(|c| c.fee_sat),
        }
    }
}

/// Every target that can take the group, in registry order. A single-key
/// target takes only groups known to need one key.
fn price_targets<'a>(group: &PlanGroup, registry: &'a Registry, feerate: Feerate) -> Vec<Priced<'a>> {
    let inputs = group.sized_inputs();
    let single_key = group.keys_total == Some(1);
    registry
        .entries
        .iter()
        .filter(|entry| entry.keys == Keys::Any || single_key)
        .map(|entry| {
            let cost = match (&inputs, entry.sized_output()) {
                (Some(inputs), Some(bytes)) => Some(sweep_cost(inputs, bytes, feerate)),
                _ => None,
            };
            Priced { entry, cost }
        })
        .collect()
}

/// The default target: the standard one with the smallest output, first in
/// registry order on a tie. The registry rules guarantee there is one.
fn default_target<'p, 'a>(priced: &'p [Priced<'a>]) -> &'p Priced<'a> {
    priced
        .iter()
        .filter(|p| p.entry.status == TargetStatus::Standard)
        .min_by_key(|p| p.entry.output_script_bytes)
        .expect("a checked registry has a standard target for any script")
}

/// Rule P4: the value left after the fee would be less than the dust limit
/// of the target.
fn is_uneconomic(value_sat: u64, target: &Priced) -> bool {
    target.cost.is_some_and(|c| {
        let bytes = target.entry.output_script_bytes.expect("a standard target has a size");
        value_sat < c.fee_sat.saturating_add(dust_threshold(bytes))
    })
}

/// Rule P2: the action for a group with coins and a key. A key behind a hash
/// is held even where a sweep would be uneconomic.
fn decide(class: ExposureClass, target: &Priced, uneconomic: bool) -> PlanEntry {
    if class == ExposureClass::SpendOnly {
        return PlanEntry::unranked(Action::Hold, vec![PlanCode::HoldNotExposed], None);
    }
    if uneconomic {
        return PlanEntry::unranked(Action::Hold, vec![PlanCode::HoldUneconomic], None);
    }
    let mut codes = vec![PlanCode::ExposedAtRest];
    match target.cost {
        Some(c) if c.transactions > 1 => codes.push(PlanCode::Split),
        Some(_) => {}
        None => codes.push(PlanCode::SizeUnknown),
    }
    PlanEntry::unranked(Action::Sweep, codes, Some(target.entry.id.clone()))
}
